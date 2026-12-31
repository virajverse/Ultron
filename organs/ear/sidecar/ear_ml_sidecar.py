"""Isolated 100% offline Ear ML sidecar (Silero VAD v6 ONNX + faster-whisper).

Protocol: newline-delimited JSON on stdin/stdout (no TCP port, no internet!).
- Forces HF_HUB_OFFLINE=1 & TRANSFORMERS_OFFLINE=1 + local_files_only=True.
- Never stores world/episodic memory and never executes commands.
- Emits raw fallible speech probability (VAD) and TranscriptHypothesis (STT).
"""

import argparse
import base64
import ctypes
import gc
import json
import math
import os
import sys

os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["TRANSFORMERS_OFFLINE"] = "1"

try:
    _proto_fd = os.dup(sys.stdout.fileno())
    os.dup2(sys.stderr.fileno(), sys.stdout.fileno())
    _protocol_stdout = os.fdopen(_proto_fd, "w", encoding="utf-8", buffering=1)
except Exception:
    _protocol_stdout = sys.stdout
sys.stdout = sys.stderr

import numpy as np
import onnxruntime as ort
from faster_whisper import WhisperModel


class SileroVadOnnx:
    def __init__(self, model_path: str):
        opts = ort.SessionOptions()
        opts.intra_op_num_threads = 1
        opts.inter_op_num_threads = 1
        self.session = ort.InferenceSession(
            model_path,
            sess_options=opts,
            providers=["CPUExecutionProvider"],
        )
        inputs = {i.name: i.shape for i in self.session.get_inputs()}
        self.input_names = set(inputs.keys())
        in_shape = inputs.get("input", [1, 512])
        last_dim = in_shape[-1] if isinstance(in_shape, (list, tuple)) and in_shape else 512
        self.expected_len = int(last_dim) if isinstance(last_dim, int) and last_dim > 0 else 512
        self.win = 512
        self.ctx_len = max(0, self.expected_len - self.win)
        self.context = np.zeros(self.ctx_len, dtype=np.float32) if self.ctx_len > 0 else None

        if "state" in self.input_names:
            self.mode = "v5_state"
            st_shape = inputs["state"]
            self.state = np.zeros(tuple(int(d) if isinstance(d, int) else 1 for d in st_shape), dtype=np.float32)
            self.sr_arr = np.array(16000, dtype=np.int64) if "sr" in self.input_names else None
        else:
            self.mode = "hc"
            h_shape = inputs.get("h", [2, 1, 64])
            c_shape = inputs.get("c", [2, 1, 64])
            self.h = np.zeros(tuple(int(d) if isinstance(d, int) else 1 for d in h_shape), dtype=np.float32)
            self.c = np.zeros(tuple(int(d) if isinstance(d, int) else 1 for d in c_shape), dtype=np.float32)
            self.sr_arr = np.array(16000, dtype=np.int64) if "sr" in self.input_names else None
        self.remainder = np.zeros(0, dtype=np.float32)

    def reset(self):
        if self.context is not None:
            self.context.fill(0.0)
        if self.mode == "v5_state":
            self.state.fill(0.0)
        else:
            self.h.fill(0.0)
            self.c.fill(0.0)
        self.remainder = np.zeros(0, dtype=np.float32)

    def prob_16k(self, pcm_f32: np.ndarray) -> float:
        if pcm_f32.size == 0:
            return 0.0
        win = self.win
        # Keep FIFO remainder instead of zero-padding short tails into RNN context (`AUD-H01`).
        if self.remainder.size > 0:
            buf = np.concatenate([self.remainder, pcm_f32.astype(np.float32, copy=False)])
        else:
            buf = pcm_f32.astype(np.float32, copy=False)
        full_len = (buf.size // win) * win
        self.remainder = buf[full_len:].copy()
        if full_len == 0:
            return 0.0
        max_p = 0.0
        for off in range(0, full_len, win):
            chunk = buf[off : off + win]
            if self.context is not None:
                x = np.concatenate([self.context, chunk]).reshape(1, self.expected_len).astype(np.float32, copy=False)
                self.context = chunk[-self.ctx_len :].copy()
            else:
                x = chunk.reshape(1, win).astype(np.float32, copy=False)
            if self.mode == "v5_state":
                feeds = {"input": x, "state": self.state}
                if self.sr_arr is not None:
                    feeds["sr"] = self.sr_arr
                out, self.state = self.session.run(None, feeds)
            else:
                feeds = {"input": x, "h": self.h, "c": self.c}
                if self.sr_arr is not None:
                    feeds["sr"] = self.sr_arr
                out, self.h, self.c = self.session.run(None, feeds)
            p = float(np.asarray(out).reshape(-1)[0])
            if math.isfinite(p) and p > max_p:
                max_p = p
        return max(0.0, min(1.0, max_p))


_DLL_COOKIES = []


def resample_to_16k(samples: np.ndarray, src_sr: int) -> np.ndarray:
    if src_sr == 16000 or samples.size == 0 or src_sr <= 0:
        return samples.astype(np.float32, copy=False)
    sig = samples.astype(np.float32, copy=False)
    # Apply linear-phase Blackman-windowed sinc low-pass filter before downsampling to prevent aliasing (`AUD-M41`).
    if src_sr > 16000 and sig.size >= 33:
        fc = min(0.45, 0.45 * (16000.0 / float(src_sr)))
        num_taps = 31
        n = np.arange(num_taps, dtype=np.float32) - (num_taps - 1) * 0.5
        h = np.sinc(2.0 * fc * n) * np.blackman(num_taps).astype(np.float32)
        h_sum = float(np.sum(h))
        if abs(h_sum) > 1e-8:
            h /= h_sum
        sig = np.convolve(sig, h, mode="same").astype(np.float32)
    ratio = 16000.0 / float(src_sr)
    out_len = max(1, int(round(sig.size * ratio)))
    xp = np.linspace(0.0, 1.0, num=sig.size, endpoint=False)
    xnew = np.linspace(0.0, 1.0, num=out_len, endpoint=False)
    return np.interp(xnew, xp, sig).astype(np.float32)


def _register_isolated_cuda12_dlls():
    """Registers isolated CUDA 12 cuBLAS/cuDNN DLLs under E:\\ULTRON\\models\\ear\\cuda12_runtime."""
    if sys.platform != "win32":
        return
    base = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "models", "ear", "cuda12_runtime", "nvidia")
    base = os.path.normpath(base)
    if not os.path.isdir(base):
        return
    added = []
    for sub in os.listdir(base):
        bdir = os.path.join(base, sub, "bin")
        if os.path.isdir(bdir):
            try:
                _DLL_COOKIES.append(os.add_dll_directory(bdir))
            except OSError:
                pass
            added.append(bdir)
    if added:
        os.environ["PATH"] = os.pathsep.join(added) + os.pathsep + os.environ.get("PATH", "")


def _cuda12_cublas_available() -> tuple[bool, str]:
    _register_isolated_cuda12_dlls()
    if sys.platform == "win32":
        try:
            ctypes.WinDLL("cublas64_12.dll")
            return True, ""
        except OSError as exc:
            return False, f"cublas64_12.dll unavailable: {exc}"
    return True, ""


def load_whisper(model_dir: str, prefer_device: str, compute_type: str = "auto"):
    candidates = []
    fallback_reasons = []
    if prefer_device in ("auto", "cuda"):
        ok, reason = _cuda12_cublas_available()
        if ok:
            if compute_type == "int8_float16":
                candidates.extend([("cuda", "int8_float16"), ("cuda", "float16")])
            elif compute_type == "float16":
                candidates.extend([("cuda", "float16"), ("cuda", "int8_float16")])
            elif compute_type == "int8":
                candidates.append(("cuda", "int8_float16"))
            else:
                candidates.extend([("cuda", "float16"), ("cuda", "int8_float16")])
        else:
            fallback_reasons.append(f"cuda skipped: {reason}")
    candidates.append(("cpu", "int8"))
    last_err = None
    probe = np.zeros(3200, dtype=np.float32)
    cuda_fatal = False
    for dev, ct in candidates:
        if dev == "cuda" and cuda_fatal:
            continue
        m = None
        try:
            m = WhisperModel(model_dir, device=dev, compute_type=ct, local_files_only=True)
            # Execute a tiny probe transcribe so lazy CUDA errors trigger honest fallback immediately.
            segs, _ = m.transcribe(probe, beam_size=1, vad_filter=False, condition_on_previous_text=False)
            for _ in segs:
                pass
            return m, f"{dev}:{ct}", fallback_reasons
        except Exception as exc:
            last_err = exc
            msg = str(exc)
            fallback_reasons.append(f"{dev}:{ct}: {msg}")
            if dev == "cuda":
                low = msg.lower()
                if any(k in low for k in ("cublas", "cudnn", "dll", "library", "cuda", "no kernel image")):
                    # Avoid Windows ctranslate2 deadlock when opening a second CUDA context after a DLL/CUDA fault.
                    cuda_fatal = True
            if m is not None:
                del m
                gc.collect()
    raise RuntimeError(f"failed to load offline whisper from {model_dir}: {last_err}")


def has_repetitive_ngram(text: str, max_n: int = 4, min_repeats: int = 3) -> bool:
    """Detects Whisper decoding loops (e.g. 'human scientist human scientist human scientist')."""
    words = [w.strip(".,!?;:\"'()[]{}").lower() for w in text.split()]
    words = [w for w in words if w]
    if len(words) < min_repeats:
        return False
    for n in range(1, max_n + 1):
        span = n * min_repeats
        if len(words) < span:
            continue
        for i in range(0, len(words) - span + 1):
            gram = words[i : i + n]
            if all(words[i + k * n : i + (k + 1) * n] == gram for k in range(1, min_repeats)):
                return True
    return False


def emit(obj: dict):
    _protocol_stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    _protocol_stdout.flush()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--vad-model", required=True)
    ap.add_argument("--whisper-model", required=True)
    ap.add_argument("--device", default="auto", choices=["auto", "cuda", "cpu"])
    ap.add_argument(
        "--compute-type",
        default="auto",
        choices=["auto", "int8_float16", "float16", "int8"],
    )
    args = ap.parse_args()

    vad = SileroVadOnnx(args.vad_model)
    whisper_model = None
    active_ep = "cpu:onnx_vad_only"
    whisper_err = None
    ep_fallbacks = []
    try:
        whisper_model, active_ep, ep_fallbacks = load_whisper(
            args.whisper_model, args.device, args.compute_type
        )
    except Exception as exc:
        whisper_err = str(exc)

    emit(
        {
            "ok": True,
            "ready": True,
            "vad_ready": True,
            "stt_ready": whisper_model is not None,
            "active_ep": active_ep,
            "ep_fallbacks": ep_fallbacks,
            "stt_error": whisper_err,
            "model_id": os.path.basename(os.path.normpath(args.whisper_model)),
        }
    )

    MAX_LINE_BYTES = 16 * 1024 * 1024
    MAX_PCM_BYTES = 16 * 1024 * 1024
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
            if op == "reset_vad":
                vad.reset()
                emit({"ok": True})
                continue
            if op not in ("vad", "transcribe"):
                emit({"ok": False, "error": f"unknown op '{op}'"})
                continue
            pcm_b64 = req.get("pcm_b64", "")
            sr = int(req.get("sample_rate_hz", 16000))
            if sr < 8000 or sr > 192000:
                emit({"ok": False, "error": f"invalid sample_rate_hz {sr}"})
                continue
            if not isinstance(pcm_b64, str) or len(pcm_b64) > (MAX_PCM_BYTES * 4) // 3 + 16:
                emit({"ok": False, "error": "pcm_b64 exceeds max bytes"})
                continue
            raw = base64.b64decode(pcm_b64.encode("ascii"), validate=True)
            if len(raw) > MAX_PCM_BYTES or len(raw) % 2 != 0:
                emit({"ok": False, "error": "invalid or oversized PCM byte length"})
                continue
            pcm = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
            pcm16 = resample_to_16k(pcm, sr)
            if op == "vad":
                prob = vad.prob_16k(pcm16)
                emit({"ok": True, "speech_prob": prob})
                continue
            if whisper_model is None:
                emit({"ok": False, "error": f"stt unavailable: {whisper_err}"})
                continue
            # Short-circuit quiet/fan-noise PCM before Whisper to prevent silence hallucinations (`AUD-H01`).
            rms = float(np.sqrt(np.mean(pcm16 * pcm16))) if pcm16.size > 0 else 0.0
            if rms < 0.002:
                emit({"ok": True, "text": "", "language": None, "confidence": None, "active_ep": active_ep, "filtered": "silence"})
                continue
            lang_raw = req.get("language")
            lang_hint = lang_raw if (isinstance(lang_raw, str) and 2 <= len(lang_raw) <= 8 and lang_raw.isalpha()) else None
            segs, info = whisper_model.transcribe(
                pcm16,
                language=lang_hint,
                beam_size=2,
                vad_filter=False,
                condition_on_previous_text=False,
            )
            texts = []
            logprobs = []
            for seg in segs:
                t = (seg.text or "").strip()
                if not t:
                    continue
                lp = getattr(seg, "avg_logprob", None)
                nsp = getattr(seg, "no_speech_prob", 0.0)
                cr = getattr(seg, "compression_ratio", 1.0)
                # Drop silence, low-logprob, high-compression, and n-gram loop hallucinations (`AUD-H01`).
                if isinstance(nsp, (int, float)) and nsp > 0.6:
                    continue
                if isinstance(cr, (int, float)) and cr > 2.2:
                    continue
                if isinstance(lp, (int, float)) and math.isfinite(lp) and lp < -1.0:
                    continue
                if has_repetitive_ngram(t):
                    continue
                texts.append(t)
                if isinstance(lp, (int, float)) and math.isfinite(lp):
                    logprobs.append(float(lp))
            full_text = " ".join(texts).strip()
            if full_text and has_repetitive_ngram(full_text):
                emit({"ok": True, "text": "", "language": getattr(info, "language", None), "confidence": None, "active_ep": active_ep, "filtered": "repetition"})
                continue
            conf = None
            if logprobs and full_text:
                mean_lp = sum(logprobs) / len(logprobs)
                conf = max(0.0, min(1.0, math.exp(mean_lp)))
            emit(
                {
                    "ok": True,
                    "text": full_text,
                    "language": getattr(info, "language", None),
                    "confidence": conf,
                    "active_ep": active_ep,
                }
            )
        except Exception as exc:
            emit({"ok": False, "error": str(exc)})


if __name__ == "__main__":
    main()
