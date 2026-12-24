# 📱 Native Android Companion Architecture Specification (`BrainCompanion`)

> **Workspace Target:** Universe #1 (`Brain_Mind`)  
> **Target Path:** `Docs/05_Subsystems_And_Engineering/android_companion_architecture.md`  
> **Target Subsystem:** Android Body Companion Subsystem (`BrainCompanion.apk`)  
> **Compliance Laws:** Reality Preservation Principle, Article IX (Emergency Stop), Article XXI (Idempotency), Multi-Body Architecture Spec

---

## 1. Architecture Overview & Core Objectives

The **Native Android Companion Subsystem (`BrainCompanion`)** bridges Android mobile devices (smartphones, tablets, Android TV, embedded Android) to Universe #1 (`Brain_Mind`) via a high-performance native Kotlin/Java background service.

### Core Architecture Principles:
1. **Body-Centric Naming:** Registers dynamically as `Android Body #<Index> (<DeviceName>)` (e.g. `Android Body #1 (Viraj's Phone)`).
2. **Zero Hardware Leakage:** Brain Core remains 100% OS-agnostic; all Android SDK calls are encapsulated inside `BrainCompanion.apk` and server-side `android_connector_adapter.py`.
3. **Adaptive Performance:** Dynamically adjusts stream frame rates and resolution based on a holistic **Capability Score Matrix** (`LOW`, `BALANCED`, `HIGH`, `ULTRA`).

---

## 2. Deployment Modes

To accommodate both personal consumer devices and managed enterprise deployments, `BrainCompanion` supports two deployment tiers:

### Tier A: Standard Personal Deployment (No Device Wiping Required)
* **Target Audience:** Personal smartphones, family member devices (Parents/Grandparents).
* **Prerequisites:** Installing `BrainCompanion.apk` and granting Accessibility + Screen Capture permissions via standard Android Settings.
* **Capabilities:** Full UI DOM inspection, text typing, tap/scroll gestures, 60 FPS MediaProjection screen capture, camera/microphone streams, and anti-scam shield.

### Tier B: Enterprise Device Owner Mode (Optional High-Security Deployment)
* **Target Audience:** Corporate devices, dedicated automation phones, fresh out-of-the-box provisions.
* **Prerequisites:** Scanning 1-Touch Provisioning QR Code on initial Android "Welcome" setup screen.
* **Capabilities:** All Tier A features + Unrestricted silent permission grants (zero popups), uninstallation protection, and Enterprise MDM policy enforcement.

---

## 3. Native Component Breakdown (`BrainCompanion.apk`)

```
BrainCompanion.apk
├── BrainDeviceAdminReceiver.kt     <-- Device Owner / Enterprise MDM Policy Handler
├── BrainAccessibilityService.kt   <-- UI Tree DOM Inspector & Kinematic Touch Injector
├── ScreenCaptureService.kt        <-- MediaProjection Hardware H.264 Encoder (Adaptive FPS)
├── BrainWebSocketClient.kt        <-- Asynchronous Bidirectional JSON-RPC Socket Engine
└── FamilySetupWelcomeUI.kt        <-- Warm Setup Card UI with Custom Photo/Branding
```

### Component Roles:

1. **`BrainDeviceAdminReceiver.kt`:** Receives system boot broadcasts (`ACTION_BOOT_COMPLETED`), prevents uninstallation in Enterprise Mode, and ensures unkillable service persistence.
2. **`BrainAccessibilityService.kt`:** 
   * Parses the active Android screen into a structured JSON UI DOM tree (`AccessibilityNodeInfo`).
   * Executes UI gestures (`performAction(ACTION_CLICK)`, `ACTION_SCROLL_FORWARD`, `GLOBAL_ACTION_BACK`, `GLOBAL_ACTION_HOME`).
3. **`ScreenCaptureService.kt`:** Uses Android `MediaProjection` & `VirtualDisplay` to stream hardware-encoded H.264 / JPEG frames over WebSocket with zero CPU lag.
4. **`BrainWebSocketClient.kt`:** Manages secure failover WebSocket connection (`wss://...` -> `ws://192.168.x.x:8765`), heartbeats, and packet routing.
5. **`FamilySetupWelcomeUI.kt`:** Displays a warm, trustworthy setup screen featuring your custom photo and family protection branding (*"VirajVerse Family Shield is Active"*).

---

## 4. Capability Score Calculation Matrix (`LOW` to `ULTRA`)

Rather than relying solely on RAM, `BrainCompanion` computes a **Holistic Capability Score** based on hardware telemetry:

$$\text{Score} = w_1 \cdot \text{CPU\_Cores} + w_2 \cdot \text{RAM\_GB} + w_3 \cdot \text{Encoder\_H264} + w_4 \cdot \text{Thermal\_State} + w_5 \cdot \text{Battery\_State}$$

| Capability Mode | Hardware Profile Target | Screen Capture FPS | Target Resolution | Audio Sample Rate |
| :--- | :--- | :--- | :--- | :--- |
| **`LOW`** | 2GB RAM / Budget Phone / Thermal High | 15 FPS | 480p Downscaled | 8,000 Hz |
| **`BALANCED`** | 3-4GB RAM / Mid-Range Phone | 30 FPS | 720p HD | 16,000 Hz |
| **`HIGH`** | 6-8GB RAM / Upper Mid-Range | 45 FPS | 1080p Full HD | 44,100 Hz |
| **`ULTRA`** | 12GB+ RAM / Flagship Device | 60 FPS | 1080p/1440p Native | 48,000 Hz |

---

## 5. WebSocket Packet Protocol (JSON-RPC)

### Device Handshake (`DEVICE_HELLO`)
```json
{
  "type": "DEVICE_HELLO",
  "device_id": "c1f2a3b4-5678-90ab-cdef-1234567890ab",
  "payload": {
    "body_name": "Android Body #1 (Viraj's Phone)",
    "capability_mode": "BALANCED",
    "capability_score": 72.5,
    "sdk_version": 34
  }
}
```

### Action Execution Request (`ACTION_EXECUTE`)
```json
{
  "type": "ACTION_EXECUTE",
  "token_id": "token_987654321",
  "command": "CLICK_ELEMENT",
  "parameters": {
    "element_id": "com.whatsapp:id/send_button",
    "target_coordinates": {"x": 540, "y": 1850}
  }
}
```

### Action Acknowledgement (`ACTION_ACKNOWLEDGEMENT`)
```json
{
  "type": "ACTION_ACKNOWLEDGEMENT",
  "token_id": "token_987654321",
  "status": "SUCCESS",
  "delta_error": 0.0,
  "timestamp": 1784567890.123
}
```

---

## 6. Codebase File Index

* **Multi-Body Architecture:** [multi_body_runtime_architecture.md](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Docs/05_Subsystems_And_Engineering/multi_body_runtime_architecture.md)
* **Body Manager:** [Connector/body_manager.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/body_manager.py)
* **Compatibility Scanner:** [Connector/compatibility.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/compatibility.py)
* **Capability Negotiator:** [Connector/capability_negotiation.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/capability_negotiation.py)
* **Android Driver:** [Connector/drivers/android_driver.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/drivers/android_driver.py)
* **Android API Bridge:** [Runtime/platform/android_api.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime/platform/android_api.py)

---

## 7. Universe #1 Customized API Signatures & Alias Contracts (AI/Developer Reference)

To prevent any confusion for future AI code editors or developers, all Android Platform APIs feature high-level customized Universe signatures mapped directly to standard backward-compatible aliases. Both method names execute the exact same underlying logic:

### A. `AndroidAPI` (`Runtime/platform/android_api.py`)

| Customized Universe API Signature | Backward-Compatible Alias | Purpose |
| :--- | :--- | :--- |
| `evaluate_financial_shield_protocol(package_name)` | `is_payment_package` | Checks if app is GPay, PhonePe, Paytm, YONO, HDFC, etc. |
| `query_motherboard_hardware_signature(serial)` | `get_motherboard_uuid` | Real hardware serial/UUID query via ADB |
| `inspect_sandbox_stealth_state(serial)` | `is_developer_mode_active` | Developer Options / ADB active state check |
| `audit_sensory_optics_auth(telemetry)` | `check_camera_permission` | Camera permission audit |
| `audit_sensory_acoustics_auth(telemetry)` | `check_mic_permission` | Microphone permission audit |
| `audit_sensory_navigation_auth(telemetry)` | `check_accessibility_permission` | AccessibilityService permission audit |
| `resolve_active_network_transport(telemetry)` | `get_active_network_transport` | Returns `LOCAL_WIFI`, `CELLULAR_4G_5G`, `TAILSCALE_P2P` |

### B. `AndroidDriver` (`Connector/drivers/android_driver.py`)

| Customized Universe API Signature | Backward-Compatible Alias | Purpose |
| :--- | :--- | :--- |
| `execute_financial_stealth_preflight(pkg)` | `inspect_payment_preflight` | Disengages ADB and switches to Pure Accessibility Mode |
| `execute_kinetic_vector_swipe(start, end)` | `dispatch_natural_swipe` | Generates smooth human-like Bezier curves |
| `pull_sensory_telemetry()` | `read` | Fetches telemetry block from Android body |
| `dispatch_motor_command(command)` | `write` | Writes motor action commands downstream |
| `synchronize_telemetry_cache(telemetry)` | `update_telemetry_cache` | Updates state cache |

