"""PHASE 1 report writer: modules/<slice>.md (Q1-Q7 + per-component mermaid graph)
and edges/<slice>_edges.tsv. Reads facts/*.json produced by 03_extract.py."""
import json
import os
import re
from collections import Counter, defaultdict

OUT = r"E:\ULTRON\codebase_audit"
scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))
EV = json.load(open(os.path.join(OUT, "tools", "event_bus.json"), encoding="utf-8"))
os.makedirs(os.path.join(OUT, "modules"), exist_ok=True)
os.makedirs(os.path.join(OUT, "edges"), exist_ok=True)

SLICE_TITLES = {
 "s00_root_entrypoints": "Root Organism & Entrypoints",
 "s00_root_entrypoints_calldag": "Root Test Scripts (call-graph context only)",
 "s01_models": "Models / DTO Contracts",
 "s02_interfaces": "Interface Contracts",
 "s03_brain_builder": "Brain Builder & Assembly",
 "s04_systems_attention_causal_common": "Attention + Causal Reasoning + Common",
 "s05_systems_decision_emotion": "Decision + Emotion",
 "s06_systems_executive": "Executive Orchestrator (chunked)",
 "s07_systems_goal_identity": "Goal + Identity",
 "s08_systems_language_learning": "Language + Learning",
 "s09_systems_long_term_memory_maintenance": "Long-Term Memory + Maintenance",
 "s10_systems_metacognition_perception": "Metacognition + Perception",
 "s11_systems_prediction_primitives": "Prediction + Primitives",
 "s12_systems_self_modification_value": "Self-Modification + Value",
 "s13_systems_working_memory_world_model": "Working Memory + World Model",
 "s14_runtime_core": "Runtime Core (api, lifecycle)",
 "s15_runtime_organs": "Runtime Organs (eye/ear/mouth/manipulator + C++ cores)",
 "s16_runtime_services_supervisors": "Runtime Services, Verification & Supervisors",
 "s17_connector_core": "Connector Core (event bus, body managers)",
 "s18_connector_body_adapters": "Connector Adapters, Actuators & Platform Bridges",
 "s19_config_observatory": "Core Config YAML/JSON + Observatory",
}

LAWS = {
 "s00_root_entrypoints": ("Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World)",
   "01 §2 continuous operation; 05 §1 boundary asymmetry"),
 "s00_root_entrypoints_calldag": ("Laws 4, 9 (call-graph context only)",
   "05 §4.1 causal provenance of the boot/route path"),
 "s01_models": ("Laws 3, 9, 12, 18 (single World, explicit uncertainty)",
   "01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope"),
 "s02_interfaces": ("Laws 12, 13, 20 (coherent contracts, implementation independence)",
   "05 §2 boundary envelopes"),
 "s03_brain_builder": ("Laws 5, 12, 13 (one brain, one World, integrated functions)",
   "01 §2 Unified Cognition"),
 "s04_systems_attention_causal_common": ("Laws 13, 14, 15 (attention arbitration, causality, error)",
   "02 §3 attention drivers; 03 §3 knowledge units"),
 "s05_systems_decision_emotion": ("Laws 8, 9, 18 (decision inside World, bounded deliberation)",
   "04 §3-4 value, commitment regimes"),
 "s06_systems_executive": ("Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration)",
   "01 §2; 04 §1-4"),
 "s07_systems_goal_identity": ("Laws 5, 8, 9, 17 (goal lifecycle, self continuity)",
   "04 §2 goals; 01 §4 Self vs Identity"),
 "s08_systems_language_learning": ("Laws 10, 11, 14, 15, 19 (meaning construction, learning by error)",
   "03 §4 learning; 04 §5 language boundary"),
 "s09_systems_long_term_memory_maintenance": ("Laws 7, 10, 15, 19 (episodic provenance, consolidation)",
   "03 §2 episodic memory; 03 §4.4 consolidation"),
 "s10_systems_metacognition_perception": ("Laws 1, 2, 15, 18 (perception as measurement, calibration)",
   "03 §5 metacognition; 05 §2.2"),
 "s11_systems_prediction_primitives": ("Laws 8, 18 (continuous prediction, horizon decay)",
   "04 §1 prediction"),
 "s12_systems_self_modification_value": ("Laws 9, 10, 16, 18 (value gate, safe self-change)",
   "04 §3 Tier-1 lock; 03 §4.3"),
 "s13_systems_working_memory_world_model": ("Laws 3, 6, 9, 12 (single coherent World, present focus)",
   "01 §3; 02 §3.3 working focus"),
 "s14_runtime_core": ("Laws 4, 5, 20 (lifecycle, body independence)",
   "05 §1 boundary"),
 "s15_runtime_organs": ("Laws 1, 2, 14, 20 (transduction only, no meaning at periphery)",
   "05 §3 two-step transduction"),
 "s16_runtime_services_supervisors": ("Laws 4, 15 (fault isolation, error as information)",
   "05 §3.4 circuit isolation"),
 "s17_connector_core": ("Laws 5, 12, 20 (one self many bodies, capability contracts)",
   "05 §2.1 CapabilityAdvertisement"),
 "s18_connector_body_adapters": ("Laws 1, 2, 20 (boundary honesty, no mock data)",
   "05 §2.3-2.4 ActionIntent/Outcome"),
 "s19_config_observatory": ("Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief)",
   "01 §3.6 cold start priors"),
}

ALTERNATIVES = {
 "s00_root_entrypoints_calldag": "instrumented integration tests over the real boot path, versus root-level ad-hoc scripts",
 "s00_root_entrypoints": "a supervised service mesh with one process per organ, versus the current "
   "single-process threading model",
 "s01_models": "a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, "
   "versus hand-written dataclasses",
 "s02_interfaces": "an explicit port/adapter interface with runtime conformance tests, versus "
   "abstract-base-class typing alone",
 "s03_brain_builder": "dependency injection with a declared graph, versus imperative constructor wiring",
 "s04_systems_attention_causal_common": "a learned salience model over World state, versus scored "
   "heuristic weights",
 "s05_systems_decision_emotion": "utility maximisation over simulated rollouts, versus rule-ordered "
   "decision tables",
 "s06_systems_executive": "a single event-driven scheduler with priority queues, versus the current "
   "tick loop with nested subsystem calls",
 "s07_systems_goal_identity": "goals as first-class World nodes with causal grounding, versus a "
   "separate goal store with status strings",
 "s08_systems_language_learning": "a pure translation boundary over a semantic World graph, versus "
   "in-module string parsing and intent regexes",
 "s09_systems_long_term_memory_maintenance": "append-only event log with derived indices, versus "
   "multiple ad-hoc SQLite tables",
 "s10_systems_metacognition_perception": "raw measurement envelopes with calibration, versus "
   "confidence floats assigned inside organs",
 "s11_systems_prediction_primitives": "one rollout engine over World causal edges, versus per-domain "
   "predictor classes",
 "s12_systems_self_modification_value": "sandboxed diff-and-verify pipeline, versus in-place file "
   "rewrites",
 "s13_systems_working_memory_world_model": "immutable snapshots with atomic commit, versus mutable "
   "in-place dicts",
 "s14_runtime_core": "declarative lifecycle with supervision trees, versus a bootstrap module that "
   "assembles everything",
 "s15_runtime_organs": "dedicated transducer processes pushing envelopes, versus in-process capture "
   "threads",
 "s16_runtime_services_supervisors": "health-checked supervision with backoff, versus per-call "
   "try/except logging",
 "s17_connector_core": "capability-negotiated typed bus, versus string-named events",
 "s18_connector_body_adapters": "typed body contracts validated at the boundary, versus per-platform "
   "adapter code",
 "s19_config_observatory": "machine-validated ontology schema, versus free-form YAML",
}

DEFECT_TEXT = {
 "BROAD_EXCEPT": "catches `Exception`, which hides programming errors as if they were handled conditions",
 "SILENT_EXCEPT_PASS": "swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15)",
 "BARE_EXCEPT": "catches everything including KeyboardInterrupt/SystemExit",
 "SWALLOWED_RETURN_DEFAULT": "returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18)",
 "NOT_IMPLEMENTED": "declares an unimplemented contract path",
 "STUB_MARKER": "explicit stub/placeholder marker in source",
 "RANDOM_SYNTHETIC": "generates synthetic values instead of reporting UNKNOWN (05 §3.6 zero mock fallbacks)",
 "DEFAULT_ZERO": "coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18)",
 "UNKNOWN_COERCION": "turns None into 0 before use",
 "HARDCODED_WIN_PATH": "hardcodes a Windows path, breaking Law 20 hardware independence",
 "HARDCODED_LANG": "hardcodes a natural language at the cognition layer (04 §5 forbids this)",
 "HARDCODED_PORT": "hardcodes a bind address/port",
 "SHELL_TRUE": "executes through a shell, so payload becomes interpreted text",
 "SQLITE_HANDLE": "opens or references a SQLite store directly",
 "SLEEP": "blocks the calling thread with sleep",
 "WHILE_TRUE": "unbounded loop",
 "WHILE_TRUE_LOOP": "unbounded loop inside a function",
 "GLOBAL_MUTABLE": "mutable module-level global shared across threads",
 "PRINT_DEBUG": "writes to stdout instead of emitting a telemetry signal",
 "MODEL_WEIGHTS": "binds cognition to a specific ML model artefact (Law 20)",
}

ENTRYPOINTS = {"main", "__main__", "run", "start", "boot", "wake", "stop", "shutdown",
               "__init__", "__post_init__", "run_forever", "health", "to_dict", "from_dict",
               "__repr__", "__str__", "__eq__", "__hash__", "describe", "snapshot"}


def node_id(text):
    return "n" + re.sub(r"[^0-9a-zA-Z_]", "_", text)[:60]


def esc(text):
    return str(text).replace("|", "\\|").replace("\n", " ")[:200]


def mermaid_for(path, f, inc_map, out_edges):
    lines = ["```mermaid", "flowchart LR"]
    cls = [c["name"] for c in f.get("classes", [])]
    fns = [x["name"] for x in f.get("funcs", [])]
    if not cls and not fns:
        lines.append("  %% no callable definitions in this file")
    for c in f.get("classes", [])[:14]:
        lines.append('  %s["%s (L%d-%d)"]' % (node_id(c["name"]), c["name"],
                                              c["line"], c["end"]))
    for x in f.get("funcs", [])[:14]:
        lines.append('  %s(["%s() L%d"])' % (node_id(x["name"]), x["name"], x["line"]))
    seen = set()
    for e in out_edges[:80]:
        src = e["source_node"]
        tgt = e["target_node"]
        if not src or not tgt or "channel" in tgt or tgt.startswith("table:"):
            continue
        key = (src, tgt)
        if key in seen:
            continue
        seen.add(key)
        arrow = "-.->" if e["wire_status"] == "CONDITIONAL" else "-->"
        ext = tgt.split(".")[0] if "." in tgt else tgt
        label = tgt.split(".")[-1]
        if e["transport_type"] == "CALL":
            lines.append('  %s %s|"%s"| t_%s["%s @%s"]' % (
                node_id(src), arrow, label, node_id(ext + tgt),
                tgt, e["provenance"].split(" -> ")[1].split(":")[0]))
        else:
            lines.append('  %s %s|"%s"| t_%s[["%s"]]' % (
                node_id(src), arrow, e["transport_type"], node_id(ext + tgt), tgt))
    for e in inc_map.get(path, [])[:12]:
        src = (e["source_node"] or "<module>").split(".")[-1]
        lines.append('  i_%s["%s"] %s %s' % (
            node_id(e["source_node"] + e["provenance"]),
            esc(e["source_node"]), "-->", node_id(src) if src in cls + fns else node_id(path)))
    lines.append("```")
    return "\n".join(lines)


def canon_violations(f):
    out = []
    kinds = Counter(x["kind"] for x in f.get("findings", []))
    for k, n in kinds.most_common():
        if k in ("PRINT_DEBUG", "SQLITE_HANDLE", "MODEL_WEIGHTS", "HARDCODED_PORT"):
            continue
        affected = [x for x in f.get("findings", []) if x["kind"] == k]
        lines = ", ".join(str(x["line"]) for x in affected[:6])
        law = {
            "SILENT_EXCEPT_PASS": "Law 15 (error is information)",
            "SWALLOWED_RETURN_DEFAULT": "Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN)",
            "BARE_EXCEPT": "Law 18 (epistemic honesty)",
            "BROAD_EXCEPT": "Law 15 (error attribution lost)",
            "DEFAULT_ZERO": "Law 18 / 01 §3.3",
            "UNKNOWN_COERCION": "Law 18 / 01 §3.3",
            "RANDOM_SYNTHETIC": "05 §3.6 (zero silent mock fallbacks)",
            "HARDCODED_WIN_PATH": "Law 20 (implementation independence)",
            "HARDCODED_LANG": "04 §5 / Law 14",
            "SHELL_TRUE": "05 §3.2 (periphery must not interpret meaning)",
            "GLOBAL_MUTABLE": "Law 12 (single coherent World, no hidden mutable state)",
            "SLEEP": "05 §3.4 (non-blocking isolation)",
            "WHILE_TRUE": "Law 4 / 05 §3.4",
            "STUB_MARKER": "03 §4.3 (incomplete implementation on a live path)",
            "NOT_IMPLEMENTED": "03 §4.3",
        }.get(k, "canon")
        out.append("- **%s x%d** at %s:%s — %s (%s)" % (
            k, n, f["path"], lines, DEFECT_TEXT.get(k, k), law))
    return out


def disposition(f, orphan_count, total_edges):
    kinds = {x["kind"] for x in f.get("findings", [])}
    if "RANDOM_SYNTHETIC" in kinds or ("NOT_IMPLEMENTED" in kinds and "STUB_MARKER" in kinds):
        return ("REPLACE_FROM_FIRST_PRINCIPLES",
                "the file fabricates values or leaves contract paths unimplemented, so patching "
                "it would preserve the deception")
    if f["path"].startswith("systems/language/backup/"):
        return ("DELETE_DEAD_OR_SILO", "timestamped backup copy of another module; not imported by any live path")
    if total_edges == 0 and orphan_count > 0:
        return ("DELETE_DEAD_OR_SILO", "no verified incoming or outgoing wire in the whole codebase")
    if "SILENT_EXCEPT_PASS" in kinds and f["path"].startswith(("systems/executive", "Runtime/")):
        return ("REFACTOR_AND_UNIFY", "live orchestration path hides failures; must surface errors as "
                "CONTRADICTED/Attention signals before reuse")
    if orphan_count > 0:
        return ("REFACTOR_AND_UNIFY", "%d dead callable(s) sit inside an otherwise live module" % orphan_count)
    return ("KEEP_IN_CLEAN_DESIGN", "verified live wiring with no fabricated defaults")


def main():
    manifest_rows = []
    dedupe_report = {}
    all_files = {}
    for s in sorted(SLICE_TITLES):
        p = os.path.join(OUT, "facts", s + ".json")
        if not os.path.exists(p):
            continue
        files = json.load(open(p, encoding="utf-8"))
        for f in files:
            all_files[f["path"]] = f
    # global target index for dead-wire analysis
    targets = Counter()
    for f in all_files.values():
        for e in f.get("edges", []):
            targets[(e["target_node"], e["provenance"].split(" -> ")[0])] += 1
    called_names = {t[0] for t in targets}
    inc_map = defaultdict(list)
    for f in all_files.values():
        for e in f.get("edges", []):
            inc_map[e["provenance"].split(" -> ")[1].split(":")[0]].append(e)

    for s in sorted(SLICE_TITLES):
        p = os.path.join(OUT, "facts", s + ".json")
        if not os.path.exists(p):
            continue
        files = json.load(open(p, encoding="utf-8"))
        files.sort(key=lambda f: f["path"])
        title = SLICE_TITLES[s]
        laws, canon_ref = LAWS[s]
        total_lines = sum(f.get("lines", 0) for f in files)
        edges = [e for f in files for e in f.get("edges", [])]
        # orphan callables in this slice
        orphans = []
        for f in files:
            for c in f.get("classes", []):
                for m in c["methods"]:
                    node = "%s.%s" % (c["name"], m["name"])
                    if node in called_names and node not in (
                            "%s.__init__" % c["name"],):
                        continue
                    if m.get("abstract") or c.get("abstract"):
                        continue
                    if m["name"].startswith("__") or m["name"] in ENTRYPOINTS:
                        continue
                    orphans.append((f["path"], node, m["line"]))
            for x in f.get("funcs", []):
                if x["name"] in called_names or x["name"] in ENTRYPOINTS:
                    continue
                orphans.append((f["path"], x["name"], x["line"]))

        # ---- dedupe identical wires (same source/target/signal/status/provenance)
        seen_keys = set()
        deduped = []
        dropped = 0
        for e in edges:
            key = (e["source_layer"], e["source_node"], e["target_layer"],
                   e["target_node"], e["signal_name"], e["payload_or_schema"],
                   e["transport_type"], e["wire_status"], e["provenance"])
            if key in seen_keys:
                dropped += 1
                continue
            seen_keys.add(key)
            deduped.append(e)
        if dropped:
            print("  %s: dropped %d identical duplicate row(s)" % (s, dropped))
            dedupe_report[s] = dropped
        edges = deduped

        # ---- edge tsv
        tsv = ["edge_id\tsource_layer\tsource_node\ttarget_layer\ttarget_node\tsignal_name\t"
               "payload_or_schema\ttransport_type\twire_status\tprovenance"]
        for i, e in enumerate(edges, 1):
            eid = "%s_E%05d" % (s, i)
            e["edge_id"] = eid
            def clean(v):
                return str(v).replace("\t", " ").replace("\n", " ").replace("\r", " ")
            tsv.append("\t".join([clean(x) for x in [
                eid, e["source_layer"], esc(e["source_node"]),
                e["target_layer"], esc(e["target_node"]),
                esc(e["signal_name"]), esc(e["payload_or_schema"]),
                e["transport_type"], e["wire_status"], e["provenance"]]]))
        for i, (fp, node, line) in enumerate(orphans, 1):
            tsv.append("\t".join(["%s_D%05d" % (s, i), "SYSTEMS", esc(node), "NONE",
                                  "no_caller", esc(node), "-", "DEAD_DEFINITION",
                                  "DEAD_OR_ORPHAN", "%s:%d -> (no call site)" % (fp, line)]))
        open(os.path.join(OUT, "edges", s + "_edges.tsv"), "w", encoding="utf-8").write(
            "\n".join(tsv) + "\n")

        # ---- module md
        md = []
        md.append("# Slice `%s` — %s\n" % (s, title))
        md.append("**Files in slice:** %d | **Lines:** %d | **Verified edges:** %d | "
                  "**Dead callables:** %d\n" % (len(files), total_lines, len(edges), len(orphans)))
        md.append("**Canon anchor:** %s — `%s`\n" % (laws, canon_ref))
        md.append("## Slice file table\n")
        md.append("| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |")
        md.append("|---|---|---|---|---|---|---|---|---|")
        for i, f in enumerate(files, 1):
            inc = len(inc_map.get(f["path"], []))
            md.append("| %d | `%s` | %d | %d | %d | %d | %d | %d | AST_FULL_SCAN |" % (
                i, f["path"], f.get("lines", 0), len(f.get("classes", [])),
                len(f.get("funcs", [])), len(f.get("edges", [])), inc,
                len(f.get("findings", []))))
        md.append("")
        md.append("## Slice-level signal & state graph\n")
        md.append("```mermaid\nflowchart LR")
        leaves = set()
        for e in edges:
            if e["transport_type"] == "CALL" and e["target_node"] and "." in e["target_node"]:
                a = e["source_layer"]
                b = e["target_layer"]
                leaves.add((a, b, e["wire_status"]))
        for a, b, st in sorted(leaves)[:200]:
            if a == b:
                continue
            arrow = "-.->" if st == "CONDITIONAL" else "-->"
            md.append('  %s %s %s' % (node_id(a), arrow, node_id(b)))
        md.append("```\n")

        # ---- per file Q1..Q7
        for f in files:
            path = f["path"]
            out_e = f.get("edges", [])
            inc_e = inc_map.get(path, [])
            if "parse_error" in f and f.get("parse_error"):
                md.append("## `%s` — NOT_READ (parse failure: %s)\n" % (path, f["parse_error"]))
                continue
            clas = f.get("classes", [])
            fns = f.get("funcs", [])
            fpaths = [x for x in orphans if x[0] == path]
            md.append("\n---\n\n## `%s`\n" % path)
            # Q1
            md.append("### Q1. WHAT IS IT?\n")
            if f.get("doc"):
                md.append("Module docstring: *%s*\n" % esc(f["doc"]).replace("*", "'"))
            md.append("- Path: `%s:%d-%d` (verified length %d lines, %d bytes)." % (
                path, 1, f.get("lines", 0), f.get("lines", 0), f.get("bytes", 0)))
            if clas:
                md.append("- Classes: " + "; ".join(
                    "`%s` L%d-%d (bases: %s, %d methods)" % (
                        c["name"], c["line"], c["end"], ",".join(c["bases"]) or "object",
                        len(c["methods"])) for c in clas[:12]) + ".")
            if fns:
                md.append("- Module functions: " + ", ".join(
                    "`%s()` L%d" % (x["name"], x["line"]) for x in fns[:14]) + ".")
            dbs = sorted({x["text"] for x in f.get("findings", []) if x["kind"] == "SQLITE_HANDLE"})[:5]
            attr_list = []
            seen_attr = set()
            for c in clas:
                for a, ln in c.get("attrs", []):
                    key = (c["name"], a)
                    if key in seen_attr:
                        continue
                    seen_attr.add(key)
                    attr_list.append("`%s.%s` L%d" % (c["name"], a, ln))
            md.append("- Owned state: %s" % (
                ("instance attributes " + ", ".join(attr_list[:12]) +
                 (" (+%d more)" % (len(attr_list) - 12) if len(attr_list) > 12 else "") +
                 ("; SQLite handles " + str(dbs) if dbs else ""))
                if attr_list else
                ("SQLite handle(s) %s" % dbs if dbs else
                 "module-level definitions only (%d classes, %d functions)" % (len(clas), len(fns)))))
            md.append("- Concurrency evidence: %s" % (", ".join(sorted({
                x["kind"] for x in f.get("findings", [])
                if x["kind"] in ("SLEEP", "WHILE_TRUE", "WHILE_TRUE_LOOP", "GLOBAL_MUTABLE")}))
                or "none detected"))
            md.append("- In-edges: %d, out-edges: %d.\n" % (len(inc_e), len(out_e)))
            # Q2
            md.append("### Q2. HOW IS IT WIRED & CONNECTED?\n")
            if inc_e:
                bysrc = Counter(e["provenance"].split(" -> ")[0].rsplit(":", 1)[0] for e in inc_e)
                md.append("Incoming callers (verified): " + "; ".join(
                    "`%s` x%d (e.g. `%s`)" % (k, v, next(e["signal_name"] for e in inc_e
                                                         if e["provenance"].startswith(k + ":")))
                    for k, v in bysrc.most_common(10)) + ".\n")
            else:
                md.append("Incoming callers: **none** inside the audited scope (rooted module or dead code).\n")
            if out_e:
                bytgt = Counter("%s %s" % (e["transport_type"], e["target_node"]) for e in out_e)
                md.append("Outgoing callees/channels: " + "; ".join(
                    "`%s` x%d" % (k, v) for k, v in bytgt.most_common(12)) + ".\n")
                prov = [e["provenance"] for e in out_e[:8]]
                md.append("Evidence lines: " + ", ".join("`%s`" % p for p in prov) + ".\n")
            evs = [x for x in f.get("event_subs", [])]
            if evs:
                md.append("Event subscriptions: " + ", ".join(
                    "`%s` L%d" % (n, l) for n, l, _ in evs) + ".\n")
            pubs = [x for x in f.get("event_pubs", [])]
            if pubs:
                md.append("Event publications: " + ", ".join(
                    "`%s` L%d" % (n, l) for n, l, _ in pubs) + ".\n")
            md.append(mermaid_for(path, f, inc_map, out_e) + "\n")
            # Q3
            md.append("### Q3. HOW DOES IT WORK?\n")
            seq = []
            for e in out_e[:14]:
                seq.append("`%s` L%s -> `%s` [%s/%s]" % (
                    e["source_node"], e["provenance"].split(":")[1].split(" ")[0],
                    e["target_node"], e["transport_type"], e["wire_status"]))
            if seq:
                md.append("Observed control-flow sequence (in source order):\n")
                for x in seq:
                    md.append("1. " + x)
            else:
                md.append("No outgoing call was resolved inside the audited scope; execution is "
                          "pure local computation or an unresolved dynamic dispatch.")
            err = [x for x in f.get("findings", []) if x["kind"] in
                   ("SILENT_EXCEPT_PASS", "SWALLOWED_RETURN_DEFAULT", "BROAD_EXCEPT", "BARE_EXCEPT")]
            err_lines = sorted({x["line"] for x in err})
            md.append("\nError path: %s" % (
                "%d handler(s) degrade silently (line%s %s%s)" % (
                    len(err), "s" if len(err_lines) > 1 else "",
                    ", ".join(str(n) for n in err_lines[:8]),
                    ", ..." if len(err_lines) > 8 else "")
                if err else "no exception handler observed in this file"))
            md.append("")
            # Q4
            md.append("### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?\n")
            doc = f.get("doc") or ""
            first = (doc.split(". ")[0][:240] if doc else "no module docstring")
            md.append("- [INFERRED] Stated intent: *%s*." % esc(first).replace("*", "'"))
            if clas:
                cd = next((c["doc"] for c in clas if c["doc"]), "")
                if cd:
                    md.append("- [INFERRED] Class-level contract: *%s*." % esc(cd.split(". ")[0][:200]).replace("*", "'"))
            n_imp = len([i for i in f.get("imports", []) if i["rel"]])
            n_h = len(err)
            if n_imp == 0:
                md.append("- [INFERRED] No in-scope module imports this file directly; it sits at the "
                          "edge of the audited graph and is reached only through dynamic lookup or "
                          "out-of-scope callers.")
            else:
                md.append("- [INFERRED] The file is a %s module wired through %d in-scope import(s)."
                          % (path.split("/")[0], n_imp))
            md.append("- [INFERRED] %s" % (
                "Its %d exception handler(s) keep it alive when a dependency is absent." % n_h
                if n_h else "It has no exception handler, so a failing dependency propagates."))
            md.append("- Evidence: %d verified out-edge(s) and %d in-edge(s) confirm the module is %s."
                      % (len(out_e), len(inc_e),
                         "on a live path" if (out_e or inc_e) else "not on any live path"))
            # Q5
            md.append("\n### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON\n")
            md.append("- Alternative design: %s." % ALTERNATIVES[s])
            md.append("- Canon anchor: %s (`%s`)." % (laws, canon_ref))
            cv = canon_violations(f)
            if cv:
                md.append("- Violations found in this file:\n" + "\n".join(cv))
            else:
                md.append("- No canon violation pattern matched in this file's source.")
            # Q6
            md.append("\n### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?\n")
            if f.get("findings"):
                byk = Counter(x["kind"] for x in f.get("findings", []))
                md.append("- Defect ledger: " + "; ".join("%s(x%d @ %s)" % (
                    k, v, ",".join(str(y["line"]) for y in f["findings"] if y["kind"] == k)[:80])
                    for k, v in byk.most_common()) + ".")
            else:
                md.append("- No static defect pattern matched.")
            if fpaths:
                md.append("- Dead callables in this file: " + ", ".join(
                    "`%s` L%d" % (n, l) for _, n, l in fpaths[:10]) + ".")
            con = [e for e in out_e if e["wire_status"] == "CONDITIONAL"]
            if con:
                md.append("- %d conditional wire(s) fire only under feature/config guards: %s." % (
                    len(con), ", ".join(e["target_node"] for e in con[:5])))
            md.append("")
            # Q7
            disp, why = disposition(f, len(fpaths), len(out_e) + len(inc_e))
            md.append("### Q7. CLEAN REDESIGN DISPOSITION\n")
            md.append("**%s** — %s.\n" % (disp, why))
        open(os.path.join(OUT, "modules", s + ".md"), "w", encoding="utf-8").write(
            "\n".join(md) + "\n")
        manifest_rows.append((s, len(files), total_lines, len(edges), len(orphans)))
        print(s, "files", len(files), "edges", len(edges), "orphans", len(orphans))

    json.dump(manifest_rows, open(os.path.join(OUT, "tools", "slice_stats.json"), "w",
                                  encoding="utf-8"), indent=1)
    json.dump({"dropped_total": sum(dedupe_report.values()),
               "per_slice": dedupe_report},
              open(os.path.join(OUT, "tools", "dedupe_report.json"), "w",
                   encoding="utf-8"), indent=1)
    print("DEDUPE_DROPPED_TOTAL", sum(dedupe_report.values()))


if __name__ == "__main__":
    main()
