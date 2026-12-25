"""Zero-dependency Rust-aware repository verifier for E:\\ULTRON.

Checks live Cargo.lock package counts, `#![no_std]`, `#![forbid(unsafe_code)]`,
`unsafe` isolation outside `win32_bridge/`, HTTP route inventory, canonical docs,
and tracked secret/binary hygiene.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(r"E:\ULTRON")

EXPECTED_LOCKS = {
    "Cargo.lock": 4,
    "connector/Cargo.lock": 2,
    "organs/Cargo.lock": 7,
    "win32_bridge/Cargo.lock": 23,
}

FORBID_UNSAFE_ROOTS = [
    "crates/ultron-contracts/src/lib.rs",
    "crates/ultron-core/src/lib.rs",
    "crates/ultron-store/src/lib.rs",
    "crates/ultron-runtime/src/lib.rs",
    "crates/ultron-runtime/src/main.rs",
    "crates/ultron-runtime/src/bin/ultron_ctl.rs",
    "connector/src/lib.rs",
    "organs/common/src/lib.rs",
    "organs/ear/src/lib.rs",
    "organs/eye/src/lib.rs",
    "organs/mouth/src/lib.rs",
    "organs/manipulator/src/lib.rs",
]

NO_STD_ROOTS = [
    "crates/ultron-contracts/src/lib.rs",
    "crates/ultron-core/src/lib.rs",
]


def count_lock_packages(path: Path) -> int:
    text = path.read_text(encoding="utf-8")
    return len(re.findall(r"(?m)^\[\[package\]\]\s*$", text))


def has_code_attr(path: Path, attr: str) -> bool:
    for line in path.read_text(encoding="utf-8").splitlines():
        s = line.strip()
        if s.startswith("//"):
            continue
        if s == attr:
            return True
    return False


def main() -> int:
    failures: list[str] = []
    report: dict[str, object] = {}

    locks = {}
    for rel, expected in EXPECTED_LOCKS.items():
        actual = count_lock_packages(ROOT / rel)
        locks[rel] = {"expected": expected, "actual": actual}
        if actual != expected:
            failures.append(f"{rel}: expected {expected} packages, got {actual}")
    report["cargo_locks"] = locks

    no_std_ok = {rel: has_code_attr(ROOT / rel, "#![no_std]") for rel in NO_STD_ROOTS}
    for rel, ok in no_std_ok.items():
        if not ok:
            failures.append(f"{rel}: missing #![no_std]")
    report["no_std"] = no_std_ok

    forbid_ok = {rel: has_code_attr(ROOT / rel, "#![forbid(unsafe_code)]") for rel in FORBID_UNSAFE_ROOTS}
    for rel, ok in forbid_ok.items():
        if not ok:
            failures.append(f"{rel}: missing #![forbid(unsafe_code)]")
    report["forbid_unsafe_count"] = sum(1 for v in forbid_ok.values() if v)

    unsafe_re = re.compile(r"\bunsafe\s*(\{|fn\b|impl\b|trait\b|extern\b)")
    unsafe_hits = []
    for base in ("crates", "connector/src", "organs"):
        for p in (ROOT / base).rglob("*.rs"):
            if "target" in p.parts:
                continue
            for idx, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
                s = line.strip()
                if s.startswith("//") or "forbid(unsafe_code)" in s:
                    continue
                if unsafe_re.search(line):
                    unsafe_hits.append(f"{p.relative_to(ROOT)}:{idx}")
    if unsafe_hits:
        failures.append(f"unsafe outside win32_bridge: {unsafe_hits}")
    report["unsafe_outside_win32"] = unsafe_hits

    docs = sorted(p.name for p in (ROOT / "docs").glob("0*.md"))
    report["canonical_docs_count"] = len(docs)
    if len(docs) != 8:
        failures.append(f"expected 8 canonical docs/0*.md, got {len(docs)}")

    rt_lib = (ROOT / "crates/ultron-runtime/src/lib.rs").read_text(encoding="utf-8")
    route_hits = re.findall(r'\("(?:GET|POST|DELETE|PUT)",\s*"/[^"]*"\)', rt_lib)
    report["http_route_literals"] = len(route_hits)

    tracked = subprocess.check_output(["git", "-C", str(ROOT), "ls-files"], text=True).splitlines()
    forbidden_tracked = [
        f for f in tracked
        if re.search(r"(^|/)(\.env|target/|models/|__pycache__/)|\.pem$|\.key$|\.pt$|\.onnx$", f)
    ]
    if forbidden_tracked:
        failures.append(f"forbidden tracked files: {forbidden_tracked[:10]}")
    report["tracked_files_count"] = len(tracked)
    report["forbidden_tracked"] = forbidden_tracked

    report["failures"] = failures
    report["ok"] = not failures
    print(json.dumps(report, indent=2))
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
