# Migration Matrix: Adapting Existing Files to the Connector Constitution
*Version 1.0 — July 2026*

This matrix outlines how the existing adapters and device files in the Universe #1 Brain workspace will be migrated to conform with the Connector Constitution.

| Target Component / File | Current Status | Action | Migration Reason | Expected Result |
| :--- | :--- | :--- | :--- | :--- |
| **[base.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/perception/adapters/base.py)** | Existing Base Class | **Extend & Align** | Update `BaseSensorAdapter` to support dynamic Digital Organ Memory lookups, trust matrix scoring, local attention filters, and energy-aware frame-rate throttling. | Thread-safe, dynamic calibration loading and adaptive power-saving behavior. |
| **[camera.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/perception/adapters/camera.py)** | OpenCV camera driver wrapper | **Modify** | Align the capture loop with Organ Intelligence rules (low-light, frame validation, exposure, and focus tracking). | Autonomous adjustment of focal and exposure parameters on the edge. |
| **[audio.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/perception/adapters/audio.py)** | PyAudio microphone driver wrapper | **Modify** | Integrate localized noise gates, acoustic echo cancelers, and spatial direction/distance estimation. | Spatially localized auditory events. |
| **[device_adapters.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/executive/device_adapters.py)** | Base holistic devices wrapper | **Extend** | Update `BaseDeviceAdapter` to support the Organ Independence Law and dynamic hot-swapping. | Uninterrupted Brain execution during device handoffs. |
| **[system.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/perception/system.py)** | Main perception coordinator | **Modify** | Implement the Brain Trust Model and update the sliding synchronization window logic to allow retrospective merging. | Trust-weighted sensor fusion and asynchronous data merging. |
