# Universe #1 — Screen Sensor Organ Architecture (Version 1.0)

**Status:** FROZEN
**Subsystem:** Screen Sensor Organ
**Boundary:** Sensory Organ Only
**Authority:** Universe #1 Architecture

---

# Executive Summary

The **Screen Sensor** is a specialized sensory organ responsible for observing digital displays in the same manner that the **Eye** observes the physical world.

Its responsibility is **not understanding**, **not reasoning**, and **not interpreting**.

The Screen Sensor continuously captures the current state of one or more displays and converts them into standardized sensory evidence for the Eye subsystem.

The Brain never communicates directly with hardware.

The Screen Sensor never communicates directly with the Brain.

It communicates only through immutable sensory payloads.

---

# Golden Rule

> **The Screen Sensor never understands the screen. It only measures what physically exists on the display.**

The Screen Sensor must never conclude:

* "Chrome"
* "VS Code"
* "Calculator"
* "Settings"
* "Google"
* "ChatGPT"
* "YouTube"
* "Login Page"
* "Email"

Those are Brain responsibilities.

The Screen Sensor only provides pixels.

---

# High-Level Architecture

```text
Windows Desktop
Linux Desktop
macOS Desktop
Android Display
Virtual Display
Remote Display

        │
        ▼

IScreenDriver

        │

        ▼

ScreenAdapter

        │

        ▼

RawScreenPayload

        │

        ▼

=====================================
            EYE ORGAN
=====================================

Retina

↓

Digital Retina

↓

Detection Adapter

↓

Tracking

↓

Physics

↓

Calibration

↓

ObservationPacket

        │

        ▼

Brain
```

---

# Layer Responsibilities

## Layer 0 — Display Hardware

Responsible for producing pixels.

Examples:

* Laptop Display
* External Monitor
* HDMI Capture
* Android Screen
* Virtual Desktop
* Remote Desktop

No Universe logic exists here.

---

## Layer 1 — Screen Driver

### Responsibility

Communicate with the operating system.

Examples:

Windows

* Windows Graphics Capture
* DXGI Desktop Duplication

Linux

* X11
* Wayland

macOS

* Quartz Display Services

Android

* MediaProjection

The driver only captures pixels.

---

## Layer 2 — Screen Adapter

### Responsibility

Convert driver output into Universe payloads.

The adapter performs:

* Timestamp generation
* Monitor metadata
* Resolution metadata
* DPI metadata
* Cursor location
* Raw pixel packaging

The adapter NEVER performs:

* OCR
* Object Detection
* Window Classification
* UI Understanding
* Semantic Labels

---

# RawScreenPayload

```python
@dataclass(frozen=True)
class RawScreenPayload:

    display_id: str

    monitor_index: int

    width: int

    height: int

    dpi: float

    scale_factor: float

    cursor_x: int

    cursor_y: int

    capture_timestamp: float

    raw_pixels: bytes
```

---

# IScreenDriver

```python
class IScreenDriver(ABC):

    @abstractmethod
    def initialize(self): ...

    @abstractmethod
    def capture(self) -> bytes: ...

    @abstractmethod
    def shutdown(self): ...
```

---

# ScreenAdapter

```python
class ScreenAdapter:

    def capture() -> RawScreenPayload:
        ...
```

The adapter only returns immutable payloads.

---

# Eye Integration

The Eye receives:

```text
RawScreenPayload
```

The Eye performs:

* Retina preprocessing
* Edge extraction
* Contrast maps
* Saliency maps
* Motion maps

Only after retinal preprocessing does the Eye invoke the detection abstraction.

---

# Detection Architecture

The Eye never knows which AI model is running.

```text
IDetectionAdapter

        │

        ├── YOLO Adapter

        ├── EasyOCR Adapter

        ├── MediaPipe Adapter

        ├── Florence Adapter

        ├── GroundingDINO Adapter

        ├── SAM Adapter

        └── Future Models
```

Every detector returns

```text
RawObservation
```

No detector writes directly into the Brain.

---

# RawObservation

```python
RawObservation

↓

Bounding Box

↓

Mask

↓

Keypoints

↓

Appearance Features

↓

Confidence

↓

Timestamp
```

These are still physical measurements.

No semantic reasoning occurs.

---

# Eye Processing

The Eye converts raw observations into

```text
VisualEntity

↓

Tracking

↓

Persistence

↓

Physics Validation

↓

ObservationPacket
```

---

# ObservationPacket

Contains only measurable reality.

Examples:

* Geometry
* Appearance
* Motion
* Confidence
* Depth
* Optical Health
* Screen Health

Never:

* Browser
* Button
* Website
* Email
* Login
* Person

---

# Dependency Architecture

```text
Screen Hardware

↓

Screen Driver

↓

Screen Adapter

↓

RawScreenPayload

↓

Eye

↓

Retina

↓

Detection Adapter

↓

ObservationPacket

↓

Brain
```

---

# Hardware Independence

The Screen Sensor supports any future display source.

Examples:

Windows Desktop

↓

DXGI Driver

Linux Desktop

↓

Wayland Driver

Android Phone

↓

MediaProjection Driver

Virtual Machine

↓

Virtual Display Driver

Remote Desktop

↓

Network Screen Driver

HDMI Capture Card

↓

Capture Driver

Cloud Desktop

↓

Cloud Screen Driver

The Eye remains unchanged.

---

# Driver Layer

Each platform implements only its own driver.

Examples

```text
DXGIScreenDriver

WindowsGraphicsCaptureDriver

MSSScreenDriver

WaylandScreenDriver

X11ScreenDriver

QuartzScreenDriver

MediaProjectionDriver

VirtualDisplayDriver

NetworkScreenDriver
```

---

# Adapter Layer

Each driver connects to a common adapter.

```text
DXGI

↓

ScreenAdapter

↓

RawScreenPayload

↓

Eye
```

The Eye never knows which driver produced the payload.

---

# Responsibilities

## Screen Driver

Responsible for:

* Pixel acquisition
* Refresh synchronization
* Multi-monitor capture
* Capture latency

Never:

* OCR
* Detection
* Understanding

---

## Screen Adapter

Responsible for:

* Payload creation
* Metadata normalization
* Timestamp normalization

Never:

* YOLO
* EasyOCR
* MediaPipe
* Florence
* SAM

---

## Eye

Responsible for:

* Retina preprocessing
* Detection orchestration
* Tracking
* Physics
* Calibration
* ObservationPacket generation

Never:

* Reasoning
* Memory
* Planning

---

## Brain

Responsible for:

* Semantic understanding
* UI interpretation
* Reading text meaning
* Website understanding
* Window understanding
* Decision making
* Planning
* Memory integration

---

# Future Expansion

The Screen Sensor architecture supports future hardware without modification.

Future devices include:

* Multi-monitor workstations
* Android devices
* Tablets
* Smart TVs
* AR Glasses
* VR Headsets
* Remote desktops
* Cloud virtual machines
* HDMI capture devices
* Robot displays

Only new drivers are required.

The Screen Sensor, Eye, and Brain architectures remain unchanged.

---

# Final Architecture Principle

> **The Screen Sensor captures reality. The Eye measures reality. The Brain understands reality.**

This boundary is immutable throughout Universe #1.
