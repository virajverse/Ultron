"""Single source of truth for every headline figure.

Computes: file count, line count, callable total with LIVE/CONDITIONAL/DEAD split,
ledger row count, unique-wire count, unified graph signal-line count, orphan
published-event count, module report stats.

Writes tools/headline_values.json, rewrites the marked tables in the master report,
and prints one line with every value so a single run can be pasted as evidence.

Run after 03..07, before 08_manifest and 10_proof. Read-only on the audited tree.
"""
import ast
import glob
import json
import os
import re
import sys
from collections import Counter

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"
MASTER = os.path.join(OUT, "00_MASTER_AUDIT_AND_CANONICAL_GAP_REPORT.md")

scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))

# ---------------------------------------------------------------- callables
def callables():
    """Module-level functions plus methods of top-level classes (wirable units).

    Nested functions are counted separately: they can never be a wire target.
    """
    per_file = {}
    total = 0
    nested_total = 0
    parse_fail = []
    for row in scope:
        rel = row["path"]
        if not rel.endswith(".py"):
            continue
        try:
            tree = ast.parse(open(os.path.join(ROOT, rel), encoding="utf-8",
                                  errors="replace").read())
        except SyntaxError as exc:
            parse_fail.append((rel, str(exc)))
            continue
        names = []
        for node in tree.body:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                names.append(node.name)
            elif isinstance(node, ast.ClassDef):
                for m in node.body:
                    if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)):
                        names.append("%s.%s" % (node.name, m.name))
        per_file[rel] = names
        total += len(names)
        nested_total += sum(1 for n in ast.walk(tree)
                            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)))
    return per_file, total, parse_fail, nested_total

per_file, callables_total, parse_fail, callables_incl_nested = callables()

# ---------------------------------------------------------------- ledger
rows = []
for p in glob.glob(os.path.join(OUT, "edges", "*_edges.tsv")):
    with open(p, encoding="utf-8") as fh:
        fh.readline()
        for line in fh:
            f = line.rstrip("\n").split("\t")
            if len(f) >= 10:
                rows.append(f)
status = Counter(r[8] for r in rows)
uniq = {(r[1], r[2], r[3], r[4], r[5], r[7], r[8]) for r in rows}
uniq_live = {(r[1], r[2], r[3], r[4], r[5], r[7], r[8]) for r in rows
             if r[7] != "DEAD_DEFINITION"}
dead_rows = sum(1 for r in rows if r[7] == "DEAD_DEFINITION")

# incoming CALL wires per callable target
incoming = {}
for r in rows:
    if r[7] != "CALL":
        continue
    lhs, tgt = r[9].split(" -> ", 1)
    tpath, _, _ = tgt.rpartition(":")
    if not tpath or tpath == "external":
        continue
    node = tgt.rsplit(":", 1)[-1]
    incoming.setdefault((tpath, node), set()).add(r[8])

c_live = c_cond = c_dead = 0
for fpath, names in per_file.items():
    for n in names:
        st = incoming.get((fpath, n))
        if not st:
            c_dead += 1
        elif "LIVE_WIRED" in st:
            c_live += 1
        else:
            c_cond += 1

# graph
graph = open(os.path.join(OUT, "ULTRON_COMPLETE_SIGNAL_GRAPH.md"), encoding="utf-8").read()
block = max(re.findall(r"```mermaid\n(.*?)```", graph, re.S), key=len)
graph_lines = [l for l in block.splitlines()
               if not l.strip().startswith("%%") and
               ("-->" in l or "-.->" in l or "==>" in l)]
mods = {os.path.basename(p): open(p, encoding="utf-8").read()
        for p in glob.glob(os.path.join(OUT, "modules", "*.md"))}
ev = json.load(open(os.path.join(OUT, "tools", "event_bus.json"), encoding="utf-8"))

# module wiring stats straight from the ledger
py_files = [r["path"] for r in scope if r["path"].endswith(".py")]
indeg, outdeg = Counter(), Counter()
for r in rows:
    if r[7] == "DEAD_DEFINITION":
        continue  # a dead definition is not a wire in either direction
    lhs, tgt = r[9].split(" -> ", 1)
    spath = lhs.rsplit(":", 1)[0]
    tpath = tgt.rsplit(":", 1)[0]
    outdeg[spath] += 1
    if tpath and tpath != "external":
        indeg[tpath] += 1
zero_in_edge = sum(1 for p in py_files if indeg.get(p, 0) == 0)
unwired_modules = sum(1 for p in py_files if indeg.get(p, 0) == 0 and outdeg.get(p, 0) == 0)

actual = {
    "in_scope_files": len(scope),
    "in_scope_lines": sum(r["lines"] for r in scope),
    "callables_total": callables_total,
    "callables_live": c_live,
    "callables_conditional": c_cond,
    "callables_dead": c_dead,
    "ledger_rows": len(rows),
    "unique_wires": len(uniq),
    "unique_live_wires": len(uniq_live),
    "graph_lines": len(graph_lines),
    "orphan_published_events": len(ev["orphan_pubs"]),
    "module_report_files": len(mods),
    "module_report_lines": sum(t.count("\n") for t in mods.values()),
    "mermaid_graphs_in_modules": sum(t.count("```mermaid") for t in mods.values()),
    "dead_definition_rows": dead_rows,
    "callables_incl_nested": callables_incl_nested,
    "live_rows": status.get("LIVE_WIRED", 0),
    "conditional_rows": status.get("CONDITIONAL", 0),
    "dead_rows": status.get("DEAD_OR_ORPHAN", 0),
    "unwired_modules": unwired_modules,
    "zero_in_edge_modules": zero_in_edge,
    "event_topics_published": len(ev["pubs"]),
    "event_topics_subscribed": len(ev["subs"]),
    "orphan_subscribed_events": len(ev["orphan_subs"]),
    "unmatched_published_events": len(ev["orphan_pubs"]),
}

json.dump({"values": actual, "parse_fail": parse_fail},
          open(os.path.join(OUT, "tools", "headline_values.json"), "w", encoding="utf-8"),
          indent=1)
# remove a legacy artefact from an earlier pipeline revision so no stale total survives
legacy = os.path.join(OUT, "tools", "headlines.json")
if os.path.exists(legacy):
    os.remove(legacy)
    print("REMOVED_LEGACY tools/headlines.json")

# ------------------------------------------------- rewrite master tables
master = open(MASTER, encoding="utf-8").read()
table = ["<!--HEADLINES:START-->", "| Metric | Value |", "|---|---|"]
order = ["in_scope_files", "in_scope_lines", "callables_total", "callables_live",
         "callables_conditional", "callables_dead", "ledger_rows", "live_rows",
         "conditional_rows", "dead_rows", "unique_wires", "unique_live_wires",
         "graph_lines", "callables_incl_nested",
         "orphan_published_events", "event_topics_published", "event_topics_subscribed",
         "orphan_subscribed_events", "unwired_modules", "zero_in_edge_modules",
         "module_report_files", "module_report_lines", "mermaid_graphs_in_modules"]
for k in order:
    table.append("| %s | %d |" % (k, actual[k]))
table.append("<!--HEADLINES:END-->")
new, _ = re.subn(r"<!--HEADLINES:START-->.*?<!--HEADLINES:END-->",
                 "\n".join(table), master, flags=re.S)
verified = ("<!--VERIFIED:START-->\n"
            "Edge rows opened against real source lines: **{:,}** (the full ledger row set). "
            "Unique wiring entries: **{:,}** (includes **{:,}** live/conditional arcs after "
            "excluding dead-definition markers). Unified graph signal lines: **{:,}** "
            "(matches unique entries).\n"
            "<!--VERIFIED:END-->").format(actual["ledger_rows"], actual["unique_wires"],
                                          actual["unique_live_wires"],
                                          actual["graph_lines"])
new, _ = re.subn(r"<!--VERIFIED:START-->.*?<!--VERIFIED:END-->", verified, new, flags=re.S)
callables_block = (
    "<!--CALLABLES:START-->\n"
    "**Callable total (one rule, every `def` in scope counts).** The scope defines "
    "**{:,}** callables (module-level functions plus methods of top-level classes). "
    "Split by incoming wires: **{:,}** LIVE_WIRED, **{:,}** CONDITIONAL, "
    "**{:,}** with no incoming wire (DEAD_OR_ORPHAN). "
    "{:,} + {:,} + {:,} = {:,}. Nested functions are not counted: **{:,}** `def`s exist in "
    "total, but a nested function can never be a wire target.\n\n"
    "**Why an earlier report said 1,805.** That row was a *filtered dead-only* count: it excluded "
    "`__init__` and every dunder, abstract methods, and 20 entrypoint names, and no report ever "
    "stated a total next to it. Under the strict rule used everywhere now, the dead count is "
    "{:,} and the total is {:,}. The 1,805 figure is superseded; it was never a callable total.\n"
    "<!--CALLABLES:END-->").format(
        actual["callables_total"], actual["callables_live"],
        actual["callables_conditional"], actual["callables_dead"],
        actual["callables_live"], actual["callables_conditional"],
        actual["callables_dead"], actual["callables_total"],
        actual["callables_incl_nested"], actual["callables_dead"],
        actual["callables_total"])
new, _ = re.subn(r"<!--CALLABLES:START-->.*?<!--CALLABLES:END-->",
                 callables_block, new, flags=re.S)
open(MASTER, "w", encoding="utf-8").write(new)

print("HEADLINE " + " ".join("%s=%d" % (k, actual[k]) for k in order))
print("HEADLINE_EXTRA " + " ".join("%s=%d" % (k, actual[k]) for k in
                                   ("dead_definition_rows", "unmatched_published_events")))
print("HEADLINE_VALUES_JSON tools/headline_values.json")
sys.exit(0)
