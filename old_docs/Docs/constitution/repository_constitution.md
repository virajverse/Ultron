# Universe #1 Brain — Supreme Repository Constitution (v1.0 - Frozen)

> [!IMPORTANT]
> **Status:** PERMANENT ARCHITECTURAL LAW (FROZEN)
> **Authority:** Architecture Review Board (ARB) & Principal Software Architect
> **Scope:** All code, modules, interfaces, and pull requests in `Universe #1 Brain`.

---

## Section I: Fundamental Architectural Principles

### Article 1: Continuous Identity & Subsystem Roles
1. **The Brain** is the permanent home of the **Soul** (continuous entity identity).
2. **Runtime** is the body's nervous system (execution, capability registration, lifecycle management).
3. **Organs** are sensory and motor domain interfaces (Eye, Ear, Manipulator).
4. **Connector** bridges hardware capabilities with organ perceptions and actuator controls.
5. **Drivers** communicate directly with physical hardware devices.
6. **Bodies may change; the Brain and Soul remain continuous.**

---

## Section II: Non-Negotiable Architectural Laws

### Law 1: Responsibility Primary Criterion
- Architectural responsibility is the primary criterion for consolidation decisions. Code similarity alone is not sufficient evidence for merging modules.
- **AST-Level Similarity Rule:** AST code similarity does *not* equal architectural duplication. Two modules with identical code structure but distinct domain responsibilities (e.g., Cognitive Movement Primitive Planning vs. Actuator Hardware Interpolation) must remain separate.

### Law 2: Strict Layer Dependency Tree (Zero Reverse Dependencies)
- Dependencies MUST flow unidirectionally according to the layer tree:
  ```
  Brain
  ├── systems
  └── Runtime
        └── Connector
              └── Drivers
  ```
- **Prohibition:** Lower layers (`Runtime`, `Connector`, `Drivers`) must never import higher-layer implementations (`Brain`, `Soul`, `systems`).
- **Violation Protocol:** Any pull request introducing a reverse dependency is instantly rejected by CI/CD.

### Law 3: Cognition Ownership Protection
- `Connector` and `Drivers` are strictly physical abstraction layers and MUST NEVER execute cognitive decision-making, goal planning, or perceptual reasoning. Cognition belongs exclusively to `systems/`.

### Law 4: Manual Audit Requirement for Dynamic & Reflection Modules
- Static AST unimported module scans MUST NOT trigger automated file deletion.
- Modules utilizing dynamic imports (`importlib`), reflection, or event bus string registration (e.g., `subscriber.py`, `plugin_loader.py`, `adapter_manager.py`) require a mandatory manual audit before any structural action.

### Law 5: Explicit Subsystem Ownership & Public API Boundary
- Every module, class, and utility MUST have exactly one designated subsystem owner.
- Public APIs must be explicitly exposed in `__all__` or abstract base classes in `interfaces/`. Internal private helpers must remain encapsulated.

### Law 6: Common Utility Admission Criteria (Anti-God-Folder Law)
- A utility function, class, or estimator may move into `systems/common/` **ONLY IF**:
  1. It represents a stable domain concept.
  2. It has at least two independent consumers.
  3. Those consumers are expected to remain independent.
  4. Consolidation reduces architectural complexity rather than merely reducing duplicated lines of code.

---

## Section III: Subsystem Ownership & Layer Boundary Matrix

| Subsystem / Layer | Designated Owner | Allowed Dependencies | Forbidden Dependencies | Public Contract API |
| :--- | :--- | :--- | :--- | :--- |
| **`Soul`** | Entity Identity | `Brain`, `models` | `Runtime`, `Connector`, `Drivers` | Entity Continuity Interface |
| **`Brain`** | Cognitive Executive Authority | `systems`, `models`, `interfaces`, `Runtime Public APIs` | `Runtime internals`, `Connector`, `Drivers` | `brain.py` Public API |
| **`systems/`** | Cognitive Engines | `models`, `interfaces`, `systems/common` | `Runtime`, `Connector`, `Drivers` | Subsystem Core Engines |
| **`Runtime/`** | Body Nervous System | `Connector`, `models`, `interfaces` | `Brain`, `Soul`, `systems` | Organ Systems & Lifecycle |
| **`Connector/`** | Hardware Abstraction | `Drivers`, `models`, `interfaces` | `Brain`, `Soul`, `systems`, `Runtime implementations` | Actuators & Sensor Adapters |
| **`Drivers/`** | Physical Device Binds | Native Hardware OS SDK Binds | `Brain`, `Soul`, `systems`, `Runtime`, `Connector internals` | Hardware Driver Binds |

---

## Section IV: Governance & Amendment Protocol

Amendments to this Constitution require unanimous approval from the Architecture Review Board and must be documented in a top-level Architectural Decision Record (ADR).
