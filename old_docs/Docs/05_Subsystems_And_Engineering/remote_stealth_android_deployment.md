# 🕵️‍♂️ Remote Stealth Android Companion Deployment Guide (`BrainCompanion`)

This specification details the remote stealth setup for the **Android Companion Subsystem (`BrainCompanion`)** on personal/family devices when physical access is unavailable, factory resets are prohibited, and Developer Options must remain **OFF** to ensure payment/UPI apps (GPay, PhonePe, Paytm, BHIM) function correctly.

---

## 1. Core Objectives & Constraints

* **Remote Location Deployment:** Target device is located remotely (e.g., Patna, Bihar hostel) while the supervisor is located elsewhere (e.g., Delhi). No USB/ADB debugging can be active post-setup.
* **UPI & Payment Apps Compatibility:** Developer Options must be disabled immediately after installation so that banking/UPI security checkers do not block payment apps.
* **Anti-Uninstall & Stealth Mode:** The app icon must be completely hidden from the launcher/app drawer, and settings must look like critical Google/Android system binaries so that they are not deleted.

---

## 2. Stealth Architecture Specification

Since Enterprise Device Owner mode (Tier B) cannot be configured remotely without a factory reset, we utilize a **Tier A Hybrid Stealth Model** with three layers:

```
+-----------------------------------------------------------------------+
|                       BrainCompanion App                              |
|                                                                       |
|   1. System package name mask (com.google.android.sync.service)      |
|   2. System App label ("System WebView Core")                         |
|   3. System Cog Icon                                                  |
|                                                                       |
|   [Initial Setup Activity]                                            |
|              |                                                        |
|      Grant Accessibility & Screen Capture                             |
|              |                                                        |
|              v                                                        |
|   [PackageManager component disabling runs]                           |
|              |                                                        |
|              v                                                        |
|   App Launcher Icon is Deleted Programmatically                      |
+-----------------------------------------------------------------------+
```

### A. Programmatic Launcher Icon Disabling
Once the setup is completed and permissions are granted, the app disables its own launcher component. This removes the icon from the app drawer entirely.

Implemented inside [MainActivity.java](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/android_companion_project/src/com/virajverse/brain/MainActivity.java):
```java
// Disables the launcher entry points to hide the app from the drawer
PackageManager p = getPackageManager();
ComponentName componentName = new ComponentName(this, MainActivity.class);
p.setComponentEnabledSetting(
    componentName, 
    PackageManager.COMPONENT_ENABLED_STATE_DISABLED, 
    PackageManager.DONT_KILL_APP
);
```

### B. Ultron Remote Gesture & Control Command Matrix
To achieve **Full Control**, the companion service handles four classes of kinetic executions dispatched via WebSocket `ACTION_EXECUTE` packets from Ultron:

1. **`TAP(x, y)`:**
   Simulates a precise finger press on screen coordinates. Used to click buttons or elements.
   ```java
   public boolean executeTap(float x, float y) {
       Path path = new Path();
       path.moveTo(x, y);
       GestureDescription.StrokeDescription stroke = new GestureDescription.StrokeDescription(path, 0, 50);
       return dispatchGesture(new GestureDescription.Builder().addStroke(stroke).build(), null, null);
   }
   ```
2. **`SWIPE(x1, y1, x2, y2, duration_ms)`:**
   Used for scrolling feeds, dismissing dialog alerts, or unlocking pages.
   ```java
   public boolean executeSwipe(float x1, float y1, float x2, float y2, int duration) {
       Path path = new Path();
       path.moveTo(x1, y1);
       path.lineTo(x2, y2);
       GestureDescription.StrokeDescription stroke = new GestureDescription.StrokeDescription(path, 0, duration);
       return dispatchGesture(new GestureDescription.Builder().addStroke(stroke).build(), null, null);
   }
   ```
3. **`TYPE_TEXT(text)`:**
   Finds the active focused node via `AccessibilityNodeInfo.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)` and inputs text strings (e.g. logging into systems or typing remote messages).
4. **`GLOBAL_ACTION(action)`:**
   Executes native system controls without tapping the screen.
   * `BACK` -> `performGlobalAction(GLOBAL_ACTION_BACK)`
   * `HOME` -> `performGlobalAction(GLOBAL_ACTION_HOME)`
   * `RECENTS` -> `performGlobalAction(GLOBAL_ACTION_RECENTS)`
   * `NOTIFICATIONS` -> `performGlobalAction(GLOBAL_ACTION_NOTIFICATIONS)`

### C. Boot Persistence
The app stays alive and registers background sockets automatically after phone restarts using standard Broadcast Receivers.
In [AndroidManifest.xml](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/android_companion_project/AndroidManifest.xml):
* Registers `android.intent.action.BOOT_COMPLETED`.
* Starts the WebSocket connection handler as a background service without bringing up any UI.

### D. System Utility disguise
To hide the app in the app list (Settings -> Apps -> Manage Apps):
* **Launcher Label:** `Google WebView Core`
* **Package Name:** `com.google.android.sync.services`
* **App Icon:** Standard Google Sync Cog Wheel.

---

## 3. Remote Setup & Provisioning Workflow

```mermaid
sequenceDiagram
    participant User as Supervisor (Delhi)
    participant Sibling as Target Sibling (Patna)
    participant Phone as Target Android Phone
    participant Server as Brain Server

    User->>Server: Start Server (python brain_ws_server.py)
    User->>Sibling: Send APK link disguised as utility/sync service
    Sibling->>Phone: Install APK & Open
    Sibling->>Phone: Grant Accessibility Service & Screen Capture
    Note over Phone: App run self-hiding code
    Phone--xPhone: Icon is disabled from App Drawer
    Sibling->>Phone: Turn OFF Developer Options (if active)
    Phone->>Server: Connect & Handshake (DEVICE_HELLO) via wss://
    Note over Server: Registered as Android Body #X
```

### Phase 1: Preparation (Supervisor Side)
1. Configure connection endpoints in [MainActivity.java](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/android_companion_project/src/com/virajverse/brain/MainActivity.java) (pointing to your public server/DNS URL e.g., `wss://brain-stream.taliyotechnologies.com` or fallback reverse proxy).
2. Compile and sign the APK.
3. Host the signed APK on a clean utility download page.

### Phase 2: Remote Installation (Target Side)
1. Send the download link to the sibling.
2. Sibling installs the APK and opens it.
3. Sibling taps the **"Grant Accessibility Service"** button, finds the disguised name (e.g., `Google WebView Core`), and toggles it **ON**.
4. Once the permissions are granted, the app automatically executes the programmatic hiding sequence and disappears.
5. If Developer Options were turned on for any reason, they can be immediately toggled **OFF** in Settings.

---

## 4. Connection Verification & Control

Once the setup completes, the device will connect to [brain_ws_server.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/brain_ws_server.py) listening on port `8080`.
Verify the registration status using the following logs on the server:
```
[Gateway] New connection from 223.187.x.x
[Gateway] Outbound DEVICE_HELLO verified
[Gateway] Client registered as: Android Body #1 (Device Model) [Stealth Mode]
```

To refer to the base architecture details, see:
* [android_companion_architecture.md](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Docs/05_Subsystems_And_Engineering/android_companion_architecture.md)
* [brain_ws_server.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/brain_ws_server.py)

---

## 5. Security, Play Protect Compliance & Visual Protection Strategy

To ensure the companion app is completely safe, does not slow down the target phone, and bypasses Google Play Protect flags, the system adheres to the following engineering directives:

### A. Visual & DOM-Based Detection (No High-Risk APIs)
* **Rule:** The Android app package **MUST NOT** request high-risk Android permissions such as `RECEIVE_SMS`, `READ_SMS`, or `READ_CALL_LOG` which are typical of banking Trojans and instantly flagged by Google Play Protect as malware/adware.
* **Brain-Side Visual Inspection:** Instead of querying Android telephony APIs, all scanning for OTPs, notification alerts, incoming SMS, and phishing overlay detection is handled **manually on the Brain Server** by analyzing the incoming screen frames (using OCR and Computer Vision models) and parsing the Accessibility DOM trees.
* **Benefit:** The client remains 100% clean and lightweight, acting merely as a transmission terminal, while the Brain retains unlimited intelligence to protect the device.

### B. Secure Transport Encryption
* Enforce `wss://` (WebSocket Secure) connections only. 
* All screenshots, screen coordinates, and touch commands are encrypted in transit using standard TLS protocols to prevent Man-in-the-Middle (MITM) snooping.

### C. Clean Compile (No Adware/Trackers)
* The APK uses standard Android SDK components and zero advertising or analytic SDK dependencies (such as Firebase Analytics, AdMob, or adjust tracker).
* Prevents background telemetry leaks and battery-draining ads.

### D. Battery & Thermal Safety Safeguards
* **FPS Throttling:** The app monitors native CPU thermal state and battery levels.
* If the battery falls below 20% or the device temperature spikes, screen streaming automatically scales down (e.g. from 60 FPS HD to 15 FPS 480p) to prevent overheating.

