# ULTRON Pure Brain Core — 100,000-Device (1 Lakh) Scaling Architecture Blueprint

> **Current Reality:** Waves 1–4 hardened the single-locus `#![no_std]` Brain Core (`ultron-contracts` + `ultron-core`) for **correctness, security, replay parity, and mathematical rigor**. For **2–5 home/lab devices**, current CPU/RAM handles real-time ticks comfortably. For **100,000 concurrent devices**, the current single-map `BrainKernel` is **NOT ready** — this blueprint specifies the exact structural upgrades required *before* building the outer ring (`ultron-store` WAL, `ultron-runtime`, IPC, and Organs).

---

## 1. Current Hard Bottlenecks (Measured From Source)

| # | Bottleneck | Exact Source Location | Complexity Today | Impact at 100,000 Devices |
|---|---|---|---|---|
| 1 | `Arc<BTreeMap>` deep-clone on write while any `WorldSnapshot` is held | `world/mod.rs` (`Arc::make_mut`) | `O(N)` per write, `O(N^2)` per batch | Catastrophic memory copies & latency spike on burst updates |
| 2 | Full-world `apply_staleness_decay` scan on observations/silent ticks | `world/mod.rs`, `kernel.rs` | `O(E)` scan + up to `100k` events/tick | Saturates event log & CPU every tick even when `0` entities expire |
| 3 | Linear scans on hot paths | `ready_bodies()`, `causal_effects_of()`, `open_contradiction_count()`, `has_high_stakes_pause()`, `match_by_features()`, `active_summaries()`, `meaning.rs`, `self_evolve.rs`, `spatial.is_occluded_from()` | `O(N)` per call / candidate | Millions of map entries walked per `step()` |
| 4 | Small fixed caps inside a single kernel | `spatial=256`, `scm=64`, `analogy=16`, `topics=512`, `agents=32`, `beliefs/agent=64`, `tracked_sources=32` (+256-bit overflow bloom), `regression_features=12` | Hard cap | Drops devices #257+ in spatial, #65+ in SCM, #33+ in ToM |
| 5 | Unbounded collections & event growth | `entities` (hint-less obs minting), `relations`, `hypotheses`, `contradictions`, `dependents`, `principles`, `numeric_stats`, `pending_intents`, `source_episodes`/`counterexample_episodes` | Unbounded / `O(T^2)` log | Slow OOM and ballooning WAL replay |
| 6 | Full-log materialization on replay | `ports.rs` (`replay_from` returns `Vec`), un-throttled `poll_observations` | `O(L)` RAM | OOM on cold restart with multi-million-event WAL |

---

## 2. Target Architecture: Edge Aggregation + Sharded Cognitive Partitions

```mermaid
flowchart TD
    D1["100k Edge Devices / Sensors"] --> GW["Edge Ingestion & Backpressure Gateway (ultron-runtime)"]
    GW --> AGG["Anomaly & Change-Point Aggregator (Drops steady-state noise)"]
    AGG -->|"Partition by (tenant_id, zone_id, shard_id)"| S0["Brain Shard 0 (1k-2k entities, #![no_std])"]
    AGG -->|"Partition by (tenant_id, zone_id, shard_id)"| S1["Brain Shard 1 (1k-2k entities, #![no_std])"]
    AGG -->|"..."| SK["Brain Shard K (64-128 shards)"]
    S0 -->|"Compact summary events + cross-zone escalations"| SUP["Executive Meta-Coordinator (Global Self, Goals, Tier-1 Lock)"]
    S1 --> SUP
    SK --> SUP
    S0 --> WAL["Segmented WAL + Periodic Snapshots (ultron-store)"]
    S1 --> WAL
    SK --> WAL
    SUP --> WAL
```

### Core Principle
A real organism does **not** route 100,000 raw photoreceptor spikes into prefrontal deliberation individually — low-level ganglia aggregate steady-state signals, maintain local reflexes, and send **salient deltas, contradictions, and summaries** upward. Keeping `ultron-core` pure `#![no_std]` and running **64–128 deterministic sharded kernels** preserves every Law (`01..05`) while multiplying throughput linearly across CPU cores.

---

## 3. Concrete Data-Structure Upgrades (Exact Implementation Plan)

### A. Replace `Arc<BTreeMap>` CoW With Persistent Structural Maps or Delta Journal
- **Option 1 (zero extra crates, `#![no_std]`):** Persistent 32-way HAMT / B-tree with `Arc` internal nodes (`O(log32 N) <= 4` node copies per write even while snapshots are held), turning `100k` batch updates from `O(N^2)` into `O(N log N)`.
- **Option 2 (simpler for single-writer shard):** Double-buffered world state with explicit read epoch + write-side dirty delta list (zero full-map clone when snapshot lives <= 1 tick).
- **Target:** Write amplification `< 2 KB` per mutation at `N = 100,000`.

### B. Replace `O(E)` `apply_staleness_decay` With Hierarchical Timer Wheel
- Track each entity's next transition tick (`tick_to_stale`, `tick_to_decay_bucket`) in a **hashed timing wheel** (`BTreeMap<MonotonicTick, Vec<EntityId>>` or ring of 256/65536 tick slots).
- Only entities whose scheduled bucket fires on `now_tick` are evaluated and emitted (`O(expired)` instead of `O(E)`).
- Coalesce continuous confidence decay lazily on **read** (`confidence_at(now_tick)` computed analytically from `base_confidence`, `last_observed_tick`, `staleness_rate_per_tick`), emitting WAL events strictly on **state transitions** (`Observed -> Stale`)!

### C. Add O(1)/O(log N) Secondary Indexes
- `ready_body_index: BTreeSet<BodyId>` + `primitive_to_bodies: BTreeMap<String, BTreeSet<BodyId>>` (replaces scanning all bodies every candidate).
- `causal_out_index: BTreeMap<EntityId, BTreeSet<RelationId>>` and `causal_in_index: BTreeMap<EntityId, BTreeSet<RelationId>>` (replaces scanning all relations in `causal_effects_of`).
- Incremental counters: `open_contradictions: usize`, `high_stakes_pauses: usize` updated on commit/resolve/replay (replaces `O(C)` scans every `step()`).
- Action-indexed rule map: `principles_by_action: BTreeMap<String, BTreeSet<PrincipleId>>` (replaces full `principles` scan in `match_by_features`).
- Cached `active_goal_count` & priority-ordered `BTreeSet<(Reverse<u32>, GoalId)>` for O(1) top-goal selection.
- Replace `Vec::remove(0)` FIFO shifts with `VecDeque` (`O(1)` pop_front).

### D. Bound Every Unbounded Collection + LRU/Epistemic Eviction
| Collection | Policy at Shard Level | Global 100k Strategy |
|---|---|---|
| `entities` | Hard cap (e.g. `4,096` active/shard); reject hint-less minting storms; archive `Stale` low-salience entities to `ultron-store` cold tier | `64 shards * 4k = 256k` entities |
| `relations` | Cap per entity (`max_degree = 64`) + prune `Superseded` | Sharded + cold archive |
| `hypotheses` | LRU + expiry TTL for low-confidence untested `Hypothesis` | Never grows unbounded |
| `contradictions` | Archive `resolved == true` past retention window (`256`/shard) | Kept in WAL |
| `principles` | Cap per action + evict `Superseded` | Action-indexed |
| `source_episodes` / `counterexample_episodes` | Fixed ring buffer (e.g. last `16` IDs + `total_count: u64`) | Eliminates `O(T^2)` event log blowup |
| `numeric_stats` | Bound key count + decay unused keys | Shard-scoped |
| `pending_intents` | Strict max-in-flight cap + backpressure fault | Per-body quota |
| `spatial` | Partition by 3D region/zone (`256` dynamic entities/cell, unlimited zones via outer router) | `100k` across zones |
| `scm` | Local zone SCM (`<= 64` variables) + cross-zone summary variables | Hierarchical causal graph |

### E. Streaming WAL, Snapshots & Backpressure (`ultron-contracts/src/ports.rs` + Future `ultron-store`)
- Replace `replay_from(...) -> Result<Vec<StampedEvent>, PortError>` with a **pull/chunk cursor** (`replay_batch(from_seq, limit)`) so restart never allocates the full WAL in RAM.
- Enforce **periodic state snapshots** (every `N` events, verified by `state_digest_hex()` SHA-256) so cold restart replays only snapshot + tail delta.
- Add bounded `poll_observations(max_batch)` and explicit backpressure (`LoadShed` / `Degraded` health fault) on `BodyBoundaryPort`.
- Add sender authentication (per-body HMAC/Ed25519 at the `ultron-runtime` boundary before envelopes enter a shard), schema version, and monotonic sequence numbers per `(body_id, epoch)`.

---

## 4. Rough Resource Budget (Order-of-Magnitude Engineering Estimates)

| Deployment Profile | Active Shards | Entities (Active RAM) | Event Log Growth | Estimated Footprint (excl. ML Organs) |
|---|---|---|---|---|
| **Home / Lab (2–5 devices)** | `1` kernel | `< 500` | Tiny (KB–MB/day) | `< 10 MB` RAM, `< 1 ms/tick` |
| **Building / Fleet (~1k devices)** | `1–4` shards | `1k–4k` | Moderate | `~50–150 MB` RAM |
| **100,000 Devices (1 Lakh)** | `64–128` shards + edge aggregator | `~100k` active (steady state filtered at edge) | Requires lazy decay + WAL compaction + snapshots | `~2–6 GB` RAM cluster-wide across shards + NVMe WAL |

---

## 5. Safe Sequence Before Writing Outer Ring
1. Freeze pure `#![no_std]` single-shard `ultron-contracts` + `ultron-core` contracts (Waves 1–4 complete).
2. Add **streaming `replay_batch`**, **snapshot serde/restore**, **secondary indexes**, **lazy/timer-wheel staleness**, and **bounded `source_episodes` rings** inside `ultron-core` (only when scaling beyond home/lab).
3. Build **`ultron-store`** (CRC-checked segmented WAL + verified snapshots) as a separate crate depending on `ultron-contracts` + `ultron-core`.
4. Build **`ultron-runtime`** (scheduler, per-body auth, backpressure, shard router) and pluggable digital/physical **Organs** over typed IPC (`docs/05`).
