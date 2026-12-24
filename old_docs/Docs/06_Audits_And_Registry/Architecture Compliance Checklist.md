# Architecture Compliance Checklist

This checklist defines the architectural constraints and compliance standards for the Universe #1 Cognitive Architecture. Every subsystem module must undergo auditing against these criteria before being frozen or promoted to production-ready status.

## Compliance Metrics

### 1. Responsibility Isolation
* [ ] The subsystem's role is strictly limited to its defined domain (e.g., Language only translates and formats, it never decides or runs tools).
* [ ] No logical inferences, beliefs updates, or action planning are performed inside presentation or translation boundaries.

### 2. No Duplicate Responsibility
* [ ] The subsystem contains no redundant classes or modules performing overlapping work.
* [ ] Evolution rules are followed to deprecate, migrate, and clean up older implementations.

### 3. Zero Trust & Boundaries
* [ ] Acyclic dependencies are strictly preserved (dependencies point downwards to foundation, never sideways or upwards).
* [ ] Input and output structures are validated against strict security schemas.

### 4. Interface Stability
* [ ] Component interfaces inherit from frozen abstract classes.
* [ ] Minor changes do not break downstream execution paths.

### 5. Thread Safety
* [ ] All state data structures are immutable (`frozen=True` dataclasses) where possible.
* [ ] Shared caches, data stores, and state managers use reentrant locks (`threading.RLock`) to handle concurrent runtime executions.

### 6. Budget Compliance
* [ ] Stage-by-stage latencies are measured and within limits.
* [ ] Memory consumption and heap allocation are capped and monitored under budget rules.

### 7. Comprehensive Testing
* [ ] Core components pass hermetic unit tests.
* [ ] Replays and sandboxed sandboxes pass offline verification without external network lookups.
* [ ] Integration tests cover complete multi-turn conversation cycles and stress limits.

### 8. Migration & Dead Code Elimination
* [ ] Obsolete references and dependencies have been redirected.
* [ ] Unreferenced variables and modules are completely deleted from the workspace.

### 9. Documentation Sync
* [ ] Technical specification documents and implementation plans are updated and aligned with code implementation facts.

### 10. State Invariants Verification
* [ ] State variables are verified at the end of each stage boundary.
* [ ] Key invariant conditions are met:
  - `DialogueState` is not `None`.
  - `current_topic` contains valid string tokens.
  - `current_goal` maps to active strategy definitions.
  - `expected_reply` maps to supported response syntaxes.
  - `turn_index` is strictly monotonic (increasing).
* [ ] Violation of any state invariant automatically triggers recovery mode transitions.

### 11. Architecture Drift Detection
* [ ] Subsystem imports are audited programmatically via imports checks or architecture drift tests to prevent:
  - Planner importing external inference providers.
  - Grounding importing long-term memory.
  - Language importing Executive internal orchestrators.
  - Parser importing active tool execution libraries.

### 12. Complexity Budget Limits
* [ ] Code complexity constraints are mapped out and monitored:
  - Max classes per module: $\le 5$
  - Max methods per class: $\le 10$
  - Max Lines of Code (LOC) per file: $\le 200$
  - Max dependencies per module: $\le 3$
* [ ] Exceeding any of these limits automatically triggers a mandatory refactoring review phase.

---

## Subsystem Freeze Standard (The 4 Pillars)
A cognitive subsystem is officially considered "Frozen" and production-ready only when it satisfies all of the following four conditions:
1. **Architecture Specification:** A frozen, approved specification document outlining boundaries, philosophies, and interfaces (e.g. Document 16).
2. **Implementation:** Fully structured, acyclic codebase execution matching the spec design.
3. **Test Suite:** Comprehensive unit, replay, and integration tests confirming code safety, latency, and correctness.
4. **Audit Report:** Documented compliance reviews outlining thread safety, exception fallbacks, complexity and budgets compliance (e.g. deep_code_audit).

---

## Subsystem Version Freeze Rule
Once a cognitive subsystem reaches version **1.0** and is marked as **FROZEN**, it is subject to strict change control:
* **Allowed Changes:**
  - ✓ Critical bug fixes
  - ✓ Performance and latency improvements
  - ✓ Security and zero-trust verification fixes
  - ✓ Non-breaking, backward-compatible interface extensions
* **Not Allowed (Unauthorized):**
  - ✗ Modifications to subsystem core responsibilities
  - ✗ Alteration of subsystem security/architectural boundaries
  - ✗ Introduction of new cognitive concepts or entities outside the spec
  - ✗ Bypassing loops via cross-subsystem shortcuts
* **Breaking Changes Requirement:**
  - Any breaking change requires drafting a formal **v2.0 Subsystem Architecture Proposal** and obtaining explicit user signoff before any code modification is attempted.


