# Runtime API Contracts & Interfaces

## Version 1.0 | SSoT Interface Blueprint

---

# CHAPTER 1: Interface Boundaries

Communication between the Runtime, the Connector, and the Brain is governed by strict interface contracts. Senses are the universal currency.

```
 [Runtime Driver API] ────> [Connector Event Bus] ────> [Brain Gateway Ingress]
   (Raw PCM / NV12)           (Sensory Envelopes)          (IEyeQuery / Senses)
```

## 1.1 Brain ↔ Connector Interface Contract
* **Interface Schema**: `IBrainPublicInterface` (defined in `interfaces/brain_interfaces.py`).
* **API Version**: `1.0.0`
* **Exposed Methods**:
  * `receive_information(info: CognitiveInfo) -> bool`
  * `export_decision(decision: ApprovedDecision) -> ActionRequest`

## 1.2 Connector ↔ Runtime Event Bus Contract
* **Interface Schema**: WebSocket JSON payloads.
* **API Version**: `1.0.0`
* **Exposed Event Bus Topics**:
  * `senses/stream/visual` ➔ Publishes `VisualMeasurementStream` packages.
  * `senses/stream/auditory` ➔ Publishes raw microphone frequency arrays.
  * `commands/dispatch` ➔ Subscribes to incoming `ActionRequest` control payloads.

## 1.3 Runtime ↔ Drivers Interface Contract
* **Interface Schema**: Base driver wrapper (`Connector/drivers/base.py`).
* **API Version**: `1.0.0`
* **Exposed Methods**:
  * `open() -> void`
  * `read() -> bytes`
  * `close() -> void`

---

# CHAPTER 2: JSON Payload Schemas

Every telemetry message and handshake packet transmitted must adhere to these language-agnostic schemas.

### 2.1 Handshake Registration Schema (`runtime_registration.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "RuntimeRegistration",
  "type": "OBJECT",
  "properties": {
    "deviceId": { "type": "STRING", "format": "uuid" },
    "installationId": { "type": "STRING", "format": "uuid" },
    "runtimeId": { "type": "STRING", "format": "uuid" },
    "timestamp": { "type": "NUMBER" },
    "clientVersion": { "type": "STRING" },
    "capabilities": {
      "type": "OBJECT",
      "properties": {
        "rgbSupport": { "type": "BOOLEAN" },
        "depthSupport": { "type": "BOOLEAN" },
        "thermalSupport": { "type": "BOOLEAN" },
        "maxFps": { "type": "NUMBER" }
      },
      "required": ["rgbSupport", "maxFps"]
    }
  },
  "required": ["deviceId", "installationId", "runtimeId", "timestamp", "capabilities"]
}
```

### 2.2 Heartbeat Schema (`heartbeat.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "RuntimeHeartbeat",
  "type": "OBJECT",
  "properties": {
    "runtimeId": { "type": "STRING", "format": "uuid" },
    "timestamp": { "type": "NUMBER" },
    "sequenceNumber": { "type": "INTEGER" },
    "cpuUsagePct": { "type": "NUMBER" },
    "ramUsageMb": { "type": "NUMBER" }
  },
  "required": ["runtimeId", "timestamp", "sequenceNumber"]
}
```

### 2.3 Telemetry Payload Envelope (`telemetry.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "TelemetryEnvelope",
  "type": "OBJECT",
  "properties": {
    "messageId": { "type": "STRING", "format": "uuid" },
    "timestamp": { "type": "NUMBER" },
    "topic": { "type": "STRING" },
    "confidence": { "type": "NUMBER", "minimum": 0.0, "maximum": 1.0 },
    "quality": { "type": "NUMBER", "minimum": 0.0, "maximum": 1.0 },
    "reliability": { "type": "NUMBER", "minimum": 0.0, "maximum": 1.0 },
    "payload": { "type": "OBJECT" }
  },
  "required": ["messageId", "timestamp", "topic", "confidence", "quality", "payload"]
}
```

### 2.4 Command Dispatch Schema (`command.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "CommandDispatch",
  "type": "OBJECT",
  "properties": {
    "commandId": { "type": "STRING", "format": "uuid" },
    "actionType": { "type": "STRING" },
    "parameters": { "type": "OBJECT" },
    "timestamp": { "type": "NUMBER" },
    "initiator": { "type": "STRING" }
  },
  "required": ["commandId", "actionType", "parameters", "timestamp"]
}
```

### 2.5 Acknowledgment Schema (`ack.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "CommandAcknowledgment",
  "type": "OBJECT",
  "properties": {
    "commandId": { "type": "STRING", "format": "uuid" },
    "status": { "type": "STRING", "enum": ["SUCCESS", "FAILED", "PENDING"] },
    "errorMsg": { "type": "STRING" },
    "durationMs": { "type": "NUMBER" },
    "timestamp": { "type": "NUMBER" }
  },
  "required": ["commandId", "status", "timestamp"]
}
```

---

# CHAPTER 3: Transport Security & Encryption

To ensure zero-trust security between devices and cloud nodes:

## 3.1 Encryption Envelope
* **Symmetric Encryption**: AES-256-GCM.
* **Payload Structure**:
  ```
  EncryptedPayload := {
    iv           : Base64String (Initialization Vector, 12-bytes)
    tag          : Base64String (Authentication Tag, 16-bytes)
    ciphertext   : Base64String (AES encrypted payload)
    keyVersion   : uint32 (Active session key sequence ID)
  }
  ```

## 3.2 Key Rotation Policy
* **Standard Rotation Interval**: Symmetric AES session keys must rotate every **3,600 seconds (1 hour)** of active connection.
* **Emergency Rotation**: Keys must rotate immediately upon any network socket disconnect/reconnect event.
* **Key Renewal Handshake**: Uses Diffie-Hellman (ECDH) key exchanges on the secure control channel.
