# Universe #1 Runtime Contracts (v1.0)

## Status
* **Version:** 1.0.0
* **Status:** APPROVED / ACTIVE GOVERNANCE
* **Scope:** Defines strict execution boundaries and communication rules between the cognitive layers.

---

## 1. Executive Contract
The Executive acts as the single central hub of cognition.
- **Single Active Cycle:** The Executive must execute exactly one logical cognitive cycle at any given time. Concurrent execution of multiple cycles is strictly prohibited to prevent race conditions.
- **No Concurrent Mutation:** Shared context blocks passed to subsystems during the cycle execution must be treated as read-only.
- **Deterministic Stage Order:** The Executive must execute cycle stages in the strict canonical order (1 to 16) defined in the integration specifications. Skipping stages is only permitted in degraded modes, during which placeholder stubs must be supplied.

---

## 2. Language Contract
The Language system generates natural communication outputs.
- **Read-Only Memory:** The Language system must never directly query or write to databases or memory pools. It reads only the context passed by the Executive.
- **No Reasoning Execution:** The Language system is restricted to formatting, translation, and validation of communication packets. It must never make cognitive choices or select action directions.
- **No State Ownership:** The Language system must not hold conversation state persistencies directly; dialogue state updates are managed via dialogue context tokens returned to the Executive.

---

## 3. Memory Contract
The Memory system manages knowledge and persistence.
- **Interface Bounds:** Subsystems must never read or write directly to the database file systems or SQLite caches. Memory interactions must go through the declared Long-Term Memory interfaces.
- **Writes Through Learning only:** New knowledge nodes and association updates must only be written during the post-action stages (14-16) managed by the Learning pipeline.

---

## 4. Perception Contract
The Perception system ingests and processes environmental changes.
- **No State Mutation:** Perception must never directly mutate the Executive state, Working Memory buffers, or internal belief structures.
- **Representation Outputs:** Perception must limit its responsibility to producing structured `PerceivedReality` and `UnderstandingResult` models.

---

## 5. Body Contract
The Body represents the actuator interfaces.
- **Action Execution:** The Body must execute only approved `ActionRequest` packets passed to it by the active Device Adapter.
- **Telemetry Feedback:** The Body must return the execution result strictly as an `ObservedOutcome` to close the sensor feedback loop.

---

## 6. Orchestrator Contract
The Orchestrator governs lifecycle and continuous ticks.
- **Never Bypass Executive:** The Orchestrator must always delegate cognitive loop steps (stages 1-16) to the Executive. It must not execute steps on subsystems directly.
- **No Direct Subsystem Mutation:** The Orchestrator must not alter parameters, weight matrices, or goal registers inside frozen subsystems.
- **Lifecycle Only:** The Orchestrator's scope is strictly limited to starting, stopping, capturing profiler metrics, coordinating the simulator, and feeding interrupts to the Executive queue.
