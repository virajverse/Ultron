# ADR 0001 — Pure Zero-Dependency `#![no_std]` Rust Brain Core

- **Status:** Active (`v0.1.0` — Evolution & Testing Window; NOT frozen until verification gates pass)
- **Scope:** `crates/ultron-contracts` and `crates/ultron-core` ONLY

## Decision
1. Both `ultron-contracts` and `ultron-core` declare `#![no_std]`, `extern crate alloc`, and `#![forbid(unsafe_code)]`.
2. `ultron-contracts` has zero dependencies. `ultron-core` depends solely on `ultron-contracts`.
3. All external I/O (storage, monotonic clock, IPC, sensors, actuators, language codecs, OS drivers, and AI/ML models) stays strictly outside the Brain behind pure port traits defined in `ultron-contracts::ports`.
4. All collections requiring ordering inside core state use `alloc::collections::{BTreeMap, BTreeSet}` so replay from an event log is 100% deterministic across runs and platforms.
5. `EpistemicValue<T>` encodes `Unknown` as an explicit algebraic variant rather than sentinel numbers (`0.0`, `-1`), empty strings, or untyped nulls.

## Freeze Rule
The kernel remains open for fundamental law fixes during `v0.1 -> v0.9` testing. No task-specific, app-specific, OS-specific, or model-specific logic may ever enter `ultron-contracts` or `ultron-core`.
