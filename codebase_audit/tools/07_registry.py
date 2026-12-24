"""Phase 3 aggregate registries for the master report."""
import glob
import hashlib
import json
import os
from collections import Counter, defaultdict

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"
scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))
facts = {}
for p in glob.glob(os.path.join(OUT, "facts", "*.json")):
    for f in json.load(open(p, encoding="utf-8")):
        facts[f["path"]] = f

# 1. duplicate content
hashes = defaultdict(list)
for row in scope:
    try:
        h = hashlib.sha256(open(os.path.join(ROOT, row["path"]), "rb").read()).hexdigest()
    except OSError:
        continue
    hashes[h].append(row["path"])
dups = {h: v for h, v in hashes.items() if len(v) > 1}

# 2. sqlite stores
db_paths = defaultdict(list)
for path, f in facts.items():
    for x in f.get("findings", []):
        if x["kind"] == "SQLITE_HANDLE":
            db_paths[x["text"]].append((path, x["line"]))

# 3. event bus orphans
ev = json.load(open(os.path.join(OUT, "tools", "event_bus.json"), encoding="utf-8"))

# 4. findings with locations
by_kind = defaultdict(list)
for path, f in facts.items():
    for x in f.get("findings", []):
        by_kind[x["kind"]].append((path, x["line"], x["text"][:100]))

# 5. in/out degree
outdeg = Counter()
indeg = Counter()
for path, f in facts.items():
    outdeg[path] = len(f.get("edges", []))
    for e in f.get("edges", []):
        tgt = e["provenance"].split(" -> ")[1].split(":")[0]
        indeg[tgt] += 1

dead_modules = [r["path"] for r in scope if r["path"].endswith(".py")
                and indeg.get(r["path"], 0) == 0 and outdeg.get(r["path"], 0) == 0]
unreferenced = [r["path"] for r in scope if r["path"].endswith(".py")
                and indeg.get(r["path"], 0) == 0]

# 6. cross-slice call matrix
mat = Counter()
for path, f in facts.items():
    for e in f.get("edges", []):
        tgt = e["provenance"].split(" -> ")[1].split(":")[0]
        mat[(f["slice"], facts.get(tgt, {}).get("slice", "OUTSIDE"))] += 1

out = {
    "duplicates": {h: v for h, v in dups.items()},
    "duplicate_groups": len(dups),
    "duplicate_files": sum(len(v) - 1 for v in dups.values()),
    "db_handles": {k: v[:6] for k, v in sorted(db_paths.items(),
                                                key=lambda kv: -len(kv[1]))[:40]},
    "event_orphan_pubs": ev["orphan_pubs"],
    "event_orphan_subs": ev["orphan_subs"],
    "findings_top": {k: v[:12] for k, v in by_kind.items()},
    "finding_counts": {k: len(v) for k, v in by_kind.items()},
    "dead_modules": dead_modules,
    "unreferenced_modules": unreferenced,
    "top_in_degree": indeg.most_common(25),
    "top_out_degree": outdeg.most_common(15),
    "cross_slice": [list(k) + [v] for k, v in mat.most_common(30)],
    "files_zero_edges": [r["path"] for r in scope if r["path"].endswith(".py")
                         and not facts.get(r["path"], {}).get("edges")
                         and indeg.get(r["path"], 0) == 0],
}
json.dump(out, open(os.path.join(OUT, "tools", "registry.json"), "w", encoding="utf-8"), indent=1)

print("DUPLICATE_GROUPS", out["duplicate_groups"], "EXTRA_FILES", out["duplicate_files"])
print("DEAD_MODULES(both directions 0)", len(dead_modules), dead_modules[:15])
print("UNREFERENCED(in=0)", len(unreferenced))
print("ZERO_EDGE_FILES", len(out["files_zero_edges"]))
print("\nDUP SAMPLE:")
for h, v in list(dups.items())[:12]:
    print("  ", v)
print("\nDB HANDLES", len(db_paths))
for k, v in list(out["db_handles"].items())[:12]:
    print("   %-60s %s" % (k[:60], v[:2]))
print("\nORPHAN PUBS", list(ev["orphan_pubs"].items())[:12])
print("\nTOP IN-DEGREE", indeg.most_common(12))
print("\nTOP OUT-DEGREE", outdeg.most_common(8))
print("\nFINDING COUNTS", sorted(out["finding_counts"].items(), key=lambda kv: -kv[1]))
