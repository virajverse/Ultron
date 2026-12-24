"""PHASE 0 scope + slice assignment.

Scope is taken ONLY from CODEBASE_AUDIT_SYSTEM_PROMPT.md:
  1. named root entrypoints (+ root test_*.py for call-graph context only)
  2. models/**            3. interfaces/**      4. systems/** (brain_builder.py + 20 subpackages)
  5. Runtime/**           6. Connector/**
  + core config .yaml/.json (root config/ and Connector/Runtime config files)
  + observatory/** (named in Phase-2 strata SG_COGNITION)

Everything else (scratch/, MASTER_DYNAMIC_VALIDATION/, forensic_tests/,
dev_chat_console/, ultron voice/, and the explicit exclusion list) is out of scope.
"""
import json
import os

OUT = r"E:\ULTRON\codebase_audit"
inv = json.load(open(os.path.join(OUT, "tools", "inventory.json"), encoding="utf-8"))

ROOT_ENTRY = {
    "brain.py", "mind.py", "self.py", "boot_manager.py", "run_ultron.py",
    "wake_brain_v3.py", "cli_chat.py", "ultron_cli.py", "run_recon.py",
    "debug_goal.py", "restore_db.py",
}

SYSTEM_PAIRS = [
    ("s04_systems_attention_causal_common", {"attention", "causal_reasoning", "common"}),
    ("s05_systems_decision_emotion", {"decision", "emotion"}),
    ("s06_systems_executive", {"executive"}),
    ("s07_systems_goal_identity", {"goal", "identity"}),
    ("s08_systems_language_learning", {"language", "learning"}),
    ("s09_systems_long_term_memory_maintenance", {"long_term_memory", "maintenance"}),
    ("s10_systems_metacognition_perception", {"metacognition", "perception"}),
    ("s11_systems_prediction_primitives", {"prediction", "primitives"}),
    ("s12_systems_self_modification_value", {"self_modification", "value"}),
    ("s13_systems_working_memory_world_model", {"working_memory", "world_model"}),
]

RUNTIME_ORGANS = {"eye", "ear", "mouth", "manipulator", "organs", "core", "cpp"}
RUNTIME_CORE = {"api.py", "lifecycle", "lifecycle.py", "runtime", "__init__.py"}
RUNTIME_SERVICES = {"services", "verification", "supervisor", "supervisors", "telemetry", "bus"}


def assign(rel):
    parts = rel.split("/")
    top = parts[0]
    if top.startswith(("scratch", "MASTER_DYNAMIC_VALIDATION", "forensic_tests",
                       "dev_chat_console", "ultron voice", "frontend", "build",
                       "transparent ui", "ultron_2050_cosmic_ui")):
        return None
    if rel in ROOT_ENTRY or (len(parts) == 1 and rel in ROOT_ENTRY):
        return "s00_root_entrypoints"
    if len(parts) == 1 and rel.startswith("test_") and rel.endswith(".py"):
        return "s00_root_entrypoints_calldag"
    if top == "models":
        return "s01_models"
    if top == "interfaces":
        return "s02_interfaces"
    if top == "systems":
        if len(parts) == 2:  # systems/brain_builder.py etc.
            return "s03_brain_builder"
        sub = parts[1]
        if sub == "brain_builder" or sub == "__init__.py":
            return "s03_brain_builder"
        for name, members in SYSTEM_PAIRS:
            if sub in members:
                return name
        return "s03_brain_builder"
    if top == "Runtime":
        if len(parts) == 2 and parts[1].endswith(".py"):
            return "s14_runtime_core"
        sub = parts[1] if len(parts) > 1 else ""
        if sub in RUNTIME_ORGANS or sub.endswith(".cpp") or sub.endswith(".h"):
            return "s15_runtime_organs"
        if sub in RUNTIME_SERVICES:
            return "s16_runtime_services_supervisors"
        if sub in RUNTIME_CORE:
            return "s14_runtime_core"
        return "s16_runtime_services_supervisors"
    if top == "Connector":
        if len(parts) == 2:
            return "s17_connector_core"
        sub = parts[1].lower()
        if sub in {"body", "bodies", "devices", "device_managers", "buses", "bus",
                   "capability", "capabilities", "bridge", "bridges", "windows",
                   "sandbox", "android", "managers"}:
            return "s18_connector_body_adapters"
        if sub in {"adapters", "actuators", "sensors", "drivers"}:
            return "s18_connector_body_adapters"
        return "s18_connector_body_adapters"
    if top == "config":
        return "s19_config_observatory"
    if top == "observatory":
        return "s19_config_observatory"
    if len(parts) == 1 and rel.endswith((".yaml", ".yml", ".json")):
        return "s19_config_observatory"
    return None


scoped, dropped = [], []
for row in inv:
    s = assign(row["path"])
    if s:
        row["slice"] = s
        scoped.append(row)
    else:
        dropped.append(row)

from collections import defaultdict
by = defaultdict(list)
for r in scoped:
    by[r["slice"]].append(r)

print("IN_SCOPE_FILES", len(scoped), "IN_SCOPE_LINES", sum(r["lines"] for r in scoped))
print("OUT_OF_SCOPE_FILES", len(dropped))
print()
for s in sorted(by):
    rows = by[s]
    print(f"{s:45s} files={len(rows):4d} lines={sum(r['lines'] for r in rows):7d}")
print()
print("TOP 40 LARGEST IN SCOPE:")
for r in sorted(scoped, key=lambda x: -x["lines"])[:40]:
    print(f"  {r['lines']:6d}  {r['path']}")

json.dump(scoped, open(os.path.join(OUT, "tools", "scope.json"), "w", encoding="utf-8"), indent=1)
