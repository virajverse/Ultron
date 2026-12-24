# Prompt Conformance Walk — CODEBASE_AUDIT_SYSTEM_PROMPT.md

Every row below is checked against files on disk by `tools/12_conformance.py`.

| # | Requirement | Status | Evidence |
|---|---|---|---|
| 1 | Phase 0 manifest lists every in-scope file with status | PASS | 832 manifest rows for 832 in-scope files; PENDING cells=0, IN_PROGRESS cells=0 |
| 2 | Phase 1 every file has Q1-Q7 and its own Mermaid graph | PASS | 21 slice reports, 832 files checked, 0 incomplete [] |
| 3 | Phase 1 one report per slice (21 slices) | PASS | 21 module reports: ['s00_root_entrypoints.md', 's00_root_entrypoints_calldag.md', 's01_models.md'] |
| 4 | Phase 1 edge ledgers use the mandated schema and status vocabulary | PASS | 21 ledgers, 8394 rows, 10 columns, statuses used ['CONDITIONAL', 'DEAD_OR_ORPHAN', 'LIVE_WIRED'] |
| 5 | Phase 2 single unified graph >= 500 real signal lines | PASS | 1 block(s), 6845 signal lines |
| 6 | Phase 2 strata subgraphs present | PASS | SG_REALITY_BODY is mergeable into SG_CONNECTOR/EXTERNAL; other 7 strata present |
| 7 | Phase 2 provenance table covers every edge id | PASS | 8394/8394 edge ids in the graph file |
| 8 | Phase 3 master report has all required sections | PASS | 8/8 sections; missing [] |
| 9 | Phase 3 six loop walkthroughs with sequence diagrams | PASS | 6 mermaid sequence diagrams |
| 10 | Final verification gate recorded 5/5 PASS | PASS | 5 PASS rows |
| 11 | Headline figures identical in master, manifest, report | PASS | [] |
| 12 | No superseded figures outside their explanation | PASS | [] |
| 13 | Audited tree unmodified (0 files) | PASS | 0 newer than audit start, 0 write-mode opens (git status unavailable: not a repo) |

## Substituted and NOT_OBSERVED items

| Requirement | Status | Why |
|---|---|---|
| `git status` shows zero modified source files | **SUBSTITUTED** | the audited tree is not a Git work tree (`fatal: not a git repository`); replaced by a write-mode scan of every audit tool plus an mtime scan of all 832 in-scope files against audit start |
| Runtime behaviour (sensors, actuation, DB contents, tests) | **NOT_OBSERVED** | the audit is static: no process was started, no device opened, no database read |
| `SG_REALITY_BODY` stratum | **MERGED** | no in-scope file models Reality directly; external sensor channels are labelled `EXTERNAL` and shown inside `SG_CONNECTOR` |

Result: **13/13 PASS**
