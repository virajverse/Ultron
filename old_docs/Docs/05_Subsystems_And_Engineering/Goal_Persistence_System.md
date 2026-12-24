# Goal Persistence System — SQLite-Backed Durable Goals

**Subsystem:** Goal System (Phase 8) — Persistence Layer
**Files:** `systems/goal/persistence/`

---

## WHY SQLite (Pehle JSON Sochne Ki Galti)

Pehle JSON sochne ki galti thi. SQLite hi sahi hai:

| Property | SQLite | JSON File |
|----------|--------|-----------|
| **Crash safety** | ACID — auto rollback | Mid-write crash = corrupt |
| **Partial update** | `UPDATE SET status=?` | Entire file rewrite |
| **Query** | `WHERE status='ACTIVE'` | Full file scan |
| **Concurrency** | WAL mode — readers don't block writers | File lock issues |
| **Parent-child** | Foreign keys + JOIN | Manual traversal |
| **Dependency** | `import sqlite3` — stdlib | Same |
| **Memory** | On-disk, O(1) lookup | Full file in RAM |

---

## Human Analogy

> Pehle Brain ka system: Goals sirf RAM mein. Restart hone pe — **sab bhool gaya**.
> Doctor ka example: Agar doctor har subah apne patients ke notes bhool jaaye — catastrophic.

Ab:
```
Brain start hota hai
    ↓
GoalPersistenceStore.initialize()  → SQLite open
load_active_goals()                → "kal ke incomplete goals kya hain?"
    ↓
Registry mein restore               → Kaam wahan se shuru jahan chode tha
```

**Jaise ek experienced employee subah office aata hai aur pehle apna pending kaam
dekhta hai — automatically, bina kisi ne bataye.**

---

## Database Schema

```sql
CREATE TABLE goals (
    goal_id         TEXT PRIMARY KEY,       -- UUID
    name            TEXT NOT NULL,
    description     TEXT NOT NULL,
    status          TEXT NOT NULL,          -- GoalStatus enum name
    priority_score  REAL NOT NULL,          -- fused_score [0.0, 1.0]
    parent_id       TEXT,                   -- FK -> goals.goal_id (nullable)
    progress        REAL NOT NULL DEFAULT 0.0,  -- [0.0, 100.0]
    created_at      REAL NOT NULL,
    updated_at      REAL NOT NULL,
    deadline        REAL,                   -- nullable UNIX timestamp
    metadata        TEXT NOT NULL DEFAULT '{}'  -- JSON blob for extras
);

CREATE TABLE goal_status_log (
    log_id      INTEGER PRIMARY KEY AUTOINCREMENT,
    goal_id     TEXT NOT NULL,
    old_status  TEXT,
    new_status  TEXT NOT NULL,
    changed_at  REAL NOT NULL,
    reason      TEXT DEFAULT ''
);
```

**Indexes:**
- `idx_goals_status` — fast `WHERE status='ACTIVE'`
- `idx_goals_parent` — fast child lookup
- `idx_goals_priority` — sorted by priority
- `idx_goals_updated` — time-ordered

---

## ACID Transactions — Crash Safety

Every write is wrapped in `BEGIN IMMEDIATE / COMMIT / ROLLBACK`:

```python
# update_status() — atomic: goals table + status_log in ONE transaction
self._conn.execute("BEGIN IMMEDIATE;")
try:
    self._conn.execute("UPDATE goals SET status=? WHERE goal_id=?", ...)
    self._conn.execute("INSERT INTO goal_status_log ...", ...)
    self._conn.execute("COMMIT;")
except:
    self._conn.execute("ROLLBACK;")
    raise
```

**Human Analogy:** Jaise bank transfer — ya dono accounts update hote hain,
ya koi nahi. Half-state kabhi nahi.

---

## WAL Mode — No Reader Blocking

```python
self._conn.execute("PRAGMA journal_mode=WAL;")
```

- WAL = Write-Ahead Logging
- Writers write to WAL file
- Readers read from main DB simultaneously
- No blocking — `evaluate_goals()` can read while `submit_goal()` writes

**Human Analogy:** Library mein ek banda naya book rakh raha hai,
doosra already rakhi books padh raha hai — dono simultaneously.

---

## Restart Recovery Flow

```
Brain Process Starts
    |
GoalSystem.__init__()
    |
GoalSystem.initialize()
    |
persistence.initialize()      → Opens SQLite DB (creates if not exists)
    |
persistence.load_active_goals()
    → WHERE status IN ('ACTIVE','PENDING','SUSPENDED','VALIDATED','CREATED')
    → ORDER BY priority_score DESC
    |
For each row:
    → Reconstruct Goal object from DB row + metadata JSON
    → registry.register_goal(goal)
    |
Brain resumes where it left off ✅
```

---

## Status Transition Persistence

Every GoalStatus change is automatically persisted via post-transition hook:

```
goal transitions ACTIVE → COMPLETED
    |
hooks_registry.trigger_post_transition(goal, old_status)
    |
_log_history_on_transition()     → in-memory history tracker
_persist_status_on_transition()  → SQLite update (NEW)
    |
goals table: status = 'COMPLETED'
goal_status_log: ACTIVE → COMPLETED at timestamp
```

**Zero additional code needed** — hooks fire automatically on every transition.

---

## Archive: Old Terminal Goals

```python
# During sleep/maintenance cycle:
archived = store.archive_old_terminals(older_than_days=30)
# Moves COMPLETED/FAILED/CANCELLED goals older than 30 days → ARCHIVED
# Brain's active list stays clean
# LTM can fetch ARCHIVED goals for long-term analysis
```

**Human Analogy:** Purani closed cases archive mein jaati hain.
Active list sirf current cases dikhata hai.

---

## Test Results (26 July 2026)

```
[2]  SQLite DB created + schema initialized: OK
[3]  3 goals inserted: OK
[4]  get_by_id: name=Understand universe, status=ACTIVE: OK
[5]  load_active_goals: ACTIVE+PENDING yes, COMPLETED no: OK
[6]  update_status ACTIVE->SUSPENDED: OK
[7]  status_log 1 entry: OK
[8]  update_progress 45.0%: OK
[9]  get_by_status(PENDING): OK
[10] Stats: {'COMPLETED':1, 'PENDING':1, 'SUSPENDED':1}: OK
[11] Parent-child (2 children): OK
[12] archive_old_terminals: 1 archived: OK
[13] Reopen DB — 5 active goals loaded: OK  ← Persistence verified
```

---

*Document Created: 26 July 2026 | Universe #1 Brain — Goal Persistence System*
