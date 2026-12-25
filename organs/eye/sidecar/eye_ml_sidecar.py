"""Isolated 100% offline Eye Vision ML sidecar (YOLOv8 via ultralytics).

Protocol: newline-delimited JSON on stdin/stdout (no TCP port, no internet!).
- Forces HF_HUB_OFFLINE=1, TRANSFORMERS_OFFLINE=1, YOLO_OFFLINE=1.
- Never stores world/episodic memory and never executes commands.
- Emits raw fallible detections (label, confidence, normalized [x1,y1,x2,y2]).
"""

import argparse
import base64
import json
import math
import os
import sys

os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["TRANSFORMERS_OFFLINE"] = "1"
os.environ["YOLO_OFFLINE"] = "1"
os.environ["ULTRALYTICS_AUTOINSTALL"] = "0"

import numpy as np
import torch
from ultralytics import YOLO


def emit(obj: dict):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def load_yolo(model_path: str, prefer_device: str):
    if not os.path.isfile(model_path):
        raise FileNotFoundError(f"missing local vision model '{model_path}'")
    candidates = []
    if prefer_device in ("auto", "cuda") and torch.cuda.is_available():
        candidates.append(("cuda:0", "CUDA"))
    candidates.append(("cpu", "CPU"))
    fallbacks = []
    last_err = None
    probe = np.zeros((64, 64, 3), dtype=np.uint8)
    for dev, label in candidates:
        try:
            model = YOLO(model_path)
            model.predict(source=probe, device=dev, verbose=False, imgsz=64)
            return model, dev, label, fallbacks
        except Exception as exc:
            last_err = exc
            fallbacks.append(f"{dev}: {exc}")
    raise RuntimeError(f"failed to load offline YOLO from '{model_path}': {last_err}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True)
    ap.add_argument("--device", default="auto", choices=["auto", "cuda", "cpu"])
    ap.add_argument("--conf", type=float, default=0.35)
    ap.add_argument("--imgsz", type=int, default=640)
    args = ap.parse_args()

    model, dev, ep_label, fallbacks = load_yolo(args.model, args.device)
    emit(
        {
            "ok": True,
            "ready": True,
            "active_ep": f"{ep_label}:{dev}",
            "ep_fallbacks": fallbacks,
            "model_id": os.path.basename(args.model),
        }
    )

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
            op = req.get("op")
            if op == "shutdown":
                emit({"ok": True, "bye": True})
                break
            if op != "detect":
                emit({"ok": False, "error": f"unknown op '{op}'"})
                continue
            w = int(req.get("width", 0))
            h = int(req.get("height", 0))
            fmt = req.get("format", "bgra")
            b64 = req.get("pixels_b64", "")
            raw = base64.b64decode(b64.encode("ascii"), validate=True)
            if w <= 0 or h <= 0 or w > 4096 or h > 4096:
                emit({"ok": False, "error": f"invalid dimensions {w}x{h}"})
                continue
            if fmt == "bgra":
                if len(raw) != w * h * 4:
                    emit({"ok": False, "error": "bgra byte length mismatch"})
                    continue
                arr = np.frombuffer(raw, dtype=np.uint8).reshape((h, w, 4))
                bgr = arr[:, :, :3].copy()
            elif fmt == "rgba":
                if len(raw) != w * h * 4:
                    emit({"ok": False, "error": "rgba byte length mismatch"})
                    continue
                arr = np.frombuffer(raw, dtype=np.uint8).reshape((h, w, 4))
                bgr = arr[:, :, [2, 1, 0]].copy()
            elif fmt == "rgb":
                if len(raw) != w * h * 3:
                    emit({"ok": False, "error": "rgb byte length mismatch"})
                    continue
                arr = np.frombuffer(raw, dtype=np.uint8).reshape((h, w, 3))
                bgr = arr[:, :, ::-1].copy()
            elif fmt == "gray":
                if len(raw) != w * h:
                    emit({"ok": False, "error": "gray byte length mismatch"})
                    continue
                g = np.frombuffer(raw, dtype=np.uint8).reshape((h, w))
                bgr = np.repeat(g[:, :, None], 3, axis=2)
            else:
                emit({"ok": False, "error": f"unsupported format '{fmt}'"})
                continue

            results = model.predict(
                source=bgr,
                device=dev,
                conf=max(0.05, min(0.99, float(req.get("conf", args.conf)))),
                imgsz=max(64, min(1280, int(req.get("imgsz", args.imgsz)))),
                verbose=False,
            )
            dets = []
            if results:
                r0 = results[0]
                names = r0.names or {}
                boxes = getattr(r0, "boxes", None)
                if boxes is not None and len(boxes) > 0:
                    xyxy = boxes.xyxy.cpu().numpy()
                    confs = boxes.conf.cpu().numpy()
                    clss = boxes.cls.cpu().numpy()
                    for i in range(min(len(xyxy), 32)):
                        x1, y1, x2, y2 = xyxy[i]
                        c = float(confs[i])
                        cls_id = int(clss[i])
                        label = str(names.get(cls_id, f"class_{cls_id}"))
                        conf_out = max(0.0, min(1.0, c)) if math.isfinite(c) else None
                        dets.append(
                            {
                                "label": label,
                                "confidence": conf_out,
                                "bbox_norm": [
                                    max(0.0, min(1.0, float(x1) / w)),
                                    max(0.0, min(1.0, float(y1) / h)),
                                    max(0.0, min(1.0, float(x2) / w)),
                                    max(0.0, min(1.0, float(y2) / h)),
                                ],
                            }
                        )
            emit({"ok": True, "detections": dets, "active_ep": f"{ep_label}:{dev}"})
        except Exception as exc:
            emit({"ok": False, "error": str(exc)})


if __name__ == "__main__":
    main()
