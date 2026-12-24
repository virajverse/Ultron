# Offline Neural Text-to-Speech (TTS) Architecture Specification
**Ultron Cognitive Architecture — Mouth & Voice Organ (Subsystem 5)**
**Status:** Architecture Blueprint & Implementation Specification
**Document ID:** SPEC-TTS-OFFLINE-01

---

## 1. Executive Summary & Objective

Ultron requires high-fidelity, expressive, real-time vocal output that operates with zero-latency degradation regardless of network connectivity. 
The current production system employs Microsoft Edge-TTS (`en-US-ChristopherNeural`) for streaming online synthesis with fallback to native Windows `System.Speech` (SAPI5). 

This specification establishes the blueprint for an **Offline Neural TTS Engine** based on quantized ONNX Runtime execution (e.g., Piper-TTS / Kokoro-ONNX / VITS-ONNX).
Crucially, this design adheres to the **Zero Mandatory Heavy Downloads** constraint:
- Ultron boots immediately without blocking to download multi-gigabyte models.
- If offline neural weights are not present on disk, the system transparently falls back to Windows SAPI5.
- When weights are present in `models/weights/tts/`, Ultron automatically promotes synthesis to local neural synthesis with Real-Time Factor (RTF) < 0.1 on standard CPU.

---

## 2. Synthesis Backend Tier Hierarchy

The `VocalizerEngine` ([Runtime/organs/mouth/vocalizer.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime/organs/mouth/vocalizer.py)) operates across three deterministic tiers:

```
+-------------------------------------------------------------------------------+
|                             VocalizerEngine                                   |
|                     synthesize_speech_stream(utterance)                       |
+---------------------------------------+---------------------------------------+
                                        |
                   +--------------------+--------------------+
                   |                                         |
         [Network Connected?]                       [Network Offline]
                   |                                         |
                   v                                         v
         +--------------------+                    +-------------------+
         | Tier 1: Edge-TTS   |                    | Offline Neural    |
         | Online Neural HD   |                    | Model Installed?  |
         | (Christopher)      |                    +---------+---------+
         +--------------------+                              |
                   | (Failure / Socket Error)      +---------+---------+
                   |                               |                   |
                   +------------------------------>v (Yes)             v (No)
                                          +-----------------+  +---------------+
                                          | Tier 2: ONNX    |  | Tier 3: SAPI5 |
                                          | Neural Engine   |  | Native System |
                                          | (Kokoro/Piper)  |  | Speech API    |
                                          +-----------------+  +---------------+
```

### Tier 1: Microsoft Edge-TTS (Online Primary)
- **Engine:** WebSocket streaming over TLS (`edge-tts`).
- **Voice:** `en-US-ChristopherNeural`.
- **Latency:** Sentence-by-sentence streaming yielding first audio chunk in ~120-180ms.
- **Audio Delivery:** Real temporary MP3 file reference per sentence directly to `AudioDriver`.

### Tier 2: Quantized ONNX Neural Engine (Offline SOTA)
- **Engine:** `onnxruntime` (already bundled in `.venv`).
- **Target Model Family:** Kokoro-82M INT8 or Piper VITS Medium (~45MB-85MB single `.onnx` file).
- **Execution Provider:** CPU Execution Provider (multi-threaded AVX2) or DirectML GPU.
- **RTF (Real-Time Factor):** ~0.08 on CPU (1 second of audio generated in 80ms).
- **Phonemizer:** Pure Python / espeak-ng phonetic converter with dictionary cache.
- **Dynamic Gating:** Checked on boot via `os.path.exists("models/weights/tts/voice_model.onnx")`. Never crashes or downloads during regular execution.

### Tier 3: Windows System.Speech SAPI5 (Air-Gapped Absolute Fallback)
- **Engine:** Windows Core OS `System.Speech.Synthesis.SpeechSynthesizer`.
- **Download Requirement:** 0 MB (built into all Windows OS installations).
- **Reliability:** 100% crash-proof air-gapped fallback.

---

## 3. Sentence-Streaming Pipeline & Latency Budgets

To achieve conversational responsiveness, synthesis must NOT buffer the entire paragraph before playback begins.

1. **Text Segmentation:** Input utterance is chunked on sentence boundaries (`[.!?]`).
2. **First-Word Dispatch:** The first sentence is dispatched to the active backend immediately.
3. **Parallel Pre-Synthesis:** While sentence $N$ is being played through `sounddevice` or the OS audio sink, sentence $N+1$ is being synthesized concurrently in a background worker.
4. **Latency Budget:**
   - Text segmentation: $<1.0\text{ ms}$
   - First-sentence neural generation: $<100.0\text{ ms}$
   - Audio sink transfer: $<10.0\text{ ms}$
   - Total Time to First Sound (TTFS): $<150.0\text{ ms}$

---

## 4. Hardware & Memory Footprint

| Metric | Target Constraint | Expected Performance |
| :--- | :--- | :--- |
| **Model Disk Size** | $<100\text{ MB}$ | ~60 MB (INT8 Quantized ONNX) |
| **RAM Utilization** | $<150\text{ MB}$ | ~110 MB (Model + Phoneme Cache) |
| **CPU Usage (Active)** | $<15\%\text{ (4 Cores)}$ | ~8-12% on modern x86_64 |
| **Dependencies** | No heavy PyTorch required | Uses existing `onnxruntime` + `numpy` |

---

## 5. Security & Isolation Invariants

1. **No External Network Leaks in Air-Gapped Mode:** When Tier 2 or 3 is active, zero network packets are emitted by the TTS subsystem.
2. **Graceful Degradation:** Any ONNX runtime exception immediately delegates the pending sentence and all subsequent sentences to Tier 3 (SAPI5) without throwing unhandled exceptions to the cognitive cycle.
3. **Safe File Handling:** Temporary PCM / WAV buffers are generated in the system temp directory and scrubbed immediately after playback completes.
