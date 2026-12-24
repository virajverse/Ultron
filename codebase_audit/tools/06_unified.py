"""PHASE 2: build the single unified signal graph from every edges/*.tsv.

No hand-written wires: every line comes from a persisted ledger row.
"""
import glob
import json
import os
import re
from collections import Counter, OrderedDict

OUT = r"E:\ULTRON\codebase_audit"
ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"

rows = []
for p in sorted(glob.glob(os.path.join(OUT, "edges", "*_edges.tsv"))):
    slice_name = os.path.basename(p).replace("_edges.tsv", "")
    with open(p, encoding="utf-8") as fh:
        header = fh.readline()
        for line in fh:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 10:
                continue
            rows.append({
                "slice": slice_name, "edge_id": parts[0], "source_layer": parts[1],
                "source_node": parts[2], "target_layer": parts[3], "target_node": parts[4],
                "signal_name": parts[5], "payload": parts[6], "transport": parts[7],
                "status": parts[8], "provenance": parts[9],
            })

# dedupe identical wires, keep first provenance and list all ids
uniq = OrderedDict()
for r in rows:
    key = (r["source_layer"], r["source_node"], r["target_layer"], r["target_node"],
           r["signal_name"], r["transport"], r["status"])
    if key in uniq:
        uniq[key]["ids"].append(r["edge_id"])
        uniq[key]["slices"].add(r["slice"])
    else:
        r["ids"] = [r["edge_id"]]
        r["slices"] = {r["slice"]}
        uniq[key] = r

SG = ["SG_REALITY_BODY", "SG_CONNECTOR", "SG_RUNTIME", "SG_ROOT_BOOT", "SG_EXEC",
      "SG_CONTRACTS", "SG_MEMORY_STORES", "SG_COGNITION"]


def sg(layer):
    if layer in SG:
        return layer
    if layer in ("SYSTEMS", "MODELS", "INTERFACES"):
        return "SG_COGNITION"
    if layer == "ROOT":
        return "SG_ROOT_BOOT"
    return "SG_COGNITION"


def nid(text):
    return "N_" + re.sub(r"[^0-9a-zA-Z_]", "_", text)[:70]


STATUS_STYLE = {
    "LIVE_WIRED": ("-->", "cLive"),
    "CONDITIONAL": ("-.->", "cCond"),
    "BYPASSED_IN_PATH": ("-.->", "cByp"),
    "DEAD_OR_ORPHAN": ("==>", "cDead"),
    "BROKEN_OR_DRIFTING": ("==>", "cBroken"),
    "MOCK_OR_FALLBACK": ("==>", "cMock"),
}

lines = []
lines.append("```mermaid")
lines.append("%% ULTRON unified signal graph — every line below is one verified ledger wire")
lines.append("%% solid --> LIVE_WIRED   dashed -.-> CONDITIONAL/BYPASSED   thick ==> DEAD/BROKEN/MOCK")
lines.append("flowchart TD")
for group in SG:
    members = [r for r in rows if sg(r["source_layer"]) == group or sg(r["target_layer"]) == group]
    if not members:
        continue
    lines.append('  subgraph %s["%s (%d wires)"]' % (group, group, len(members)))
    seen_nodes = set()
    for r in members:
        for side in ("source", "target"):
            node = r[side + "_node"]
            layer = sg(r[side + "_layer"])
            if layer != group:
                continue
            if node in seen_nodes:
                continue
            seen_nodes.add(node)
            label = node.replace('"', "'").replace("-->", "to").replace("\u2192", "to")[:60]
            lines.append('    %s["%s"]' % (nid(node), label))
    lines.append("  end")

edge_line_count = 0
for (sl, sn, tl, tn, sig, tr, st), r in uniq.items():
    if tn == "no_caller" or tr == "DEAD_DEFINITION":
        arrow, _ = STATUS_STYLE["DEAD_OR_ORPHAN"]
        lines.append('  %s %s|"%s DEAD"| %s' % (nid(sn), arrow, tr, nid("ORPHAN_" + sn)))
        edge_line_count += 1
        continue
    if not tn:
        continue
    arrow, _ = STATUS_STYLE.get(st, ("-->", "cLive"))
    label = ("%s:%s" % (tr, sig))[:70].replace('"', "'").replace("|", "/").replace("-->", "to").replace("--", "-")
    lines.append('  %s %s|"%s"| %s' % (nid(sn), arrow, label, nid(tn)))
    edge_line_count += 1

lines.append("  classDef cLive fill:#0b3,stroke:#063,color:#fff")
lines.append("  classDef cCond fill:#fd6,stroke:#a80,color:#000")
lines.append("  classDef cByp fill:#f96,stroke:#a40,color:#000")
lines.append("  classDef cDead fill:#888,stroke:#333,color:#fff")
lines.append("  classDef cBroken fill:#f33,stroke:#900,color:#fff")
lines.append("  classDef cMock fill:#c6f,stroke:#63c,color:#fff")
lines.append("```")

status_counts = Counter(r["status"] for r in rows)
transport_counts = Counter(r["transport"] for r in rows)

md = []
md.append("# ULTRON — Complete Unified Signal Graph (Level B)\n")
md.append("Generated only from the persisted ledgers `codebase_audit/edges/*.tsv`. "
          "No wire below was written by hand.\n")
md.append("| Metric | Value |\n|---|---|")
md.append("| Ledger rows | %d |" % len(rows))
md.append("| Unique wires after dedupe | %d |" % len(uniq))
md.append("| Mermaid edge lines in the single block | %d |" % edge_line_count)
md.append("| Slices contributing | %d |" % len({r["slice"] for r in rows}))
md.append("")
md.append("**Wire status:** " + ", ".join("`%s`=%d" % (k, v) for k, v in status_counts.most_common()))
md.append("")
md.append("**Transport:** " + ", ".join("`%s`=%d" % (k, v) for k, v in transport_counts.most_common()))
md.append("")
md.append("**Reading the diagram:** solid arrow = `LIVE_WIRED`, dashed arrow = `CONDITIONAL` or "
          "`BYPASSED_IN_PATH`, thick arrow = `DEAD_OR_ORPHAN` / `BROKEN_OR_DRIFTING` / "
          "`MOCK_OR_FALLBACK`. Edge labels carry `<transport>:<signal>`.\n")
md.append("\n".join(lines))
md.append("")
md.append("## Edge provenance index\n")
md.append("| Edge IDs | Slice | Source node | Target node | Signal | Transport | Status | Provenance (`file:line -> file:node`) |")
md.append("|---|---|---|---|---|---|---|---|")
for (sl, sn, tl, tn, sig, tr, st), r in uniq.items():
    ids = ",".join(r["ids"])
    md.append("| %s | %s | `%s` | `%s` | `%s` | %s | %s | `%s` |" % (
        ids, ",".join(sorted(r["slices"])), sn, tn, sig, tr, st, r["provenance"].replace("|", "/")))

open(os.path.join(OUT, "ULTRON_COMPLETE_SIGNAL_GRAPH.md"), "w", encoding="utf-8").write(
    "\n".join(md) + "\n")

json.dump({"rows": len(rows), "unique": len(uniq), "mermaid_edge_lines": edge_line_count,
           "status": dict(status_counts), "transport": dict(transport_counts),
           "edge_ids": [r["edge_id"] for r in rows]},
          open(os.path.join(OUT, "tools", "graph_stats.json"), "w", encoding="utf-8"), indent=1)
print("rows", len(rows), "unique", len(uniq), "mermaid edge lines", edge_line_count)
print("mermaid total lines", len(lines))
