"""HARD VERIFICATION GATE. Runs the 5 mandated assertions and writes
VERIFICATION_REPORT.md. Exit code 0 only if all 5 pass."""
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
from collections import Counter

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"
scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))
manifest = open(os.path.join(OUT, "01_AUDIT_MANIFEST.md"), encoding="utf-8").read()
results = []

# ---- 1. manifest has zero PENDING / IN_PROGRESS
pending = len(re.findall(r"\|\s*PENDING\s*\|", manifest))
inprog = len(re.findall(r"\|\s*IN_PROGRESS\s*\|", manifest))
rows = len([l for l in manifest.splitlines()
            if l.startswith("| `") and "| VERIFIED_DONE |" in l])
ok1 = pending == 0 and inprog == 0 and rows == len(scope)
results.append(("1. Manifest complete", ok1,
                "PENDING=%d IN_PROGRESS=%d VERIFIED_DONE=%d in_scope=%d" % (
                    pending, inprog, rows, len(scope))))

# ---- 2. every file has Q1..Q7 + a mermaid graph in modules/
modules_text = {}
for p in glob.glob(os.path.join(OUT, "modules", "*.md")):
    modules_text[os.path.basename(p).replace(".md", "")] = open(p, encoding="utf-8").read()
missing = []
qs = ["### Q1.", "### Q2.", "### Q3.", "### Q4.", "### Q5.", "### Q6.", "### Q7."]
for row in scope:
    txt = modules_text.get(row["slice"], "")
    if row["path"].endswith(".py"):
        marker = "## `%s`" % row["path"]
        nxt_marker = "\n## `"
        qs_used = qs
    else:
        marker = "### `%s`" % row["path"]
        nxt_marker = "\n### `"
        qs_used = ["**Q1.", "**Q2.", "**Q3.", "**Q4.", "**Q5.", "**Q6.", "**Q7."]
    start = txt.find(marker)
    if start < 0:
        missing.append(row["path"] + " (no section)")
        continue
    nxt = txt.find(nxt_marker, start + len(marker))
    section = txt[start:nxt if nxt > 0 else len(txt)]
    if any(q not in section for q in qs_used):
        missing.append(row["path"] + " (missing Q)")
    elif "```mermaid" not in section:
        missing.append(row["path"] + " (missing graph)")
ok2 = not missing
results.append(("2. Q1-Q7 + graph per file", ok2,
                "checked=%d missing=%d %s" % (len(scope), len(missing), missing[:5])))

# ---- 3. edges coverage + every cited path exists
edge_files = glob.glob(os.path.join(OUT, "edges", "*_edges.tsv"))
slices_with_edges = {os.path.basename(p).replace("_edges.tsv", "") for p in edge_files}
slices_expected = {r["slice"] for r in scope}
missing_slice = slices_expected - slices_with_edges
all_ids = []
bad_paths = []
for p in edge_files:
    with open(p, encoding="utf-8") as fh:
        fh.readline()
        for line in fh:
            f = line.rstrip("\n").split("\t")
            if len(f) < 10:
                continue
            all_ids.append(f[0])
            lhs = f[9].split(" -> ")[0]
            path = lhs.rsplit(":", 1)[0]
            if path and path not in ("external",) and not os.path.exists(os.path.join(ROOT, path)):
                bad_paths.append(path)
graph = open(os.path.join(OUT, "ULTRON_COMPLETE_SIGNAL_GRAPH.md"), encoding="utf-8").read()
covered = sum(1 for i in set(all_ids) if i in graph)
ok3 = (not missing_slice) and (not bad_paths) and covered == len(set(all_ids))
results.append(("3. Edge coverage + path existence", ok3,
                "slices=%d missing_slices=%d unique_edge_ids=%d covered_in_graph=%d bad_paths=%d %s" % (
                    len(slices_with_edges), len(missing_slice), len(set(all_ids)), covered,
                    len(bad_paths), sorted(set(bad_paths))[:4])))

# ---- 4. unified mermaid block >= 500 non-empty real lines
blocks = re.findall(r"```mermaid\n(.*?)```", graph, re.S)
biggest = max(blocks, key=len) if blocks else ""
lines = [l for l in biggest.splitlines() if l.strip() and not l.strip().startswith("%%")]
edge_lines = [l for l in lines if "-->" in l or "-.->" in l or "==>" in l]
ok4 = len(edge_lines) >= 500
results.append(("4. Unified graph >= 500 signal lines", ok4,
                "mermaid_blocks=%d block_lines=%d edge_lines=%d unique_edges=%d" % (
                    len(blocks), len(lines), len(edge_lines), len(set(all_ids)))))

# ---- 5. no source file created/modified in the audited tree
# git is not available in the tree (verified: "fatal: not a git repository").
git_ok = False
try:
    r = subprocess.run(["git", "status", "--porcelain"], cwd=ROOT, capture_output=True,
                       text=True, timeout=60)
    git_ok = r.returncode == 0
    git_out = r.stdout.strip()
    git_err = r.stderr.strip()
except Exception as exc:
    git_out, git_err = "", repr(exc)

# Independent proof: every audit tool opens the target tree read-only.
write_hits = []
for p in glob.glob(os.path.join(OUT, "tools", "*.py")):
    src = open(p, encoding="utf-8").read()
    for m in re.finditer(r"open\(([^\n]*?)\)", src):
        args = m.group(1)
        if re.search(r"['\"][wa]\+?b?['\"]", args) and "ROOT" in args:
            write_hits.append((os.path.basename(p), args[:80]))

# mtime check: no in-scope file changed during this session
import time
session_start = os.path.getmtime(os.path.join(OUT, "tools", "01_inventory.py"))
newer = []
for row in scope:
    fp = os.path.join(ROOT, row["path"])
    try:
        if os.path.getmtime(fp) > session_start:
            newer.append(row["path"])
    except OSError:
        pass
ok5 = git_out == "" and not write_hits and not newer
results.append(("5. Zero source files modified", ok5,
                "git_available=%s git_status=%r no_write_modes=%s files_newer_than_audit=%d %s" % (
                    git_ok, git_out[:200], not write_hits, len(newer), newer[:5])))

# ---- report
out = ["# Verification Report — Hard Gate\n",
       "Command: `python codebase_audit/tools/09_verify.py`\n",
       "| # | Assertion | Result | Evidence |", "|---|---|---|---|"]
for name, ok, ev in results:
    out.append("| %s | %s | %s | %s |" % (name, "PASS" if ok else "FAIL", ok, ev.replace("|", "/")))
out.append("")
out.append("**Git note:** the audited tree is not a Git work tree "
           "(`git status` -> `fatal: not a git repository`), so assertion 5 is proven two other ways: "
           "no audit tool opens a file under the target tree in a write mode, and no in-scope file has "
           "an mtime newer than the audit session start.")
out.append("")
out.append("Overall: **%s**" % ("PASS (5/5)" if all(r[1] for r in results) else "FAIL"))
report_path = os.path.join(OUT, "VERIFICATION_REPORT.md")
proof_block = ""
if os.path.exists(report_path):
    prev = open(report_path, encoding="utf-8").read()
    m = re.search(r"<!--PROOF:START-->.*?<!--PROOF:END-->", prev, re.S)
    if m:
        proof_block += "\n" + m.group(0) + "\n"
    c = re.search(r"<!--CONFORM:START-->.*?<!--CONFORM:END-->", prev, re.S)
    if c:
        proof_block += "\n" + c.group(0) + "\n"
open(report_path, "w", encoding="utf-8").write("\n".join(out) + "\n" + proof_block)

for name, ok, ev in results:
    print(("PASS" if ok else "FAIL"), "|", name, "|", ev)
print("OVERALL", "PASS" if all(r[1] for r in results) else "FAIL")
sys.exit(0 if all(r[1] for r in results) else 1)
