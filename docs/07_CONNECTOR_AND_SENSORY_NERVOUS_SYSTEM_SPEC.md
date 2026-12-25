# 07 — Connector and Sensory Nervous System Specification

> **Standalone Canonical Specification for ULTRON's Outer-Ring Nervous System**  
> **Grounded in:** `00_THE_PHYSICS_OF_INTELLIGENCE_CANON.md`, `05_BODY_BOUNDARY_AND_VERIFICATION_CONTRACTS_SPEC.md`, and `06_BODY_AND_SENSOR_DATA_CATALOG.md`  
> **Applies to:** `E:\ULTRON\connector\` and `E:\ULTRON\organs\` (isolated outer workspaces — **`crates/ultron-contracts` and `crates/ultron-core` stay strictly `#![no_std]` with zero external crates**)

---

## 1. Purpose, Strict Boundary & Prerequisites

The **Connector** is ULTRON's **physical-to-cognitive nervous system**, insulating the frozen Brain core from hardware, OS, driver, network, power, and sensor-evolution changes.

```mermaid
flowchart LR
    subgraph Edge["Layer 1: Hardware, OS, Simulation & Remote Bodies"]
        DRV["Local Drivers (DXGI, WASAPI, Camera, SendInput, Win32 Hooks, ADB)"]
        PLG["Dynamic Sensor Plugins (Versioned Sidecar / C-ABI)"]
        TWIN["Blender 5.3 Digital Twin (Sim Body)"]
        REM["Remote Bodies (Android APK, VM Sandbox, Robots, IoT)"]
    end

    subgraph Org["Layer 2: Non-Cognitive Organs (Transduction Only)"]
        EYE["Eye (Retina/Optics + Async Teachers)"]
        EAR["Ear (Cochlea DSP + VAD + Offline STT)"]
        MOUTH["Mouth (Streaming TTS + Barge-in)"]
        MANIP["Manipulator (Trajectory + MotorQueue)"]
    end

    subgraph Con["Layer 3: Connector & Sensory Nervous System"]
        REG["Registry, Sense Identity, Consent & Body Groups"]
        DISC["Discovery, Hotplug, Power-Sleep & Plugin Host"]
        MEM["Typed Context-Keyed OrganMemory (Hardware Only)"]
        NEG["Capability Negotiation, Thermal Gov & Intra-Body Coupling"]
        SYNC["Dual-Domain TimeSync & Kinematic TF Tree"]
        SENS["SensoryBridge + SaliencyGate + Privacy Redactor"]
        CMD["CommandRunner (Durable Idempotency, Barriers, Abort, Post-Check)"]
        TRN["Pluggable Transport (SHM Ring, UDS/Pipe, HTTP/HMAC, WSS/E2E)"]
        DIAG["11-State FSM, Recovery, Pairing & Live Telemetry"]
    end

    subgraph Host["Layer 4: ULTRON Host & Frozen Brain"]
        RT["ultron-runtime (Watchdog, BodyInbox, HMAC, Horn 3D Calib, Shard Router)"]
        CORE["ultron-core + ultron-store (Pure BrainKernel + WAL/ULTRSNP2)"]
    end

    DRV <--> EYE
    DRV <--> EAR
    DRV <--> MOUTH
    DRV <--> MANIP
    PLG <--> TRN
    TWIN <--> TRN
    REM <--> TRN
    EYE --> SENS
    EAR --> SENS
    CMD --> MOUTH
    CMD --> MANIP
    TRN <--> SENS
    TRN <--> CMD
    REG --- DISC
    REG --- NEG
    MEM --- SENS
    SYNC --- SENS
    SYNC --- CMD
    DIAG --- REG
    SENS -->|"Control / Diffs / Heartbeat"| RT
    RT -->|"Push / Poll Intents & Aborts"| CMD
    CMD -->|"Outcome / Progress / Reflex"| RT
    RT <--> CORE
```

### 1.1 Already Owned by `ultron-runtime` + `ultron-contracts` (Do NOT Duplicate)
- **Universal Envelopes:** `ObservationEnvelope`, `SignalPayload` (6 variants), `ActionIntent`, `ActionOutcomeReport` (9 `ExecutionStatus` values), `AbsentSignal`, `ReliabilityOrUnknown`, `ChannelHealth`.
- **Brain-Side Watchdog & Circuit Breaker:** `BodyWatchdog` (`1.2 s × 3 = 3.6 s` timeout, `5 s` cooldown, `1→8 s` backoff, `POST /heartbeat`, `POST /body/control`).
- **Brain-Side Coalescing & Overload:** `BodyInbox` (latest-wins per `(body_id, channel, entity_key)`, zero-drop safety/outcome priority lane, `adaptive_fps_hint` `30→15→5 Hz`, mute bypass for critical/safety events).
- **Per-Body Auth & Anti-Replay:** `BodyAuthRegistry` (RFC 2104 HMAC-SHA256 over `raw_path` incl. `?query`, constant-time verify, persisted monotonic nonce ledger, top-level + nested `observations[].body_id` spoof check, Bearer-gated operator routes).
- **Static Cross-Body 3D Calibration:** `BodyCalibrationRegistry` (Horn 1987 quaternion solver + `calibrations.json`, 2D/3D geometry + rotated AABB extents).
- **Ops & Durability:** `GET /health`, `GET /metrics`, `GET /events`, `GET /memory/search`, `POST /backup`, `POST /config/reload`, `POST /shutdown`, WAL + `ULTRSNP2` snapshots.

### 1.2 Mandatory Core/Runtime Prerequisites Before Multi-Body Production
Close these small gaps in `crates/ultron-contracts` & `crates/ultron-runtime` before enabling multi-body speech & parallel control:
1. **`poll_outbound_json_for_body` (`crates/ultron-runtime/src/lib.rs:979-1029`):** Filter `pending_outbound_intents` by `intent.target_body_selection` (not only `pending_aborts`) so `cam_1` never pops `arm_1`'s intent.
2. **`POST /capability` (`crates/ultron-runtime/src/lib.rs:806`):** Verify `authed_body_id == body_id` directly inside the handler as defense-in-depth alongside `auth.rs`.
3. **Cross-Body Speech Routing (`crates/ultron-contracts/src/envelopes.rs:204-210`):** Add optional `target_body_selection: Option<BodyId>` on `LanguageOutboundSpec` (enabling `Phone Ear -> Brain -> Laptop Hand -> Phone Mouth` routing) and filter `pending_outbound_comm` by it inside `poll_outbound_json_for_body`.
4. **Session Epoch & Auth Rotation (`ultron-runtime`):** Return `server_epoch` + `server_time_ms` from `POST /capability` & `POST /heartbeat`; add `kid` (dual-key rotation grace window) and `DELETE /body/auth/{body_id}` revocation endpoint; expose an optional long-poll/push endpoint for `<5 ms` abort/intent delivery.

---

## 2. Enforceable Connector Laws (SHALL / SHALL NOT)

| Law | Rule |
|---|---|
| **Non-Cognitive Periphery** | Connector **SHALL NOT** store episodic/World memory, resolve semantic ambiguity, assign entity ontology, alter goals, or run LLM/chatbot loops. |
| **Zero Assumed Success** | Connector **SHALL NOT** emit `ObservedEffect` without real post-action state re-observation. Returning from an OS/driver call without exception is never completion. |
| **Zero Silent Fake Fallbacks** | Missing, unplugged, denied, or failed sensors/actuators **SHALL** emit `channel_health: "Unavailable" | "Occluded" | "Unknown"` or `payload_type: "absent_signal"` — never dummy zeros, synthetic coordinates, or fake `"SUCCESS"`. |
| **Missing-Data Honesty** | Every uncomputed/unmeasurable quantity (uncalibrated depth, mono elevation, unreadable thermal sensor) **SHALL** emit JSON `null` (`Unknown`). |
| **Brain Never Waits** | Slow ML inference, network jitter, device disconnects, or driver crashes **SHALL** remain isolated per-Body/per-organ and never block critical alerts or other Bodies. |
| **Single-Authority Ownership** | One active `SensoryBridge` per Body owns outbound forwarding (`SensorBridgeGuard`); one RAII owner lock controls each actuator at a time. |
| **Local Protective Reflexes** | Over-torque, collision, cliff, smoke/gas, thermal cutoff, or emergency kill-switch hotkey **SHALL** halt immediately inside the Body and report `LocalReflexOverride` + `reflex_reason` + `priority: "critical"`. |
| **Full Identity & 6-Question Provenance** | Every observation envelope **SHALL** carry immutable `body_id`, `owner`, `context`, `session_id`, and `WHO/WHAT/WHERE/WHEN/WHY/HOW` metadata — zero anonymous flat hardware indices. |
| **Real Dual-Domain Time Fidelity** | Real elapsed/RTT timestamps (`capture_unix_ns`, `rtt_ms`, `delivery_latency_ms`) and server causal sequence (`last_server_tick: MonotonicTick`) **SHALL** never be conflated. |
| **Typed Hardware-Only Organ Memory** | Persistent Connector storage **SHALL** use strict typed structs (`deny_unknown_fields`) holding hardware tuning only — never open key-value maps or semantic/world data. |
| **Defense-in-Depth Security** | Every link **SHALL** enforce strong cryptographic auth (HMAC with key rotation, optional Ed25519/mTLS, E2E X25519/AES-256-GCM on untrusted relays), restricted OS DACLs on shared memory, and pre-decode payload bounds. |
| **Consent & Privacy Redaction** | Sensitive contexts (banking, UPI, password fields, private zones) **SHALL** trigger automatic masking (`Occluded`, `reason: "privacy_masked"`) and revocable per-capability consent checks before capture or actuation. |

---

## 3. Pluggable 3-Plane Transport & Forward-Compatible Wire Framing

Transport sits behind a pluggable **`ConnectorTransport` trait** (never hardcoded to `127.0.0.1:7979` or HTTP/1.1):
- `HttpJsonV1`: current `ultron-runtime` compatibility baseline (keep-alive pool, configurable URL list + shard failover).
- `LocalPipeTransport`: **Windows Named Pipe / Linux UDS** (optional fast-path removing TCP loopback overhead).
- `PushChannel`: long-poll / SSE / WSS / QUIC push stream delivering `outbound_intents[]` and **`aborted_intents[]` in `<5 ms`** (eliminating `50 ms` busy polling for E-stop & robotics!).
- `ShmRingTransport`: zero-copy shared-memory ring buffer (**Windows `CreateFileMapping` / Linux `shm_open`**) strictly for high-rate local media.

| Plane | Carries | Transport | Latency Target |
|---|---|---|---|
| **1. Local Media Plane** | Raw RGB/DXGI frames, depth, PCM audio, DVS event batches, dense tensors | In-process bounded channels or zero-copy SHM ring buffer (with OS **DACL** restrictions + atomic seqlock slot header + generation counter) | Sub-millisecond (zero copy) |
| **2. Control & Cognitive Plane** | `ObservationEnvelope`, `ActionIntent`, `ActionOutcomeReport`, `heartbeat`, `capability`, `intents/control` | `ConnectorTransport` (`HttpJsonV1` today -> `LocalPipeTransport` / `PushChannel` for `<5 ms` abort/servo loops; `<= 1 MiB` JSON) | `<5 ms` abort / `<2 ms` local diff |
| **3. Remote Body Plane** | Android APK, VM Sandbox, Wi-Fi/5G robots, cloud workers | **TLS/WSS** (or **QUIC**) with versioned binary framing + optional app-layer **X25519 ECDH + AES-256-GCM (`3600 s` key rotation)** for untrusted WAN/relay hops | Bounded jitter + RTT-tracked |

### 3.1 Versioned Binary Frame Header (Planes 1 & 3 — Forward-Compatible!)
All binary frames use an explicit **38-byte** little-endian fixed header (rejecting unknown `magic`, unsupported `proto_ver`, or oversize `payload_len` **before** decoding):

```text
[magic: 4B "ULTF"] [proto_ver: u16] [msg_type: u16] [flags: u16]
[stream_id: u32]   [body_seq: u64]  [capture_unix_ns: u64]
[payload_len: u32] [header_crc32c: u32]   --> payload[payload_len]
```
- `msg_type` registry: `0x0001` screen JPEG, `0x0002` PCM audio, `0x0003` camera JPEG, `0x0004` depth map, `0x0005` JSON control envelope, **`0x0006` self-describing tensor (`TensorDescriptor`)**, `0x0007` neuromorphic/event batch, `0x0008..0x00FF` reserved for future senses.
- **Pre-Decode Guards:** Strict caps on `payload_len` (e.g., `4 MiB` image, `256 KiB` audio chunk, `1 MiB` JSON), max decoded JPEG resolution (blocks decompression bombs!), and per-connection token-bucket rate limiting **before** invoking any decoder.
- **RFC 6455 Compliance:** Remote WebSocket clients **must** mask every client-to-server frame (including `PONG`) and tag every binary media frame with its `ULTF` header.

### 3.2 Future Unknown Sense Extension (`TensorDescriptor`)
To support future hardware (DVS event cameras, LiDAR/radar point clouds, tactile pressure grids, thermal matrices, EEG/BCI) without modifying the Brain core:
- Every unknown or high-dimensional modality declares a self-describing descriptor:
  `{ schema_ver, sense_kind, dtype: "f16|f32|i16|u8|bool", shape: [..], unit: "m|rad|N|Pa|K|ppm|V|...", frame_id, encoding, stats_summary, blob_ref? }`.
- Summary scalars/features flow into `SignalPayload::StructuredFeatures` / `Geometry`, while raw dense arrays stay on Plane 1 SHM (`blob_ref` valid for bounded TTL) or edge feature extractors — never stuffing megabytes of tensors into `1 MiB` JSON!

---

## 4. Complete Module-by-Module Specification (`E:\ULTRON\connector\`)

### 4.1 `registry`, `identity`, `profiles` & `consent`
- **Hierarchy:** `Body -> Organ -> Driver -> Adapter -> Sensor / Actuator`.
- **Universal Sense Identity (Mandatory per Registered Sense):**
  - `body_id` (immutable deterministic ID from `SHA-256(vendor | product | serial | body_type | capabilities_root)`, falling back to persisted random UUID when OS hides serial numbers).
  - `owner` (`"self" | "user:<id>" | "org:<id>" | "public"` — enforces privacy & trust boundaries).
  - `context` (`"bedroom" | "office" | "public" | "transit" | "industrial" | "payment" | "simulation"` — dynamically tightens capture filters).
  - `location` (optional physical/logical room, GPS, or site tag).
  - `session_id` + `connector_instance_id` (minted fresh on every Connector start/reconnect to isolate stale pre-crash traffic!).
- **6-Question Provenance Envelope (Attached on `SensoryBridge` Metadata):**
  - `who` (owner/target agent hint), `what` (modality/event type), `where` (qualified body + organ + frame), `when` (`capture_unix_ns` + `last_server_tick`), `why` (trigger reason: `periodic_diff | motion_salience | wake_word | goal_probe | safety_reflex | hotplug`), `how` (link type: `shm | usb | csi | dxgi | wasapi | adb | ble | wifi | 5g | sim`).
- **Declarative Device Profiles (`connector/profiles/*.json`):** One schema for `windows_laptop`, `gaming_laptop`, `android_phone`, `android_tablet`, `robot`, `drone`, `jetson`, `raspberry_pi`, `mini_pc`, `cloud_vm`, `docker`, specifying `expected_organs[]`, `default_channels[]`, `default_primitives[]`, `power_profile`, `thermal_limits_c`, `max_fps_by_tier`, `default_context`, `auth_mode`, and `consent_defaults`.
- **16-Capability Revocable Consent Matrix (`consent.rs`):**
  Concrete per-Body persistent allow/ask/deny matrix covering: `camera_rgb`, `camera_depth`, `screen_capture`, `mic_ambient`, `mic_stt`, `speaker_tts`, `mouse_keyboard`, `accessibility_ui`, `clipboard_read`, `file_read`, `file_write`, `notifications_read`, `sms_comms`, `location_gps`, `network_control`, `irreversible_actuation`.
  - **Auto-Redaction Policy:** Foreground banking/UPI/password-manager windows or `context: "payment" | "bedroom"` automatically mask `screen_capture`/`ocr` (`channel_health: "Occluded"`, `reason: "privacy_masked"`) and block unconfirmed destructive actions.

### 4.2 `discovery`, `hotplug`, `power` & `plugin_host`
- **Real OS Discovery Probes:**
  - Windows: DirectShow/MediaFoundation cameras, WASAPI audio endpoints, DXGI outputs, `adb devices`, USB/HID/serial COM ports, WMI/PDH telemetry.
  - Linux / Jetson / Pi: `/dev/video*`, `/dev/snd`, `/dev/ttyUSB*`, `/sys/class/power_supply`, `/sys/class/thermal`, `cgroups`, optional ROS 2 graph.
  - Android: `adb shell` + WSS `DEVICE_HELLO`.
  - LAN Discovery (Phase 2): authenticated mDNS (`_ultron-body._tcp.local`).
- **Hotplug & Debounce:** Windows `WM_DEVICECHANGE` / Linux `udev` netlink thread with `250 ms` debounce -> immediate `POST /capability` update (`health: "Unavailable"` on unplug) + `AbsentSignal` for affected channels.
- **Power/Sleep & Device-Lost Recovery (Mandatory on Desktop/Mobile!):**
  - Handle Windows **`WM_POWERBROADCAST`** (Sleep/Hibernate/Resume) and Linux suspend signals: flush pending state, pause capture cleanly, refresh `session_id` + `time_sync`, and re-initialize **`DXGI_ERROR_ACCESS_LOST`**, `WASAPI` invalidated endpoints, and USB cameras automatically on wake.
- **Versioned Dynamic Plugin Host (`plugin_host.rs`):**
  - Lets third-party sensors/actuators (LiDAR, ESP32, custom robotic gripper, industrial PLC) attach **without recompiling Connector**.
  - Preferred isolation: **out-of-process sidecar** speaking `ULTF` binary framing over SHM/Named Pipe/UDS (crash in plugin never crashes Connector!). Optional C-ABI DLL plugin strictly version-checked (`plugin_abi_ver`) and capability-sandboxed via `consent.rs`.

### 4.3 `organ_memory` — Strictly Typed, Context-Keyed Hardware Memory
- **No arbitrary maps or fragile denylists!** Every persisted profile uses strict **`#[serde(deny_unknown_fields)]` typed Rust structs** per organ:
  - `CameraHwPreset { exposure_ms, gain, white_balance, fov_deg, intrinsics, distortion, preferred_res, preferred_fps }`
  - `MicHwPreset { noise_floor_db, agc_gain, sample_rate_hz, array_geometry_m, echo_cancel_profile, clip_count_hist }`
  - `SpeakerHwPreset { output_device_id, volume_pct, voice_profile_id, latency_offset_ms }`
  - `ActuatorHwPreset { home_pose, workspace_bounds, dpi_scale, max_speed, max_torque_nm }`
  - `LinkHwStats { last_endpoint, avg_rtt_ms, median_rtt_ms, uptime_ratio }`
- **Context-Keyed Auto-Tuning:** Indexed by **`(body_id, organ_id, ambient_bucket)`** (e.g., `low_light`, `bright_day`, `noisy_room`, `quiet_room`, `battery_saver`) so re-entering a familiar light/noise regime restores optimal exposure/gain/noise-gate instantly without recalibrating.
- **Durability:** Atomic write + flush + sync + rename with CRC-32C check under `<connector_data>/organ_memory/<body_id>.bin` (or `.json`). Static/dynamic 3D transforms stay in `tf_tree` / `calibrations.json`, never duplicated here.

### 4.4 `time_sync` & `tf_tree` — Dual-Domain Clocks & Kinematic Transforms
- **Dual-Domain `TimeSync` (Fixes `tick != ms` Ambiguity!):**
  - Never divide milliseconds by `MonotonicTick` (which is a server causal step counter, not wall ms!).
  - On each `POST /heartbeat` round trip, record `(t_send_mono_ns, server_time_ms, server_tick, t_recv_mono_ns)`.
  - Compute `rtt_ms = (t_recv - t_send) / 1e6`; reject outliers (`rtt > 2 × median_rtt` or `> 500 ms`); update `clock_offset_ms` via Cristian/NTP midpoint EMA (`alpha = 0.1` after 3 samples).
  - Emit **real-time** fields (`capture_unix_ns`, `delivery_latency_ms`, `clock_jitter_ms`) separately from the **causal anchor** (`last_server_tick`).
- **Kinematic `TF` Transform Tree (`tf_tree.rs`):**
  - Static rigid mounts (fixed room camera) register directly into `ultron-runtime`'s Horn 3D `BodyCalibrationRegistry`.
  - **Articulated/moving mounts** (wrist camera on robot arm, neck camera on turning head, handheld phone) maintain a timestamped local transform tree (`parent_frame_id -> child_frame_id`, e.g., `world -> base -> torso -> neck -> eye_l` and `world -> base -> shoulder -> hand_cam`), transforming observations into `world` frame using interpolated pose at `capture_unix_ns` before sending `SignalPayload::Geometry`!

### 4.5 `negotiation`, `thermal_governor` & Intra-Body Organ Coupling
- **Real Capability Negotiation (`CapacityState`):**
  - Tracks `{ current, maximum, reserved, available }` across CPU, RAM, VRAM, bandwidth, and sensor channels for all co-running organs.
  - Explicit gap-analysis fallback proposals instead of silent failure:
    - Example: `request: depth_map` on RGB-only webcam -> responds `{ supported: false, fallback_options: ["monocular_proxy_uncalibrated", "unsupported"] }` (never silently fakes metric depth!).
- **4-Tier Thermal & Power Governor** (profile-configurable, e.g., mobile `38/42/47/52 °C`, GPU `70/78/85/92 °C`):
  - `NORMAL`: full negotiated FPS.
  - `WARM`: halve heavy teacher FPS (YOLO/OCR), keep VAD/safety full-rate.
  - `HOT`: freeze non-essential streams, emit `channel_health: "Degraded"`.
  - `CRITICAL`: pause heavy capture/actuation, emit `priority: "critical"` alert + `LocalReflexOverride` if mid-action.
- **Effective FPS:** `min(profile_max_fps, runtime_fps_hint, thermal_cap_fps, battery_cap_fps, network_cap_fps)`.
- **Smart Standby States:** `STREAMING` -> `STANDBY` (differential low-rate + VAD/motion wake) -> `DEEP_REST` (keepalive + critical safety wake only).
- **Intra-Body Cross-Organ Coupling Matrix (`coupling.rs`):**
  Co-mounted organs belonging to the same physical Body publish lightweight local hardware signals (zero Brain round-trip needed!):
  - `Mouth.speaking == true` -> `Mic` activates Acoustic Echo Cancellation / barge-in threshold ducking.
  - `IMU/GPS.high_motion == true` -> `Camera` raises shutter speed / EIS stabilization hint & raises `blur` health threshold.
  - `Battery/Thermal.HOT` -> throttles `Eye` teachers + `Mouth` neural TTS (falls back cleanly to lightweight local voice).
  - `Privacy/Context == "payment"|"bedroom"` -> masks `Screen`/`OCR` immediately.

### 4.6 `sensory_bridge` & `saliency_gate`
- **Single-Authority Guard (`SensorBridgeGuard`):** Exactly one active bridge owns outbound forwarding per `BodyId`; duplicate registration fails closed.
- **Real Saliency & Differential Gating:**
  - Screen/Camera: downsampled luminance/edge `scene_diff_ratio` + `blake2b` frame hash (skip identical idle frames; pass real deltas immediately).
  - Audio: RMS + Silero VAD speech gate (silence skips STT; loud transient alarm/glass-break/impact fires `priority: "critical"`).
  - Desktop/Window/Clipboard/Files: emit strictly on real state transitions.
- **Offline Alert Ring TTL:** Bounded ring buffers `critical` alerts only while disconnected, enforcing **`max_alert_age_ms`** (e.g., `5 s` for cliff/impact, `60 s` for smoke/device fault). Expired transient alerts are dropped on reconnect with a `STALE_ALERTS_DROPPED` summary fault — never triggering false panic from 20-minute-old data!
- **Payload & Redaction Gate:** Runs `consent.rs` masking + validates JSON `<= 1 MiB` (`MAX_HTTP_BODY_BYTES`) + attaches 6-question provenance + preserves real `capture_unix_ns`, `frame_id`, `sequence_id`, `delivery_latency_ms`, and `confidence` (`null` if uncalibrated).

### 4.7 `command_runner` — Durable Safe Execution & Coordination
```text
RECEIVE (Push/Poll) -> HANDLE_ABORTS_FIRST -> CHECK_SAFETY_BOUNDS & CONSENT
  -> CHECK_CAPABILITY -> DURABLE_IDEMPOTENCY_WAL -> COORDINATION_BARRIER
  -> RAII_ACTUATOR_LOCK -> EXECUTE (timeout + abort token)
  -> RE_OBSERVE_REALITY -> POST /outcome (retry until ack) -> COMMIT_WAL & UNLOCK
```
1. **Durable Irreversible Idempotency WAL:** In-flight and recently completed `intent_id`s (especially `allow_irreversible` or non-idempotent actions) persist atomically to `<connector_data>/intent_wal.bin` (bounded 512 entries) until `POST /outcome` is acknowledged — preventing double clicks/payments/actuations across Connector crashes!
2. **Full `ActionIntent.safety_bounds` & `abort_policy` Enforcement (`docs/05 §2.3`):**
   - Rejects irreversible commands when `!safety_bounds.allow_irreversible` or human-confirm consent is missing (`RejectedPrecondition`).
   - Enforces `max_duration_ticks` (mapped to local wall timeout budget), `max_effort_ratio`, and `abort_on_reflex`.
   - Executes exact `abort_policy` (`HaltImmediately | ReturnToSafeState | PauseAndReport`) on timeout/failure/reflex.
3. **Cross-Organ Coordination Barriers (`coordination_group_id`):** Supports ordered or synchronized multi-organ actions (e.g., `stop_walking -> crouch -> grasp`, or `turn_head + look_at`, or `Laptop Hand + Phone Mouth`) with group abort if any member fails or triggers reflex.
4. **RAII Single-Authority Actuator Lock:** Scoped mutex handle carrying `intent_id`; impossible to unlock another command's actuator.
5. **Timeout + Late-Result Discard & Live `aborted_intents[]`:** Immediately cancels matching active tasks (halts TTS, stops cursor/arm trajectory) and discards stale worker completions.
6. **Local E-Stop / Protective Reflex:** Kill-switch hotkey (`Ctrl+Alt+Shift+X`), over-torque, cliff, human collision, or phone call/lockscreen halts motor queue immediately and emits `LocalReflexOverride` + `reflex_reason` + `priority: "critical"`.
7. **Mandatory Real Post-Action Re-Observation:**
   - Move/reach -> real `GetCursorPos` / encoder pose readback + Euclidean error check.
   - Click/type/tap/launch -> real post-action UI/screen diff hash (`observed_post_state_ref`).
   - Speak -> real audio playback start/completion duration.
   - Zero silent hidden retries (Brain decides retries/replans after honest `ActionOutcomeReport`).

### 4.8 `lifecycle`, `recovery`, `pairing`, `security` & `diagnostics`
- **Exact 11-State Organ/Adapter FSM & Allowed Transitions:**

| State | Allowed Next States |
|---|---|
| `UNINITIALIZED` | `DISCOVERED`, `FAILED` |
| `DISCOVERED` | `INITIALIZING`, `OFFLINE` |
| `INITIALIZING` | `CALIBRATING`, `READY`, `FAILED`, `OFFLINE` |
| `CALIBRATING` | `READY`, `DEGRADED`, `FAILED` |
| `READY` | `STREAMING`, `SUSPENDED`, `DEGRADED`, `OFFLINE` |
| `STREAMING` | `READY`, `DEGRADED`, `SUSPENDED`, `RECOVERING`, `OFFLINE` |
| `DEGRADED` | `STREAMING`, `RECOVERING`, `SUSPENDED`, `OFFLINE` |
| `RECOVERING` | `READY`, `CALIBRATING`, `FAILED`, `OFFLINE` |
| `SUSPENDED` | `READY`, `STREAMING`, `OFFLINE` |
| `OFFLINE` | `DISCOVERED`, `INITIALIZING` |
| `FAILED` | `INITIALIZING` *(explicit manual reset only)*, `OFFLINE` |

  *(Illegal jumps such as `OFFLINE -> STREAMING` or `UNINITIALIZED -> STREAMING` are hard-rejected.)*
- **Backoff & Heartbeat Isolation:** Reconnect backoff `1 → 2 → 4 → 8 s` (max 5 attempts -> `FAILED`). Dedicated `1.2 s` heartbeat thread decoupled completely from ML/capture threads so slow inference never trips the `3.6 s` circuit breaker.
- **Security Hardening & Pairing:**
  - `kid` (key ID) + dual-key rotation grace window + revocation endpoint (`DELETE /body/auth/{body_id}`).
  - Optional asymmetric **Ed25519 / mTLS** for remote Bodies; **per-body scoped gateway credentials** (a compromised `ws_gateway` must NOT hold a single master secret capable of forging every Body!).
  - Optional **X25519 ECDH + AES-256-GCM (`3600 s` rotation)** app-layer envelope for untrusted WAN/relay hops.
  - Restricted **OS DACLs** on Windows `CreateFileMapping` SHM (`0600` equivalent on Linux `shm_open`) + seqlock header.
  - Onboarding CLI generates `>=32-byte` random secret, stores in OS credential vault / restricted file permissions (never committed to git!).
- **Live Digital Twin Telemetry Stream + Atomic Rolling-20 Diagnostics:**
  - Structured live snapshot per organ: `focus_region`, `ignored_count`, `noise_floor_db`, `fatigue_score`, `actual_vs_target_fps`, `calibration_drift`, `thermal_tier`, `rtt_ms`, `dropped_frames`, `active_ep`, `fsm_state`.
  - Crash/latency/thermal histograms (`p50/p95/p99`) written atomically (temp + sync + rename), rolling cap 20 per category.
  - Optional startup SHA-256 manifest verification across Connector binaries, native DLLs, plugins, and `.onnx` model files.

---

## 5. Recommended Folder Layout & Ultra-Fast Build Stack

Keep **`E:\ULTRON\Cargo.toml`** (`ultron-contracts`, `ultron-core`, `ultron-store`, `ultron-runtime`) strictly isolated (`LOCK_PKGS=4`).

```text
E:\ULTRON\
├── crates\                    # Pure ULTRON Brain + Store + Runtime (UNCHANGED)
├── docs\00..07_*.md           # Canonical Specs
├── connector\                 # Separate Cargo workspace (std + windows-rs + zero-copy IPC)
│   ├── Cargo.toml
│   ├── profiles\              # 11 declarative body-class JSON profiles
│   └── src\
│       ├── registry.rs        # Hierarchy, Sense Identity, 6-Q provenance, session_id
│       ├── consent.rs         # 16-capability revocable matrix + privacy redaction
│       ├── discovery.rs       # OS probes + hotplug debounce + WM_POWERBROADCAST
│       ├── plugin_host.rs     # Out-of-process ULTF / versioned C-ABI sidecar host
│       ├── organ_memory.rs    # Typed deny_unknown_fields context-keyed HW presets
│       ├── time_sync.rs       # Dual-domain RTT offset EMA + causal tick anchor
│       ├── tf_tree.rs         # Timestamped kinematic transform chain (parent_frame_id)
│       ├── negotiation.rs     # CapacityState + fallback proposals + 4-tier thermal gov
│       ├── coupling.rs        # Intra-body cross-organ signals (AEC, stab, thermal)
│       ├── sensory_bridge.rs  # SaliencyGate + SensorBridgeGuard + TTL alert ring
│       ├── command_runner.rs  # Durable WAL + safety_bounds + barriers + post-check
│       ├── transport.rs       # ConnectorTransport trait (HttpJsonV1, Pipe/UDS, Push, failover)
│       ├── ipc_shm.rs         # DACL-restricted zero-copy SHM ring + ULTF header + seqlock
│       ├── ws_gateway.rs      # TLS/WSS/QUIC + E2E X25519/AES-GCM + pre-decode DoS guards
│       ├── lifecycle.rs       # Strict 11-state FSM table + backoff + 1.2 s heartbeat
│       └── diagnostics.rs     # Live Twin telemetry + rolling-20 reports + SHA-256 manifest
└── organs\                    # Separate Cargo/C++20 workspace (+ minimal Python uv for export/Blender)
    ├── eye\                   # C++20 retina/optics + ort (YOLO11n, MediaPipe, PP-OCR)
    ├── ear\                   # rustfft 64-band Mel cochlea + ITD + sherpa-onnx (VAD + Whisper)
    ├── mouth\                 # sherpa-onnx (Piper VITS offline TTS) / SAPI5 + barge-in
    ├── manipulator\           # TrajectoryEngine + MotorQueue + windows-rs DXGI/UIA/SendInput
    └── twin_blender\          # Blender 5.3 bpy bridge (connects via ConnectorTransport / ws_gateway)
```

### Target Build & Hardware Stack (Windows 11, `i7-14650HX`, `16 GB RAM`, `RTX 5060` 8 GB VRAM)
- **CRT ABI Rule:** Pin **dynamic MSVC runtime (`/MD`)** consistently across Rust (`-C target-feature=-crt-static`), C++20 DLLs, and `sherpa-onnx` builds to prevent linker/heap crashes.
- **ML Execution Provider Fallback Chain:** **`TensorRT EP -> CUDA 12.8+ EP -> DirectML EP -> CPU`** (RTX 5060 Blackwell is Compute Capability **12.0**, requiring **CUDA 12.8+** to avoid `CUDA_ERROR_INVALID_PTX`; non-NVIDIA/Jetson/Pi/future devices degrade gracefully without code edits!).
- **Capture:** **`DXGI Desktop Duplication` (`windows-rs`)** (~1–3 ms GPU frame, recovering automatically from `DXGI_ERROR_ACCESS_LOST`).
- **Python (`uv`) Scope:** Strictly offline `.onnx` model export + **Blender 5.3 `bpy`** simulation bridge (zero Python/GIL in always-on production loops).
- **Scale Path (`1 -> 100k+` Bodies):** Connector remains identical — swap `endpoint_urls[]` from localhost `:7979` to a sharded gateway/router cluster using the same `ULTF` framing, `session_id`, `server_epoch`, and per-body credentials.

---

## 6. Build Order & Zero-Mock Acceptance Verification (`docs/05 §4.1`)

### Build Sequence
1. **Step 0 — `ultron-contracts` & `ultron-runtime` Prerequisites (`§1.2`):** `target_body_selection` filtering for intents & `LanguageOutboundSpec`, `POST /capability` owner check, `server_epoch`/`kid`/revocation, and optional push/long-poll abort channel.
2. **Step 1 — Core Connector (`connector/`):** `transport` + `lifecycle` (11-state table, `1.2 s` heartbeat) + `registry`/`consent` + `organ_memory` (typed) + `time_sync` (dual-domain) + `negotiation`/`coupling` + `sensory_bridge` + `command_runner` (durable WAL, `safety_bounds`, barriers, real post-check) + `diagnostics`.
3. **Step 2 — Discovery, `tf_tree`, IPC & Plugins:** `discovery`/`hotplug`/`WM_POWERBROADCAST` + `tf_tree` + DACL-protected `ipc_shm` (`ULTF` header) + `plugin_host`.
4. **Step 3 — Local Organs:** `manipulator` + `ear` + `mouth` + `eye` connected strictly through `connector/`.
5. **Step 4 — Remote Gateway & Simulation:** `ws_gateway` (E2E + DoS guards + binary framing) + remote desktop sandbox + Android companion APK + Blender 5.3 Digital Twin.

### Mandatory Live Acceptance Tests (Zero Mocks, Zero Silent Failures)
| Test | Must Prove |
|---|---|
| **Multi-Body Isolation & Speech Routing** | `cam_1` never pops `arm_1`'s intent/abort; `Phone Ear` stimulus routes `outbound_comm` strictly to `Phone Mouth` (`target_body_selection`). |
| **Unplug / Cover Sensor** | Unplug/cover emits `Unavailable`/`Occluded` + `AbsentSignal` within 1 cycle — zero fake zeros. |
| **Privacy Redaction & Consent** | Opening a payment/password context or revoking `screen_capture` masks payload (`privacy_masked`) & blocks unauthorized actuation. |
| **Typed `OrganMemory` Isolation** | Unknown/semantic fields fail deserialization (`deny_unknown_fields`); ambient-bucket presets reload cleanly across reconnect. |
| **Durable Idempotency Across Crash** | Killing Connector *after* irreversible action and *before* `POST /outcome` ack does **not** execute the action twice on restart. |
| **`safety_bounds` & `coordination_group`** | Disallowed irreversible action returns `RejectedPrecondition`; failing step 1 of a 2-organ barrier aborts step 2 immediately. |
| **Push Abort & Local E-Stop** | `<5 ms` abort/kill-switch halts active action & delivers `LocalReflexOverride` (`priority: "critical"`). |
| **Offline Alert TTL** | Stale transient alert past `max_alert_age_ms` is dropped on reconnect (no false panic) with `STALE_ALERTS_DROPPED` fault. |
| **Dual-Domain Time Sync** | Simulated `80 ms` RTT reports accurate `delivery_latency_ms` without treating `MonotonicTick` as ms. |
| **Kinematic `TF` Chain** | Rotating parent frame (`neck`/`arm`) transforms child camera geometry into the exact `world` pose. |
| **Sleep/Wake & `DXGI_ERROR_ACCESS_LOST`** | Simulated sleep/display-reset recovers DXGI/WASAPI cleanly via FSM without crash loop or stuck `STREAMING`. |
| **Crypto Rotation & Revocation** | Dual-key `kid` rotation accepts new key seamlessly; revoked `body_id` returns `403` immediately. |
| **SHM DACL & Pre-Decode DoS** | Oversize/decompression-bomb JPEG and unmasked client WS frames are rejected before decode; foreign local process denied SHM access. |
| **Illegal FSM Jump Rejection** | Direct `OFFLINE -> STREAMING` or `UNINITIALIZED -> STREAMING` transition is hard-rejected. |
| **Slow ML Isolation** | Blocking teacher worker for `5 s` never delays `1.2 s` heartbeats or trips the `3.6 s` circuit breaker. |
| **Plugin Crash Containment** | Killing a `plugin_host` sensor sidecar marks only that channel `Unavailable`; all other organs keep running. |
| **EP Fallback Chain** | Missing TensorRT/CUDA falls back cleanly (`DirectML`/`CPU`) and reports `active_ep` honestly in telemetry. |
| **Workspace Purity** | `E:\ULTRON\Cargo.lock` stays strictly `LOCK_PKGS=4`; `ultron-contracts` & `ultron-core` remain `#![no_std]` zero-dep. |
