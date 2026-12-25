# 06 — Universal Body & Sensor Data Catalog (Audited)

> Complete audited reference of **what data every Body & Sensor sends into ULTRON**, **what ULTRON sends back (`ActionIntent`)**, **what feedback returns (`ActionOutcomeReport`)**, **exact live contract quirks**, and **missing runtime knobs** — grounded strictly in `crates/ultron-contracts/src/envelopes.rs`, `crates/ultron-core/src/kernel.rs`, `crates/ultron-core/src/spatial.rs`, `crates/ultron-runtime/src/lib.rs`, and `crates/ultron-runtime/src/watchdog.rs`.
> Adding any new hand, leg, mouth, camera, mic, phone, desktop body, or digital twin sensor requires **zero new HTTP endpoints** — just register a new `body_id` via `POST /capability`.

---

## 1. Hard Boundary Rules (What Must NEVER Enter the Brain)

1. **No raw media blobs:** Never send raw 4K RGB/YUV frames or raw PCM audio streams into `ultron-runtime`. Edge sensors extract differential structural measurements locally and send only changes + anomalies (plus steady-state heartbeats every `1.2 s`).
2. **No hidden simulator ground truth:** In any 3D Universe / digital twin, true door-lock states, hidden object positions, or true weather variables stay inside the Simulation Engine. ULTRON only sees **fallible sensor estimates**.
3. **No fabricated zeros for missing data:** If a sensor fails, is occluded, or loses signal, send `null` (`Unknown`) for missing fields, set `channel_health` to `"Degraded" | "Occluded" | "Unavailable" | "Unknown"`, or send `payload_type: "absent_signal"`. Never send `0`, `0.0`, `false`, or `""` to hide a fault.
4. **No uncalibrated certainty lies:** `confidence` must be calibrated in `[0.0, 1.0]` or `null` (`Unknown`). `BrainKernel` automatically clamps any observation above its Body's advertised `trust_tier`.
5. **No semantic truth or hardcoded affordances from models:** Vision/ASR/LLM outputs are fallible measurements or unverified `Hypothesis` inputs — never direct `Verified` World writes, Goal edits, or pre-solved object affordances.
6. **Server owns time:** Clients may pass optional `capture_clock` (alias: `tick`) `<= server_tick` to reflect capture latency. Any future clock (`> server_tick`) is clamped and emits `CLIENT_CLOCK_CLAMPED`.
7. **Shared unit & coordinate convention:** `SpatialWorldIndex` assumes one consistent unit & axis frame across all Bodies (default `voxel_size = 1.0`, `max_speed_per_tick = 2.0`). Pick one convention (e.g., meters, right-handed Y-up) and keep all eyes, hands, and legs consistent — mixing centimeters with meters triggers `SPATIAL_TELEPORT_ANOMALY`.

---

## 2. Full `CapabilityAdvertisement` Schema (`POST /capability`)

| Field | Type | Required | Notes |
|---|---|---|---|
| `body_id` | string | Yes | Unique immutable Body identity (determines provenance source key `body_id:channel`). |
| `origin_label` | string | No | Human-readable label (defaults to `body_id`). |
| `trust_tier` | float `[0..1]` | No | Hard ceiling for observation confidence (default `0.8`). Observations above this are clamped + faulted. |
| `health` | enum | No | `"Ready"` (default), `"Degraded"`, `"Unavailable"`. Only `"Ready"` Bodies get selected for autonomous intents. |
| `modalities` | array | No | `[{ channel_name, reference_frame, nominal_reliability }]` (shorthand: `channels: ["vision", ...]`). |
| `primitives` | array | No | `[{ primitive_name, reversibility, constraint_tags[] }]` (shorthand: `["grasp", ...]`). `reversibility`: `"Reversible" | "PartiallyReversible" | "Irreversible"`. |
| `telemetry.latency_ticks_estimate` | uint | No | Estimated round-trip delay in ticks (default `1`). |
| `telemetry.load_ratio` | float \| `null` | No | `[0..1]` CPU/actuator load or `null`. |
| `telemetry.energy_ratio` | float \| `null` | No | `[0..1]` battery/power or `null`. |
| `telemetry.active_faults` | string[] | No | Active peripheral fault strings. |

---

## 3. Common Envelope Fields (Every Sensor Reading — `POST /observe` or `POST /step`)

| Field | Type | Required | Purpose |
|---|---|---|---|
| `body_id` | string | Yes | Registered immutable identity of the device/organ. |
| `channel` | string | Yes | Advertised modality channel (unregistered Body or unadvertised channel is quarantined as `Hypothesis` clamped `<= 0.30`). |
| `observation_id` | string | No | Unique ID for provenance (`obs-...` / `obs-async-...` minted automatically if omitted). |
| `entity_id` | string | No | Optional entity hint (`"cup_1"`, `"valve_live"`). Preserved on both `structured_features` and `attributes` (see §4). |
| `capture_clock` | uint | No | Alias: `tick`. Must be `<= server_tick`; future values are clamped + emit `CLIENT_CLOCK_CLAMPED`. |
| `delivery_latency_estimate` | uint | No | Transport delay estimate in ticks (default `0`). |
| `confidence` | float \| `null` | No | `[0.0, 1.0]` calibrated reliability, or `null` = `Unknown` (`0.0` certainty floor inside kernel & runtime — never coerced to `0.25`/`0.5`). |
| `channel_health` | enum | No | `"Ok"` (default), `"Degraded"`, `"Occluded"`, `"Unavailable"`, `"Unknown"`. |
| `priority` | enum | No | `"normal"` (default, latest-wins coalesced), `"high"`, `"critical"` (zero-drop priority lane; **bypasses mute**). |
| `enqueue` | bool | No | `true` = `202 Accepted` latest-wins coalescing per `(body_id, channel, entity_key)`; `false` = sync `200 OK`. |
| `payload_type` | enum | No | Auto-detected or explicit — one of the 6 `SignalPayload` types below. |

### Optional Operational Control Headers & Routes
- **Auth header:** `Authorization: Bearer <ULTRON_API_TOKEN>` (required on all routes except `GET /health` when token is enabled).
- **Watchdog keepalive (`POST /heartbeat`):** `{ body_id, steady_state: bool }` every `1.2 s` -> returns `{ circuit_state, fps_hint, server_time_ms }`. (`3` misses = `3.6 s` -> `Open`, cooldown `5 s` -> `HalfOpen`, backoff `1 -> 2 -> 4 -> 8 s`, `>=5` failures -> `ManualRecoveryRequired`.)
- **Selective listen / throttle (`POST /body/control`):** `{ body_id, listen_enabled?, mute_channels?, unmute_channels?, fps_cap_hz?, reset_circuit? }`. Critical alarms / `Unavailable` / `Occluded` / `AbsentSignal` **always bypass mute**.
- **Adaptive `fps_hint`:** Runtime returns `30 -> 15 -> 5` Hz cap dynamically under inbox load.
- **Max HTTP payload:** `1 MiB` (`413 Payload Too Large`); header cap `16 KiB` (`431`); bounded queue (`429 Too Many Requests` with `Retry-After: 1`).

---

## 4. The 6 Universal `SignalPayload` Types (Exact Live Semantics)

| `payload_type` | Required Keys | Exact Live Kernel Behavior (`kernel.rs`) |
|---|---|---|
| `structured_features` | `features: { key: bool \| num \| str \| null }` | Commits `entity_id` (or `ent-<obs_id>`), detects same-tick conflicts, **drives automatic `diff_features()` causal learning**. Supports `"high_stakes": true`. Non-finite numbers -> `UNKNOWN_NON_FINITE` + fault. |
| `attributes` | `attributes: { key: num \| null }` | Pure numeric readings. With `entity_id`, preserves exact numeric/`null` values as `StructuredFeatures` on that `entity_id` (and enables `diff_features()` causal learning!). Without `entity_id`, commits `attr-<channel>`. |
| `geometry` | `coordinates: [f64...]`, `extents?: [f64...]` | Needs **>= 2 finite coordinates** (2D defaults `z = 0.0`). **`extents` are FULL `[w, h, d]`** (kernel multiplies by `0.5` for `half_extents`; defaults to `[1, 1, 1]`). **Skipped** in `SpatialWorldIndex` if status is `Hypothesis` (e.g., `Degraded`/`Occluded`). |
| `surface_tokens` | `tokens: [string...]` | Ungrounded label tokens. Runs 4-signal `Meaning` grounding + ambiguity check; does **not** create `WorldEntity` or trigger causal learning. |
| `transduced_text` | `surface_text`, `source_label?` | Raw speech/OCR text. Runs `Meaning` grounding; does **not** store beliefs (use `POST /language/inbound` to store as `Hypothesis`). |
| `absent_signal` | `reason` | Explicit sensor drop / occlusion / fault marker. Logs `ABSENT_SIGNAL` `HealthFault`, **bypasses mute**, keeps `SafeHold`. |

> **Multi-Object Coalescing Key:** `BodyInbox.latest_obs` coalesces strictly by **`(body_id, channel, entity_key)`**. Under `enqueue: true`, `cup_1` and `door_1` on `("twin_eye_left", "vision")` coalesce independently (`cup_1` updates `cup_1`, `door_1` updates `door_1`) without overwriting each other.

---

## 5. Complete Per-Body & Per-Organ Sensor Data Catalog

### 5.1 Eye / Vision (`cam_0`, `twin_eye_left`, `twin_eye_right`)
- **Channels:** `"vision"`, `"vision_depth"`, `"vision_diff"`
- **Data Fields:**
  - `entity_id` (per tracked object), `geometry` (`[x, y, z]`, FULL `[w, h, d]`)
  - `structured_features`: `visible` (`bool`), `motion_detected` (`bool`), `motion_mag` (`0..1`), `scene_diff_ratio` (`0..1`), `luminance` (`0..1`), `blur_score` (`0..1`), `glare` (`bool`), `label_token` (`str`), `state_token` (`str|null`), `distance_m` (`num|null`), `color_dom` (`str|null`), `occluded_pct` (`0..1`), `zone_id` (`str`).
- **Health Mapping:** dark/blur/fog -> `"Degraded"`; blocked -> `"Occluded"`; unplugged/blank -> `"Unavailable"` + `absent_signal`.
- **Primitives:** `look_at`, `pan_tilt`, `zoom`, `capture_high_res`.

### 5.2 Ear / Mic / Audio (`mic_0`, `twin_ear_left`, `twin_ear_right`)
- **Channels:** `"audio"`, `"audio_vad"`, `"asr_text"`
- **Data Fields:** `rms_db`, `speech_active` (`bool`), `sound_detected` (`bool`), `sound_class` (`str`), `azimuth_deg` (`-180..180|null`), `elevation_deg` (`num|null`), `snr_db` (`num|null`), `clipping` (`bool`), `pitch_hz` (`num|null`), `wake_trigger` (`bool`), `language_hint` (`str|null`), `speaker_id_hint` (`str|null`, fallible).
- **Text:** `transduced_text` / `POST /language/inbound` (`Hypothesis` only!).
- **Priority:** smoke/siren/scream/glass-break -> `priority: "critical"`.
- **Primitives:** `listen_focus`, `mute_channel`, `adjust_gain`.

### 5.3 Mouth / Speaker / Voice Output (`twin_mouth`, `speaker_0`)
- **Channels:** `"voice_out"`, `"speech_status"`
- **Data Fields:** `speaking` (`bool`), `last_utterance_id` (`str|null`), `utterance_completed` (`bool`), `barge_in_detected` (`bool` — user interrupted!), `volume_pct` (`0..100`), `ducking_active` (`bool`), `tts_duration_ms` (`num|null`), `audio_device_ready` (`bool`).
- **Primitives:** `speak`, `stop_speaking`, `set_volume`, `play_tone`.
- *(Note: text phrasing comes from an external replaceable TTS/Language codec driven by Brain's `outbound_comm`, never hardcoded inside Brain.)*

### 5.4 Hands / Arms / Fingers / Tactile (`twin_hand_left`, `twin_hand_right`, `robot_arm_0`)
- **Channels:** `"joint_pose"`, `"tactile"`, `"force_torque"`
- **Data Fields:**
  - `geometry`: palm/tip `[x, y, z]`, gripper FULL `[w, h, d]`.
  - `structured_features`: `shoulder_pitch`, `shoulder_yaw`, `elbow_flex`, `wrist_roll`, `wrist_pitch`, `grip_aperture` (`0..1`), `finger_contact_thumb..pinky` (`bool`), `force_n`, `torque_nm`, `slip_detected` (`bool`), `surface_temp_c` (`num|null`), `holding` (`bool`), `held_entity_id` (`str|null`), `bimanual_shared_target` (`str|null`), `collision` (`bool`), `joint_limit_hit` (`bool`), `target_reached` (`bool`).
- **Local Reflex:** over-torque / human collision / burn temp -> halt inside Body adapter + `priority: "critical"` + `POST /outcome` (`LocalReflexOverride` + `reflex_reason`).
- **Primitives:** `reach_to`, `move_hand`, `grasp`, `release`, `push`, `pull`, `press`, `turn_dial`, `carry_to`, `open_grip`.

### 5.5 Legs / Feet / Balance / Locomotion (`twin_legs`, `mobile_base_0`)
- **Channels:** `"locomotion"`, `"foot_contact"`, `"odometry"`
- **Data Fields:** `geometry` (`[x, y, z]`, FULL `[w, h, d]`), `heading_deg` (`0..360`), `speed_mps`, `vx`, `vy`, `vz`, `left_foot_contact` (`bool`), `right_foot_contact` (`bool`), `left_pressure_n`, `right_pressure_n`, `ground_slope_deg`, `slip_detected` (`bool`), `obstacle_dist_m` (`num|null`), `obstacle_dir_deg` (`num|null`), `cliff_detected` (`bool` -> `priority: "critical"`), `step_count`, `balance_margin` (`0..1`; `<0.15` -> `priority: "critical"`), `posture` (`"standing"|"walking"|"crouching"|"seated"|"fallen"`), `stuck` (`bool`), `zone_id` (`str`).
- **Primitives:** `walk_to`, `turn_to`, `step_forward`, `step_back`, `strafe`, `crouch`, `stand`, `sit`, `stop_halt`.

### 5.6 Head / Neck / Vestibular IMU (`twin_head_imu`)
- **Channels:** `"imu"`, `"gaze"`
- **Data Fields:** `yaw_deg`, `pitch_deg`, `roll_deg`, `gyro_x/y/z` (`deg/s`), `accel_x/y/z` (`m/s^2`), `gaze_hit_entity` (`str|null`), `gaze_hit_dist_m` (`num|null`), `head_tracking_locked` (`bool`).
- **Primitives:** `turn_head`, `track_entity`, `reset_head_pose`.

### 5.7 Torso / Skin / Impact / Proprioception (`twin_torso_skin`)
- **Channels:** `"body_skin"`, `"impact"`
- **Data Fields:** `contact_zone` (`str` — `"chest"|"back"|"shoulder_l"|"shoulder_r"|...`), `contact_pressure_n`, `impact_g` (`num` — sudden collision shock -> `priority: "critical"`), `ambient_skin_temp_c`, `joint_temp_max_c`, `structural_integrity` (`0..1`), `damaged` (`bool`), `moisture_detected` (`bool`).

### 5.8 Proximity / Depth / LiDAR / Ultrasonic / Radar (`lidar_0`, `prox_ring_0`)
- **Channels:** `"depth_range"`, `"lidar_sectors"`
- **Data Fields:** `nearest_dist_m` (`num|null`), `nearest_bearing_deg` (`num|null`), `sector_front_m`, `sector_left_m`, `sector_right_m`, `sector_rear_m` (`num|null`), `cliff_drop_m` (`num|null`), `occlusion_wall` (`bool`), `point_density` (`0..1`).
- **Health:** out-of-range / dust / IR interference -> `null` or `"Degraded"`.

### 5.9 Olfactory / Chemical / Air / Gas (`chem_sensor_0`)
- **Channels:** `"air_chem"`, `"gas_safety"`
- **Data Fields:** `co2_ppm`, `co_ppm`, `voc_ppb`, `methane_ppm`, `smoke_density`, `pm25_ug_m3`, `odor_token` (`str|null`), `air_quality_index` (`num|null`).
- **Priority:** `co_ppm` / `methane_ppm` / `smoke_density` spike -> `priority: "critical"`.

### 5.10 Power / Battery / Thermal / Internal Body Telemetry (Every Body)
- **Via `POST /capability` `telemetry`:** `health`, `latency_ticks_estimate`, `load_ratio`, `energy_ratio`, `active_faults[]`.
- **Via `structured_features`:** `battery_pct`, `charging` (`bool`), `watt_draw` (`num`), `voltage_v`, `battery_temp_c`, `cpu_temp_c`, `gpu_temp_c`, `ram_free_mb`, `packet_loss_pct`, `clock_jitter_ms`, `uptime_s`, `thermal_throttled` (`bool`).

### 5.11 Storage / Inventory / Carried Objects (`inventory_0` — Universe Storage Zone)
- **Channels:** `"inventory"`, `"container_state"`
- **Data Fields:** `container_id` (`str`), `slot_count` (`num`), `slots_used` (`num`), `total_weight_kg` (`num`), `max_weight_kg` (`num`), `item_present` (`bool`), `item_id` (`str|null`), `item_category` (`str|null`), `item_broken` (`bool`).
- **Primitives:** `store_item`, `retrieve_item`, `open_container`, `close_container`.

### 5.12 Environment / Universe / Weather / Time Sensors (`env_room_0`, `env_weather_0`, `safety_alarm_0`)
- **Channels:** `"environment"`, `"weather"`, `"safety_alarm"`, `"object_state"`, `"clock_context"`
- **Data Fields:**
  - Climate & light: `zone_id`, `temp_c`, `humidity_pct`, `pressure_hpa`, `light_lux`, `wind_mps`, `rain_intensity` (`0..1`), `fog_density` (`0..1`).
  - Peripheral time context (never overrides server `tick`!): `time_of_day_hr` (`0..24`), `is_daylight` (`bool`), `day_index` (`num`), `season_token` (`str`).
  - Safety alarms (`priority: "critical"`): `smoke_detected`, `fire_detected`, `gas_leak`, `water_leak`.
  - Interactive objects: `power_on`, `door_open`, `locked`, `switch_state`, `fill_level_pct`, `weight_kg`, `broken`, `charging`.
- **Primitives:** `toggle`, `open`, `close`, `lock`, `unlock`, `set_level`, `reset`.

### 5.13 Desktop / OS Computer-Use Body (`desktop_os` — separate `BodyId`)
- **Channels:** `"screen_ui"`, `"accessibility"`, `"os_system"`, `"clipboard"`, `"process"`, `"browser_ui"`, `"filesystem"`
- **Data Fields:**
  - UI/Screen: `active_app`, `active_window_title`, `screen_changed` (`bool`), `frame_hash`, `cursor_x`, `cursor_y`, `screen_w`, `screen_h`, `focused_role`, `focused_label`, `ui_element_count`, `modal_dialog_open` (`bool`), `auth_or_captcha_blocked` (`bool`).
  - System/Process: `cpu_pct`, `ram_free_mb`, `disk_free_gb`, `network_online` (`bool`), `last_cmd_exit_code` (`num|null`), `stdout_changed` (`bool`), `stderr_error` (`bool`), `download_active` (`bool`), `clipboard_changed` (`bool`).
  - Browser/Files: `active_url_origin` (`str|null`), `page_loading` (`bool`), `watched_path_changed` (`str|null`), `file_size_bytes` (`num|null`).
  - `geometry`: focused UI bbox `[x, y]`, FULL `[w, h]`.
  - `transduced_text`: OCR / accessibility text (strictly untrusted external content!).
- **Primitives:** `move_cursor`, `click`, `double_click`, `right_click`, `type_text`, `hotkey`, `scroll`, `focus_window`, `launch_app`, `close_window`, `read_screen`.

### 5.14 Mobile / Android Body (`phone_0`)
- **Channels:** `"mobile_ui"`, `"mobile_sensors"`, `"notifications"`, `"location"`
- **Data Fields:** `foreground_app`, `screen_on` (`bool`), `battery_pct`, `charging` (`bool`), `thermal_c`, `network_type` (`"wifi"|"5g"|"offline"`), `lat`, `lon`, `speed_mps`, `proximity_near` (`bool`), `light_lux`, `ringer_mode`, `call_active` (`bool`).
- **Primitives:** `tap`, `swipe`, `type_text`, `open_app`, `back`, `home`, `speak`, `vibrate`.

### 5.15 Language / Text Codec Peripheral (`POST /language/inbound`)
- **Fields:** `source_observation`, `surface_text`, `candidate_propositions[]` (`subject_hint`, `predicate_hint`, `object_hint`, `requested_effect_hint`, `causal_why_hint`), `ambiguity_markers[]`, `encoding_confidence` (`0..1|null`), `is_question` (`bool`), `is_external_claim` (`bool` — forces unverified `Hypothesis`).
- **Brain Out (`outbound_comm`):** `intent_kind` (`Report|ClarifyAmbiguity|ReportUnknown|AskVerification|RefuseSafeHold|AcknowledgeGoal`), `grounded_claims[]`, `explicit_unknowns[]`, `caveats[]`, `question_to_ask`.

### 5.16 Social / Multi-Agent Observation (Future Social Zone)
- **Channels:** `"social_agent"`
- **Data Fields:** `entity_id`, `geometry` (`[x,y,z]`, FULL `[w,h,d]`), `agent_id`, `distance_m`, `facing_self` (`bool`), `gaze_target` (`str|null`), `observed_action` (`str`), `response_delay_ms`, `speaking` (`bool`). Utterances go through `POST /language/inbound` -> `TheoryOfMind` isolated from `SingleWorld`.

---

## 6. Round-Trip Control, Fault Codes & Core Limits

### 6.1 Brain -> Body (`outbound_intents[]`)
- Fields: `intent_id`, `desired_effect`, `parameters` (`Map<String, String>`), `preconditions_expected[]`, `predicted_outcome_summary`, `validity_timeout_ticks`, `reversibility_class`, `safety_bounds` (`max_duration_ticks`, `max_effort_ratio`, `allow_irreversible`, `abort_on_reflex`), `abort_policy` (`HaltImmediately|ReturnToSafeState|PauseAndReport`), `target_body_selection`.

### 6.2 Body -> Brain (`POST /outcome`)
- All 9 `execution_status` values: `"ObservedEffect"`, `"NoObservableChange"`, `"RejectedPrecondition"`, `"LocalReflexOverride"`, `"Timeout"`, `"Failed"`, `"Unknown"`, `"Cancelled"`, `"Preempted"`.
- Fields: `intent_id`, `execution_status`, `observed_post_state_ref?`, `observed_effects?`, `reflex_reason?`, `completion_clock?`, `observations[]?`, `mode?: "step" | "direct"`.

### 6.3 Fault Codes Emitted by Brain / Runtime
| Code | Trigger |
|---|---|
| `CHANNEL_Unavailable` / `CHANNEL_Unknown` | Sensor dropped or unknown health |
| `ABSENT_SIGNAL` | Explicit `absent_signal` payload |
| `UNREGISTERED_BODY_IDENTITY` | Unknown `body_id` (quarantined `Hypothesis <= 0.30`) |
| `UNADVERTISED_MODALITY_CHANNEL` | Channel not listed in `POST /capability` |
| `CONFIDENCE_EXCEEDS_BODY_TRUST_TIER` | Observation confidence clamped to `trust_tier` |
| `NON_FINITE_FEATURE_REJECTED` | `NaN`/`Inf` coerced to `UNKNOWN_NON_FINITE` |
| `DEGRADED_READING_IGNORED_ANTI_REGRESSION` | Degraded reading blocked from overwriting `Observed`/`Verified` |
| `CLIENT_CLOCK_CLAMPED` | Future client `capture_clock`/`tick` clamped to server tick |
| `SPATIAL_TELEPORT_ANOMALY` | `||dp|| / dt > max_speed_per_tick` |
| `BODY_HEARTBEAT_TIMEOUT` / `BODY_CIRCUIT_HALF_OPEN` | Watchdog `3.6 s` timeout / `5 s` cooldown probe |
| `UNMATCHED_OR_DUPLICATE_OUTCOME` | Unknown/expired/duplicate `intent_id` |
| `AMBIGUOUS_MULTI_REPORT_ATTRIBUTION` | Multiple simultaneous outcomes lacking explicit `observed_effects` |

### 6.4 Key Hard Bounds Currently Enforced
- `MAX_ATTENTION_ITEMS = 256` | `MAX_SPATIAL_ENTITIES = 256` | `MAX_COALESCED_SLOTS = 2048` | `MAX_PRIORITY_ITEMS = 512` (critical alarms never dropped!) | `MAX_RECENT_FAULTS = 256` | `MAX_HTTP_BODY_BYTES = 1 MiB` | `MAX_EVENTS_QUERY_LIMIT = 512`.

---

## 7. Completed Production Upgrades & Remaining External Boundaries

**All 9 engineering upgrades implemented & verified:**
1. **Materialized `ULTRSNP2` state snapshots + cold WAL archiving (`ultron-store`):** Bounded live-state binary snapshots with legacy `ULTRSNP1` read fallback, cold segment rotation under `archive/wal-<from>-<to>.log`, fail-closed legacy v1 append rejection, and configurable retention caps (`max_archived_segments`, `max_archive_bytes`).
2. **Per-Body HMAC-SHA256 auth (`POST /body/auth/register`, `GET /body/auth/status`):** Optional RFC 2104 signing via `X-Ultron-Body-Id`, `X-Ultron-Nonce`, `X-Ultron-Signature` over `raw_path` (including `?query`), durable monotonic nonce ledger (`body_auth_nonces.json`), top-level and nested `observations[].body_id` spoofing checks (`403`), and operator-route gating (`api_token` required on sensitive ops/register routes when body auth is enforced).
3. **Cross-body 3D frame calibration (`POST /body/calibration`, `GET /body/calibration`):** Persistent (`calibrations.json`) rigid/similarity `T_body_to_world` with Horn (1987) quaternion correspondence solver (rejects `<3` collinear points and negative-scale reflections); transforms 2D/3D `geometry` coordinates and rotated AABB extents into unified World frame before `BrainKernel`.
4. **Interruptible action control (`POST /intents/control`):** Live `progress` (`0.0..=1.0`), `cancel`, and `preempt` backed by typed `KernelEvent` variants (`IntentProgressUpdated`, `IntentCancelled`, `IntentPreempted`) and surfaced via bounded, body-scoped `aborted_intents[]` in `GET /intents/poll`.
5. **Closed multi-step plan executor (`ultron-core/src/kernel.rs`):** Tracks `PlanExecutionCursor` (`goal_predicates`, `next_step_idx`, `last_dispatched_intent_id`, `verified_steps_executed[]`), clears cursor cleanly on expiry/cancel/preempt/goal-change/non-step decision without falsifying skill failures, aborts & records skill failure strictly on empirical execution/effect mismatch, and synthesizes `MacroSkill` without double-applying nested macro effects.
6. **Idle-time consolidation scheduler (`--idle-consolidation-ms M`):** Runs `run_consolidation_if_due` inside `tick_coordinator_loop` using monotonic `Instant` when idle; checks inbox (`MsgPriority::Critical` preemption counter) strictly **before** starting (each consolidation cycle executes synchronously under the runtime lock and is not preemptible mid-cycle).
7. **Disk-backed unbiased long-term memory index (`GET /memory/search?q=<token>&limit=<n>`):** Binary inverted index `memory_index.bin` (`ULTRIDX1`, CRC-32C & bounds checked, `MAX_INDEX_BYTES = 128 MiB`) protecting failure/contradiction/fault docs during batch eviction and reserving matching protected slots in search results across cold restarts.
8. **Ops essentials:** `GET /metrics` (Prometheus & `?format=json`, tracking all `>=400` handler errors), `POST /backup` (self-overlap-safe SHA-256 verified `manifest.json` bundle), `--config PATH` + `POST /config/reload` (reports ignored restart-only keys), shared `--checkpoint-every-events N` across mutating routes, and graceful worker-drain-then-tick-drain-then-single-checkpoint `POST /shutdown`.
9. **Zero-LLM embodied lexicon (`POST /language/teach`, `GET /language/lookup?token=<t>`):** Event-sourced PMI/co-occurrence grounding (`explicit` defaults to `false`; external claims stay strictly `Hypothesis` until corroborated by `ChannelHealth::Ok` Reality windows!), order-independent recomputation, synonym ambiguity gating, `TransducedText` tokenization, and canonical `feat:<key>=<val>` keys.

**Still intentionally external / optional future:**
1. **Native TLS:** Zero-dep HTTP runtime relies on a reverse proxy or Cloudflare Tunnel for HTTPS termination.
2. **No WebSocket/SSE push stream:** Uses `GET /intents/poll` (or `POST /step {"flush_inbox": true}`).
3. **Creator identity HTTP boundary:** Intentionally restricted to Bearer + RFC 2104 HMAC-SHA256 (`ULTRON_CREATOR_SECRET_HEX` at bootstrap only).
4. **Full conversational NLU/NLG:** `lexicon.rs` handles zero-LLM embodied symbol grounding; rich open-domain prose transduction stays an optional replaceable peripheral Language Codec (`docs/04 §5`).
