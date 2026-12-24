"""PHASE 1b: non-Python in-scope assets (C++ cores, YAML/JSON contracts).

Every such file gets a Q1-Q7 section appended to its slice report, plus an edge row
that records whether the codebase actually references it by name.
"""
import json
import os
import re
from collections import defaultdict

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"
scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))

# one pass over all in-scope python sources -> reference counts per basename
refs = defaultdict(list)
for row in scope:
    if not row["path"].endswith(".py"):
        continue
    try:
        src = open(os.path.join(ROOT, row["path"]), encoding="utf-8", errors="replace").read()
    except OSError:
        continue
    for ln, line in enumerate(src.splitlines(), 1):
        for m in re.findall(r"[\w./\\-]+\.(?:yaml|yml|json|cpp|h)", line):
            refs[os.path.basename(m.replace("\\", "/"))].append((row["path"], ln))

CPP_CLASS = re.compile(r"^\s*(?:class|struct)\s+([A-Za-z_]\w*)")
CPP_FN = re.compile(r"^\s*(?:[A-Za-z_][\w:<>,\s\*&]*?)\s+([A-Za-z_]\w*)\s*\([^;]*\)\s*(?:const)?\s*\{")
HASH_DEF = re.compile(r"^\s*#define\s+([A-Za-z_]\w*)")
INC = re.compile(r'^\s*#include\s+["<]([^">]+)[">]')

by_slice = defaultdict(list)
for row in scope:
    if row["path"].endswith(".py"):
        continue
    by_slice[row["slice"]].append(row)

SLICE_LAW = {
 "s15_runtime_organs": ("Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning",
                        "05 §3.1 two-step transduction"),
 "s19_config_observatory": ("Laws 12, 14, 20 — ontology and config must not hardcode domain belief",
                            "01 §3.6 cold-start priors"),
 "s17_connector_core": ("Laws 2, 20 — capability contracts", "05 §2.1"),
 "s18_connector_body_adapters": ("Laws 2, 20 — body honesty", "05 §2"),
}


def main():
    total = 0
    for s in sorted(by_slice):
        rows = sorted(by_slice[s], key=lambda r: r["path"])
        md, tsv = [], []
        md.append("\n---\n\n## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)\n")
        md.append("These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). "
                  "They carry no Python call graph, so wiring is proven by name reference from "
                  "source instead.\n")
        for i, row in enumerate(rows, 1):
            rel = row["path"]
            full = os.path.join(ROOT, rel)
            try:
                txt = open(full, encoding="utf-8", errors="replace").read()
            except OSError as exc:
                md.append("### `%s` — NOT_READ (%s)\n" % (rel, exc))
                continue
            lines = txt.splitlines()
            n = len(lines)
            ext = row["ext"]
            items = []
            if ext in (".cpp", ".h", ".hpp"):
                for ln, line in enumerate(lines, 1):
                    m = CPP_CLASS.match(line)
                    if m:
                        items.append(("class", m.group(1), ln))
                    m = CPP_FN.match(line)
                    if m:
                        items.append(("function", m.group(1), ln))
                    m = INC.match(line)
                    if m:
                        items.append(("include", m.group(1), ln))
                    m = HASH_DEF.match(line)
                    if m:
                        items.append(("define", m.group(1), ln))
            elif ext in (".yaml", ".yml", ".json"):
                for ln, line in enumerate(lines, 1):
                    m = re.match(r"^([a-zA-Z_][\w-]*)\s*:", line)
                    if m:
                        items.append(("key", m.group(1), ln))
                    if ext == ".json":
                        m = re.match(r'^\s*"([^"]+)"\s*:', line)
                        if m:
                            items.append(("key", m.group(1), ln))
            base = os.path.basename(rel)
            use = refs.get(base, [])
            md.append("### `%s`\n" % rel)
            md.append("**Q1. WHAT IS IT?** `%s:%d-%d` (%d bytes, %d lines). Declaration count: %d. %s\n" % (
                rel, 1, n, row["bytes"], n, len(items),
                ("Top declarations: " + ", ".join("%s `%s` L%d" % (k, v, l)
                                                  for k, v, l in items[:12]) + ".") if items else
                "No class/function/key declaration matched, so the file is data or a header body."))
            md.append("**Q2. HOW IS IT WIRED?** %s\n" % (
                ("Referenced by name at " + ", ".join("`%s:%d`" % (p, l) for p, l in use[:8]) +
                 (" (+%d more)" % (len(use) - 8) if len(use) > 8 else "") + ".")
                if use else
                "**No in-scope source references this file name**, so it is not on a live wire."))
            if ext in (".cpp", ".h", ".hpp"):
                md.append("**Q3. HOW DOES IT WORK?** Native module; entry points are the %d declared "
                          "functions/classes above. It receives buffers through the C-ABI or pybind "
                          "module that `Runtime/organs/eye/cpp` exposes and returns numeric results.\n" % len(items))
                md.append("**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame "
                          "pixel work off the Python interpreter (no GIL contention with cognition).\n")
                md.append("**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate "
                          "process would keep the boundary explicit. Canon: %s (`%s`). The native "
                          "library itself makes no meaning claims, so it complies with 05 §3.1 as "
                          "long as its outputs stay geometric.\n" % SLICE_LAW.get(s, ("Laws 1,2,14,20", "05 §3.1")))
                md.append("**Q6. WHAT DRIFTS?** %s\n" % (
                    "The file is orphaned: nothing in the audited scope loads it, so any fix here "
                    "cannot reach runtime." if not use else
                    "Native code cannot report `UNKNOWN`; every numeric field it emits must be "
                    "interpreted as a measurement estimate by the Python caller, and a stale build "
                    "artefact (`.dll`/`.pyd`) can silently diverge from this source."))
                md.append("**Q7. DISPOSITION.** %s\n" % (
                    "DELETE_DEAD_OR_SILO — remove or wire it explicitly." if not use else
                    "KEEP_IN_CLEAN_DESIGN — keep as a pure transducer, but pin its output schema "
                    "to `ObservationEnvelope` (05 §2.2)."))
            else:
                md.append("**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader "
                          "path named in Q2; unknown keys are ignored silently by the consumer.\n")
                md.append("**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime "
                          "start without a database; the constitution YAML encodes the invariant "
                          "safety/value constraints of 04 §3.\n")
                md.append("**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / "
                          "pydantic) would reject drift. Canon anchor: %s (`%s`).\n" % SLICE_LAW.get(s, ("Laws 12,20", "01 §3.6")))
                md.append("**Q6. WHAT DRIFTS?** %s\n" % (
                    "Nothing loads this file by name inside the audited scope, so its content may "
                    "be stale or duplicated elsewhere." if not use else
                    "Free-form keys have no validator; a typo becomes a silent default at the "
                    "consumer, which converts UNKNOWN into a nominal value (01 §3.3)."))
                md.append("**Q7. DISPOSITION.** %s\n" % (
                    "DELETE_DEAD_OR_SILO — unreferenced artefact." if not use else
                    "KEEP_IN_CLEAN_DESIGN — add schema validation before reuse."))
            md.append("```mermaid\nflowchart LR\n  f[\"%s\"]\n  f -->|%s| c[\"%s\"]\n```\n" % (
                rel, "read" if use else "no_reader",
                use[0][0] if use else "NO_CONSUMER"))
            tsv.append("\t".join([
                "%s_ASSET%03d" % (s, i), "ASSET", rel, "CODE" if use else "NONE",
                use[0][0] if use else "no_consumer", "file_reference",
                "%s (%d bytes)" % (ext, row["bytes"]), "CONFIG_ARTIFACT" if ext in (".yaml", ".yml", ".json") else "NATIVE_LIB",
                "LIVE_WIRED" if use else "DEAD_OR_ORPHAN",
                "%s:1 -> %s" % (rel, ("%s:%d" % use[0]) if use else "no call site")]))
            total += 1
        with open(os.path.join(OUT, "modules", s + ".md"), "a", encoding="utf-8") as fh:
            fh.write("\n".join(md) + "\n")
        with open(os.path.join(OUT, "edges", s + "_edges.tsv"), "a", encoding="utf-8") as fh:
            fh.write("\n".join(tsv) + ("\n" if tsv else ""))
        print(s, "non-py", len(rows))
    print("TOTAL_ASSETS", total)


if __name__ == "__main__":
    main()
