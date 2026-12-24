"""PHASE 0 inventory: enumerate every in-scope file with line count and byte size.

Read-only against the target codebase. Writes only into E:/ULTRON/codebase_audit/.
"""
import json
import os

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"

# Directories excluded per the audit spec (matched as path segments).
EXCLUDE_SEGS = {
    ".venv", "node_modules", "__pycache__", ".pytest_cache", "build",
    "sandbox_py", "do not read this ui hai sb", "weights", "frontend",
    "transparent ui", "ultron_2050_cosmic_ui", ".git", "dist", ".config",
}
EXCLUDE_EXT = {
    ".pyc", ".pyo", ".so", ".dll", ".exe", ".pyd", ".obj", ".lib", ".o",
    ".png", ".jpg", ".jpeg", ".gif", ".ico", ".svg", ".webp", ".mp3", ".wav",
    ".mp4", ".log", ".db", ".sqlite", ".sqlite3", ".bin", ".zip", ".tar",
    ".gz", ".7z", ".onnx", ".pt", ".pth", ".pkl", ".npy", ".npz", ".whl",
    ".ttf", ".woff", ".woff2", ".css", ".map", ".tsv", ".csv", ".xlsx",
    ".docx", ".pdf", ".md", ".txt", ".ipynb", ".wasm", ".msi", ".zip",
}

# Files explicitly required by the spec even if the extension filter is broad.
CODE_EXT = {".py", ".cpp", ".h", ".hpp", ".cc", ".yaml", ".yml", ".json"}


def is_excluded(rel_parts):
    for part in rel_parts[:-1]:
        low = part.lower()
        if low in EXCLUDE_SEGS:
            return True
    return False


def main():
    rows = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = sorted(
            d for d in dirnames if d.lower() not in EXCLUDE_SEGS and not d.startswith(".venv")
        )
        for name in sorted(filenames):
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, ROOT).replace("\\", "/")
            parts = rel.split("/")
            if is_excluded(parts):
                continue
            ext = os.path.splitext(name)[1].lower()
            if ext not in CODE_EXT:
                continue
            if "weights" in rel.lower():
                continue
            try:
                with open(full, "rb") as fh:
                    data = fh.read()
                lines = data.count(b"\n") + (1 if data and not data.endswith(b"\n") else 0)
                size = len(data)
            except OSError as exc:  # unreadable file -> still recorded
                lines, size = -1, -1
                print("UNREADABLE", rel, exc)
            rows.append({"path": rel, "lines": lines, "bytes": size, "ext": ext})

    rows.sort(key=lambda r: r["path"])
    os.makedirs(os.path.join(OUT, "tools"), exist_ok=True)
    with open(os.path.join(OUT, "tools", "inventory.json"), "w", encoding="utf-8") as fh:
        json.dump(rows, fh, indent=1)

    total_lines = sum(r["lines"] for r in rows if r["lines"] > 0)
    print("FILES", len(rows))
    print("TOTAL_LINES", total_lines)
    print("TOTAL_BYTES", sum(r["bytes"] for r in rows if r["bytes"] > 0))
    from collections import Counter
    print("BY_EXT", Counter(r["ext"] for r in rows).most_common())
    print("BY_TOPDIR", Counter(r["path"].split("/")[0] if "/" in r["path"] else "<root>"
                                for r in rows).most_common())


if __name__ == "__main__":
    main()
