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
from PIL import Image
from ultralytics import YOLO


def emit(obj: dict):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def load_depth_model(depth_dir: str, prefer_device: str):
    if not depth_dir or not os.path.isdir(depth_dir):
        return None, None, None
    from transformers import AutoImageProcessor, AutoModelForDepthEstimation

    processor = AutoImageProcessor.from_pretrained(depth_dir, local_files_only=True)
    dev = "cuda:0" if (prefer_device in ("auto", "cuda") and torch.cuda.is_available()) else "cpu"
    try:
        model = AutoModelForDepthEstimation.from_pretrained(depth_dir, local_files_only=True).to(dev)
        model.eval()
        probe = Image.fromarray(np.zeros((64, 64, 3), dtype=np.uint8))
        inp = processor(images=probe, return_tensors="pt").to(dev)
        with torch.no_grad():
            _ = model(**inp).predicted_depth
        return processor, model, dev
    except Exception:
        if dev != "cpu":
            model = AutoModelForDepthEstimation.from_pretrained(depth_dir, local_files_only=True).to("cpu")
            model.eval()
            return processor, model, "cpu"
        raise


def _bbox_iou(a, b) -> float:
    ix1 = max(a[0], b[0])
    iy1 = max(a[1], b[1])
    ix2 = min(a[2], b[2])
    iy2 = min(a[3], b[3])
    iw = max(0.0, ix2 - ix1)
    ih = max(0.0, iy2 - iy1)
    inter = iw * ih
    if inter <= 0.0:
        return 0.0
    aa = max(1e-9, (a[2] - a[0]) * (a[3] - a[1]))
    ab = max(1e-9, (b[2] - b[0]) * (b[3] - b[1]))
    return inter / (aa + ab - inter)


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
    ap.add_argument("--depth-model", default="")
    ap.add_argument("--device", default="auto", choices=["auto", "cuda", "cpu"])
    ap.add_argument("--conf", type=float, default=0.35)
    ap.add_argument("--imgsz", type=int, default=640)
    args = ap.parse_args()

    model, dev, ep_label, fallbacks = load_yolo(args.model, args.device)
    depth_proc, depth_model, depth_dev = (None, None, None)
    depth_err = None
    if args.depth_model:
        try:
            depth_proc, depth_model, depth_dev = load_depth_model(args.depth_model, args.device)
        except Exception as exc:
            depth_err = str(exc)
    emit(
        {
            "ok": True,
            "ready": True,
            "active_ep": f"{ep_label}:{dev}",
            "ep_fallbacks": fallbacks,
            "model_id": os.path.basename(args.model),
            "depth_ready": depth_model is not None,
            "depth_ep": depth_dev,
            "depth_is_metric": False,
            "depth_error": depth_err,
        }
    )

    MAX_LINE_BYTES = 96 * 1024 * 1024
    while True:
        line = sys.stdin.readline(MAX_LINE_BYTES + 1)
        if not line:
            break
        if len(line) > MAX_LINE_BYTES:
            emit({"ok": False, "error": "request line exceeds max bytes"})
            continue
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
            # Validate dimensions and encoded length BEFORE base64 decoding (`AUD-H21`)!
            if w <= 0 or h <= 0 or w > 4096 or h > 4096:
                emit({"ok": False, "error": f"invalid dimensions {w}x{h}"})
                continue
            max_expected_raw = w * h * 4
            if not isinstance(b64, str) or len(b64) > (max_expected_raw * 4) // 3 + 16:
                emit({"ok": False, "error": "pixels_b64 exceeds expected frame size"})
                continue
            raw = base64.b64decode(b64.encode("ascii"), validate=True)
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
            depth_norm = None
            if depth_model is not None and depth_proc is not None:
                rgb_img = Image.fromarray(bgr[:, :, ::-1])
                inp = depth_proc(images=rgb_img, return_tensors="pt").to(depth_dev)
                with torch.no_grad():
                    pred = depth_model(**inp).predicted_depth
                pred_up = torch.nn.functional.interpolate(
                    pred.unsqueeze(1), size=(h, w), mode="bicubic", align_corners=False
                ).squeeze(0).squeeze(0).cpu().numpy().astype(np.float32)
                finite_mask = np.isfinite(pred_up)
                if finite_mask.any():
                    finite_vals = pred_up[finite_mask]
                    d_min = float(np.min(finite_vals))
                    d_max = float(np.max(finite_vals))
                    span = max(1e-6, d_max - d_min)
                    depth_norm = np.where(
                        finite_mask,
                        np.clip((pred_up - d_min) / span, 0.0, 1.0),
                        np.nan,
                    )

            dets = []
            total_dets_raw = 0
            if results:
                r0 = results[0]
                names = r0.names or {}
                boxes = getattr(r0, "boxes", None)
                if boxes is not None and len(boxes) > 0:
                    total_dets_raw = len(boxes)
                    xyxy = boxes.xyxy.cpu().numpy()
                    confs = boxes.conf.cpu().numpy()
                    clss = boxes.cls.cpu().numpy()
                    for i in range(min(len(xyxy), 32)):
                        x1, y1, x2, y2 = xyxy[i]
                        c = float(confs[i])
                        cls_id = int(clss[i])
                        label = str(names.get(cls_id, f"class_{cls_id}"))
                        conf_out = max(0.0, min(1.0, c)) if math.isfinite(c) else None
                        bx = [
                            max(0.0, min(1.0, float(x1) / w)),
                            max(0.0, min(1.0, float(y1) / h)),
                            max(0.0, min(1.0, float(x2) / w)),
                            max(0.0, min(1.0, float(y2) / h)),
                        ]
                        d_rel = None
                        if depth_norm is not None:
                            ix1 = max(0, min(w - 1, int(round(x1))))
                            iy1 = max(0, min(h - 1, int(round(y1))))
                            ix2 = max(ix1 + 1, min(w, int(round(x2))))
                            iy2 = max(iy1 + 1, min(h, int(round(y2))))
                            patch = depth_norm[iy1:iy2, ix1:ix2]
                            if patch.size > 0 and np.isfinite(patch).any():
                                val = float(np.nanmedian(patch))
                                if math.isfinite(val):
                                    d_rel = max(0.0, min(1.0, val))
                        dets.append(
                            {
                                "label": label,
                                "confidence": conf_out,
                                "bbox_norm": bx,
                                "depth_rel_norm": d_rel,
                                "depth_is_metric": False,
                                "occluded_by": None,
                            }
                        )
            # Pairwise relative behind-object inference (`IoU > 0.10` and clearly closer occluder).
            if depth_norm is not None and len(dets) >= 2:
                for i in range(len(dets)):
                    di = dets[i]["depth_rel_norm"]
                    if di is None:
                        continue
                    best_d = di
                    occ_label = None
                    for j in range(len(dets)):
                        if i == j:
                            continue
                        dj = dets[j]["depth_rel_norm"]
                        if dj is None or dj <= di + 0.08:
                            continue
                        if _bbox_iou(dets[i]["bbox_norm"], dets[j]["bbox_norm"]) > 0.10 and dj > best_d:
                            best_d = dj
                            occ_label = dets[j]["label"]
                    dets[i]["occluded_by"] = occ_label
            emit(
                {
                    "ok": True,
                    "detections": dets,
                    "total_detections_raw": total_dets_raw,
                    "truncated_detections": total_dets_raw > len(dets),
                    "occlusion_method": "iou_2d_depth_heuristic" if depth_norm is not None else "none",
                    "active_ep": f"{ep_label}:{dev}",
                    "depth_ready": depth_norm is not None,
                    "depth_is_metric": False,
                }
            )
        except Exception as exc:
            emit({"ok": False, "error": str(exc)})


if __name__ == "__main__":
    main()
