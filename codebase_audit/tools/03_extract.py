"""PHASE 1 extractor: read every in-scope file, extract real symbols, wires,
channels and defects with exact line numbers. Writes facts/<slice>.json.
Read-only against the audited codebase."""
import ast
import json
import os
import re
from collections import Counter, defaultdict

ROOT = r"e:\Taliyo Tech\VirajVerse\Brain_Mind"
OUT = r"E:\ULTRON\codebase_audit"

scope = json.load(open(os.path.join(OUT, "tools", "scope.json"), encoding="utf-8"))

# ---------------------------------------------------------------- module index
mod_index = {}          # dotted module -> rel path
stem_index = defaultdict(list)   # last component -> rel paths
for row in scope:
    rel = row["path"]
    if not rel.endswith(".py"):
        continue
    mod = rel[:-3].replace("/", ".")
    mod_index[mod] = rel
    stem_index[rel[:-3].split("/")[-1]].append(rel)
    # also index package-relative short forms (e.g. systems.executive.executive)
for row in scope:
    rel = row["path"]


func_at = {}
class_at = {}


def resolve_module(mod, level, cur_rel):
    if level and level > 0:
        base = cur_rel.split("/")[:-1]
        if level > 1:
            base = base[: len(base) - (level - 1)]
        parts = [p for p in mod.split(".") if p] if mod else []
        cand = ".".join(base + parts)
        return mod_index.get(cand)
    if mod in mod_index:
        return mod_index[mod]
    # prefix match: from systems.executive import executive
    for k, v in mod_index.items():
        if k.endswith("." + mod):
            return v
    if "." not in mod and len(stem_index.get(mod, [])) == 1:
        return stem_index[mod][0]
    return None


# ------------------------------------------------------------ first pass: defs
class_defs = {}                 # (class, method) -> list of (rel, line, end, kind)
all_methods = defaultdict(list)
all_funcs = defaultdict(list)   # func name -> [(rel, line, end)]
class_files = defaultdict(set)
traits = {}                     # rel -> dict

for row in scope:
    rel = row["path"]
    if not rel.endswith(".py"):
        continue
    try:
        src = open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace").read()
        tree = ast.parse(src)
    except SyntaxError as exc:
        traits[rel] = {"parse_error": str(exc)}
        continue
    mod_doc = ast.get_docstring(tree) or ""
    imports = []
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom):
            tgt = resolve_module(node.module or "", node.level, rel)
            for a in node.names:
                sub = mod_index.get((node.module or "") + "." + a.name) if node.module else None
                imports.append({"name": a.asname or a.name, "orig": a.name,
                                "module": node.module or "", "rel": sub or tgt or "",
                                "is_module": bool(sub), "line": node.lineno})
        elif isinstance(node, ast.Import):
            for a in node.names:
                tgt = mod_index.get(a.name)
                imports.append({"name": a.asname or a.name, "orig": a.name,
                                "module": a.name, "rel": tgt or "",
                                "is_module": bool(tgt), "line": node.lineno})
    classes = []
    for node in tree.body:
        if isinstance(node, ast.ClassDef):
            meths = []
            for m in node.body:
                if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    args = [a.arg for a in m.args.args if a.arg != "self"]
                    decorated = {ast.unparse(d).split("(")[0] for d in m.decorator_list}
                    meths.append({"name": m.name, "line": m.lineno,
                                  "end": getattr(m, "end_lineno", m.lineno),
                                  "abstract": bool(decorated & {"abstractmethod",
                                                               "abc.abstractmethod"}),
                                  "args": args, "async": isinstance(m, ast.AsyncFunctionDef),
                                  "doc": (ast.get_docstring(m) or "")[:400]})
                    all_methods[m.name].append((rel, node.name, m.lineno,
                                                getattr(m, "end_lineno", m.lineno)))
                    class_defs[(node.name, m.name)] = (rel, m.lineno)
            attrs = {}
            for m in node.body:
                if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    for sub in ast.walk(m):
                        if isinstance(sub, (ast.Assign, ast.AnnAssign)):
                            tg = sub.targets if isinstance(sub, ast.Assign) else [sub.target]
                            for t in tg:
                                if isinstance(t, ast.Attribute) and \
                                        isinstance(t.value, ast.Name) and \
                                        t.value.id == "self":
                                    attrs.setdefault(t.attr, sub.lineno)
            abstract_bases = any("ABC" in ast.unparse(b) or "Protocol" in ast.unparse(b)
                                 for b in node.bases)
            classes.append({"name": node.name, "line": node.lineno,
                            "end": getattr(node, "end_lineno", node.lineno),
                            "abstract": abstract_bases,
                            "attrs": sorted(attrs.items(), key=lambda kv: kv[1]),
                            "bases": [ast.unparse(b) for b in node.bases],
                            "doc": (ast.get_docstring(node) or "")[:600],
                            "methods": meths})
            class_files[node.name].add(rel)
    funcs = []
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            funcs.append({"name": node.name, "line": node.lineno,
                          "end": getattr(node, "end_lineno", node.lineno),
                          "args": [a.arg for a in node.args.args],
                          "async": isinstance(node, ast.AsyncFunctionDef),
                          "doc": (ast.get_docstring(node) or "")[:400]})
            all_funcs[node.name].append((rel, node.lineno,
                                         getattr(node, "end_lineno", node.lineno)))
    traits[rel] = {
        "doc": mod_doc[:800], "imports": imports, "classes": classes,
        "funcs": funcs, "lines": row["lines"], "bytes": row["bytes"],
    }

for _rel, _info in traits.items():
    if _info.get("parse_error"):
        continue
    for _f in _info.get("funcs", []):
        func_at[(_rel, _f["name"])] = _f["name"]
    for _c in _info.get("classes", []):
        class_at[(_rel, _c["name"])] = _c["name"]
print("INDEX func_at", len(func_at), "class_at", len(class_at))

json.dump({k: {"doc": v["doc"], "classes": len(v["classes"]),
               "funcs": len(v["funcs"])} for k, v in traits.items()},
          open(os.path.join(OUT, "tools", "defs_preview.json"), "w", encoding="utf-8"), indent=1)

# ------------------------------------------------------- second pass: edges
TRANSPORT = {
    "publish": "EVENT_BUS_PUBLISH", "emit": "EVENT_BUS_PUBLISH",
    "subscribe": "EVENT_BUS_SUBSCRIBE", "unsubscribe": "EVENT_BUS_UNSUBSCRIBE",
    "put": "QUEUE_PUT", "put_nowait": "QUEUE_PUT", "get": "QUEUE_GET",
    "get_nowait": "QUEUE_GET", "task_done": "QUEUE_ACK",
    "send": "IPC_SEND", "recv": "IPC_RECV", "sendall": "IPC_SEND",
    "execute": "DB_EXECUTE", "executemany": "DB_EXECUTE",
    "commit": "DB_COMMIT", "fetchone": "DB_READ", "fetchall": "DB_READ",
    "start": "THREAD_START", "acquire": "LOCK_ACQUIRE", "release": "LOCK_RELEASE",
    "write": "FILE_IO", "read": "FILE_IO", "dump": "FILE_IO", "load": "FILE_IO",
}

FIND_PATTERNS = [
    ("HARDCODED_WIN_PATH", re.compile(r"""["'][A-Za-z]:[\\/]""")),
    ("HARDCODED_LANG", re.compile(r"['\"](english|hindi|urdu|spanish|french|japanese)['\"]", re.I)),
    ("STUB_MARKER", re.compile(r"\b(TODO|FIXME|XXX|placeholder|not implemented|stub)\b", re.I)),
    ("RANDOM_SYNTHETIC", re.compile(r"\b(random\.|np\.random|numpy\.random)")),
    ("SLEEP", re.compile(r"\btime\.sleep\(|\basyncio\.sleep\(")),
    ("WHILE_TRUE", re.compile(r"^\s*while\s+True\s*:")),
    ("SHELL_TRUE", re.compile(r"shell\s*=\s*True")),
    ("DEFAULT_ZERO", re.compile(r"\bor\s+0\.0\b|\.get\([^)]*,\s*0\.0\s*\)")),
    ("UNKNOWN_COERCION", re.compile(r"""if\s+\w+\s+is\s+None\s*:\s*\w+\s*=\s*0(\.0)?\b""")),
    ("SQLITE_HANDLE", re.compile(r"sqlite3\.connect\(|\.db['\"]|\.sqlite")),
    ("GLOBAL_MUTABLE", re.compile(r"^[A-Z_]+\s*=\s*[\[{]")),
    ("PRINT_DEBUG", re.compile(r"^\s*print\(")),
    ("EXCEPT_PASS_TEXT", re.compile(r"except[^:]*:\s*pass\b")),
    ("HARDCODED_PORT", re.compile(r"127\.0\.0\.1:\d+|localhost:\d+|port\s*=\s*\d{4,5}")),
    ("MODEL_WEIGHTS", re.compile(r"\.pt['\"]|\.onnx|models/weights|transformers|torch\.load", re.I)),
]

facts = {}
edges = []
edge_seq = [0]


def next_edge_id():
    edge_seq[0] += 1
    return "E%05d" % edge_seq[0]


def layer_of(rel):
    top = rel.split("/")[0]
    return {
        "models": "MODELS", "interfaces": "INTERFACES", "systems": "SYSTEMS",
        "Runtime": "RUNTIME", "Connector": "CONNECTOR", "config": "CONFIG",
        "observatory": "OBSERVATORY",
    }.get(top, "ROOT")


def short_layer(l):
    return {
        "ROOT": "SG_ROOT_BOOT", "MODELS": "SG_CONTRACTS", "INTERFACES": "SG_CONTRACTS",
        "SYSTEMS": "SG_COGNITION", "RUNTIME": "SG_RUNTIME",
        "CONNECTOR": "SG_CONNECTOR", "CONFIG": "SG_CONTRACTS",
        "OBSERVATORY": "SG_COGNITION",
    }.get(l, "SG_COGNITION")


def layer_for_node(rel):
    if rel.startswith("systems/executive"):
        return "SG_EXEC"
    if any(rel.startswith("systems/" + m) for m in (
            "world_model", "working_memory", "long_term_memory",
            "causal_reasoning", "identity")):
        return "SG_MEMORY_STORES"
    return short_layer(layer_of(rel))


SQL_WRITE = re.compile(r"^\s*(INSERT|UPDATE|DELETE|CREATE|DROP|ALTER|REPLACE)", re.I)
SQL_READ = re.compile(r"^\s*(SELECT|PRAGMA)", re.I)


class Analyzer(ast.NodeVisitor):
    def __init__(self, rel, src, imports, parsed):
        self.rel = rel
        self.src = src
        self.lines = src.splitlines()
        self.imports = imports
        self.import_map = {i["name"]: i for i in imports}
        self.parsed = parsed
        self.findings = []
        self.file_edges = []
        self.class_attr_types = defaultdict(dict)
        self.owner = None
        self.func = None
        self.func_stack = []

    # ---- helpers
    def add(self, kind, line, text=""):
        self.findings.append({"kind": kind, "line": line, "text": text[:160]})

    def emit(self, src_node, tgt_rel, tgt_node, signal, transport, line,
             payload="", status="LIVE_WIRED", note=""):
        src_node = src_node or "<module>"
        payload = payload or self.payload_hint(tgt_rel, tgt_node)
        payload = str(payload).replace("\n", " ").replace("\r", " ").replace("\t", " ")
        e = {
            "edge_id": next_edge_id(),
            "source_layer": layer_for_node(self.rel),
            "source_node": src_node,
            "target_layer": layer_for_node(tgt_rel) if tgt_rel else "EXTERNAL",
            "target_node": tgt_node,
            "signal_name": signal,
            "payload_or_schema": payload,
            "transport_type": transport,
            "wire_status": status,
            "provenance": "%s:%d -> %s:%s" % (self.rel, line, tgt_rel or "external",
                                              tgt_node),
            "note": note,
        }
        self.file_edges.append(e)

    def payload_hint(self, tgt_rel, tgt_node):
        # real parameter names of the target when resolvable
        if not tgt_rel:
            return "-"
        try:
            info = traits.get(tgt_rel) or {}
        except Exception:
            return "-"
        for c in info.get("classes", []):
            for m in c["methods"]:
                if "%s.%s" % (c["name"], m["name"]) == tgt_node:
                    return ",".join(m["args"]) or "void"
        for f in info.get("funcs", []):
            if f["name"] == tgt_node:
                return ",".join(f["args"]) or "void"
        return "-"

    def owner_type(self, recv):
        """Resolve a receiver expression to an in-scope class name."""
        if recv is None:
            return None
        if isinstance(recv, ast.Name):
            if recv.id in ("self", "cls") and self.owner:
                return self.owner
            if recv.id in self.import_map:
                im = self.import_map[recv.id]
                if im.get("is_module"):
                    return "module:" + im["rel"]
                return im["orig"]
            t = self.local_types.get(recv.id)
            return t
        if isinstance(recv, ast.Attribute):
            if isinstance(recv.value, ast.Name) and recv.value.id in ("self", "cls") \
                    and self.owner:
                return self.class_attr_types.get(self.owner, {}).get(recv.attr)
            base = self.owner_type(recv.value)
            if base:
                return self.class_attr_types.get(base, {}).get(recv.attr)
        if isinstance(recv, ast.Call):
            f = recv.func
            if isinstance(f, ast.Name):
                return self.import_map.get(f.id, {}).get("orig", f.id)
            if isinstance(f, ast.Attribute):
                return f.attr
        return None

    def is_guarded(self, node):
        return None

    def _chan(self, recv, words):
        if recv is None:
            return False
        try:
            s = ast.unparse(recv).lower()
        except Exception:
            return False
        return any(w in s for w in words)

    # ---- traversal
    def visit_Module(self, node):
        for i, ln in enumerate(self.lines, start=1):
            for kind, rx in FIND_PATTERNS:
                if rx.search(ln):
                    self.add(kind, i, ln.strip())
        self.generic_visit(node)

    def visit_ClassDef(self, node):
        prev = self.owner
        self.owner = node.name
        for m in node.body:
            if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)):
                # self.x = ImportedClass(...) or annotated assignment
                for sub in ast.walk(m):
                    if isinstance(sub, ast.Assign) and len(sub.targets) == 1:
                        t = sub.targets[0]
                        if isinstance(t, ast.Attribute) and isinstance(t.value, ast.Name) \
                                and t.value.id == "self":
                            if isinstance(sub.value, ast.Call) and isinstance(sub.value.func, ast.Name):
                                self.class_attr_types[node.name][t.attr] = \
                                    self.import_map.get(sub.value.func.id, {}).get("orig", sub.value.func.id)
                            elif isinstance(sub.value, ast.Name):
                                t2 = self.local_types.get(sub.value.id)
                                if t2:
                                    self.class_attr_types[node.name][t.attr] = t2
                    if isinstance(sub, ast.AnnAssign) and isinstance(sub.target, ast.Attribute):
                        if isinstance(sub.target.value, ast.Name) and sub.target.value.id == "self":
                            try:
                                self.class_attr_types[node.name][sub.target.attr] = ast.unparse(sub.annotation)
                            except Exception:
                                pass
                for a in m.args.args:
                    if a.annotation is not None:
                        try:
                            self.class_attr_types[node.name].setdefault(a.arg, ast.unparse(a.annotation))
                        except Exception:
                            pass
        self.generic_visit(node)
        self.owner = prev

    def visit_FunctionDef(self, node):
        self._func(node)

    def visit_AsyncFunctionDef(self, node):
        self._func(node)

    def _func(self, node):
        prev_func, prev_local = self.func, getattr(self, "local_types", {})
        self.func = (self.owner + "." + node.name) if self.owner else node.name
        self.local_types = dict(prev_local)
        for a in node.args.args:
            if a.annotation is not None:
                try:
                    ann = ast.unparse(a.annotation)
                    if ann in class_files or "." in ann:
                        self.local_types[a.arg] = ann.split(".")[-1]
                except Exception:
                    pass
        for sub in ast.walk(node):
            if isinstance(sub, ast.Assign) and len(sub.targets) == 1 and \
                    isinstance(sub.targets[0], ast.Name) and isinstance(sub.value, ast.Call):
                f = sub.value.func
                if isinstance(f, ast.Name) and f.id in self.import_map:
                    self.local_types[sub.targets[0].id] = self.import_map[f.id]["orig"]
                elif isinstance(f, ast.Attribute):
                    self.local_types[sub.targets[0].id] = f.attr
        start = node.lineno - 1
        end = getattr(node, "end_lineno", node.lineno)
        body_src = "\n".join(self.lines[start:end])
        for exc in ast.walk(node):
            if isinstance(exc, ast.ExceptHandler):
                if exc.type is None:
                    self.add("BARE_EXCEPT", exc.lineno, body_src.splitlines()[0][:120])
                body = exc.body
                if len(body) == 1 and isinstance(body[0], (ast.Pass, ast.Continue)):
                    self.add("SILENT_EXCEPT_PASS", exc.lineno,
                             "except %s: pass" % (ast.unparse(exc.type) if exc.type else "*"))
                elif body and isinstance(body[-1], ast.Return) and isinstance(body[-1].value, ast.Constant):
                    self.add("SWALLOWED_RETURN_DEFAULT", exc.lineno,
                             "except -> return %r" % (body[-1].value.value,))
                if exc.type is not None and ast.unparse(exc.type) == "Exception":
                    self.add("BROAD_EXCEPT", exc.lineno, "except Exception")
            if isinstance(exc, ast.Raise) and isinstance(exc.exc, ast.Call) and \
                    isinstance(exc.exc.func, ast.Name) and exc.exc.func.id == "NotImplementedError":
                self.add("NOT_IMPLEMENTED", exc.lineno, "raise NotImplementedError")
            if isinstance(exc, ast.While) and isinstance(exc.test, ast.Constant) and exc.test.value is True:
                self.add("WHILE_TRUE_LOOP", exc.lineno, self.func)
        self.generic_visit(node)
        self.func, self.local_types = prev_func, prev_local

    def visit_Call(self, node):
        name, recv = None, None
        f = node.func
        if isinstance(f, ast.Attribute):
            name, recv = f.attr, f.value
        elif isinstance(f, ast.Name):
            name, recv = f.id, None
        if name is None:
            return
        line = node.lineno
        guarded = self._guarded(node)
        literal = node.args[0].value if node.args and isinstance(node.args[0], ast.Constant) \
            and isinstance(node.args[0].value, str) else None

        QUEUEISH = ("queue", "q_in", "q_out", "inbox", "outbox", "buffer",
                    "ring", "channel", "_q", "work_q", "event_q")
        WSISH = ("ws", "websocket", "socket", "sock", "conn", "client", "pipe", "transport")
        DBISH = ("cursor", "cur", "conn", "db", "sqlite")

        # 1) special transport channels (receiver-typed, not name-only)
        if name in ("publish", "emit") and literal:
            self.emit(self.func, "Connector/connector_event_bus.py", "EventBus.publish",
                      literal, "EVENT_BUS_PUBLISH", line,
                      payload="event=%s" % literal,
                      status="LIVE_WIRED")
            self.event_pubs.append((literal, line, self.func))
        elif name in ("subscribe", "on") and literal:
            self.event_subs.append((literal, line, self.func))
        elif name == "connect" and isinstance(recv, ast.Name) and recv.id == "sqlite3":
            db = literal or "?"
            self.emit(self.func, "", "sqlite3.connect", "db_connect", "DB_CONNECT", line,
                      payload="db_path=%s" % db, status="LIVE_WIRED")
        elif name == "execute" and node.args:
            sql = literal or ""
            if sql:
                up = sql.strip().upper()
                if SQL_WRITE.match(sql):
                    self.emit(self.func, "", "sqlite3.Cursor.execute", "SQL_WRITE",
                              "DB_WRITE", line, payload="sql=%s" % sql.strip()[:60])
                elif SQL_READ.match(sql):
                    self.emit(self.func, "", "sqlite3.Cursor.execute", "SQL_READ",
                              "DB_READ", line, payload="sql=%s" % sql.strip()[:60])
        elif (name in ("put", "put_nowait") and self._chan(recv, QUEUEISH)) or \
                (name in ("get", "get_nowait") and not node.args and self._chan(recv, QUEUEISH)) or \
                (name in ("send", "sendall", "recv") and self._chan(recv, WSISH)) or \
                (name in ("execute", "executemany") and self._chan(recv, DBISH)) or \
                (name == "commit" and self._chan(recv, DBISH)) or \
                (name == "start" and self._chan(recv, ("thread", "worker", "proc"))):
            tgt = self.owner_type(recv)
            if tgt and (tgt, name) in class_defs:
                trel, tline = class_defs[(tgt, name)]
                self.emit(self.func, trel, "%s.%s" % (tgt, name),
                          "%s.%s" % (tgt, name), TRANSPORT[name], line,
                          status="CONDITIONAL" if guarded else "LIVE_WIRED")
            else:
                chan = ("Queue" if name.startswith(("put", "get")) else
                        "socket" if name in ("send", "sendall", "recv") else
                        "sqlite3.Cursor" if name in ("execute", "executemany") else
                        "sqlite3.Connection" if name == "commit" else "Thread")
                self.emit(self.func, "", "%s.%s" % (chan, name), name, TRANSPORT[name],
                          line, payload=literal or "-",
                          status="CONDITIONAL" if guarded else "LIVE_WIRED")

        # 2) class construction -> __init__ wire (prefer the imported module)
        if name in class_files and (recv is None or (isinstance(recv, ast.Name)
                                                     and recv.id in self.import_map)):
            trel = None
            if isinstance(recv, ast.Name):
                im = self.import_map.get(recv.id, {})
                cand = im.get("rel")
                if cand and (cand, name) in class_at:
                    trel = cand
            trel = trel or sorted(class_files[name])[0]
            if (name, "__init__") in class_defs:
                self.emit(self.func, trel, "%s.__init__" % name,
                          "%s.__init__" % name, "CALL", line,
                          payload="construct", status="CONDITIONAL" if guarded else "LIVE_WIRED")

        # 3) regular method / function resolution
        tgt = self.owner_type(recv)
        target = None
        if tgt and tgt.startswith("module:"):
            mrel = tgt[7:]
            if (mrel, name) in func_at:
                target = (mrel, name)
            elif (mrel, name) in class_at:
                target = (mrel, "%s.__init__" % name)
        if tgt and (tgt, name) in class_defs:
            trel, tline = class_defs[(tgt, name)]
            target = (trel, "%s.%s" % (tgt, name))
        elif recv is None:
            if name in self.import_map:
                im = self.import_map[name]
                if im["rel"]:
                    target = (im["rel"], name)
            elif len(all_funcs.get(name, [])) == 1:
                target = (all_funcs[name][0][0], name)
            if target is None and self.owner and (self.owner, name) in class_defs:
                target = (self.rel, "%s.%s" % (self.owner, name))
        if target:
            trel, tnode = target
            status = "CONDITIONAL" if guarded else "LIVE_WIRED"
            if trel == self.rel and tnode == self.func:
                return
            self.emit(self.func, trel, tnode, tnode, "CALL", line, status=status)
        self.generic_visit(node)

    def _guarded(self, node):
        # called with the current node passed via stack in visit wrapper
        return getattr(self, "_guard_depth", 0) > 0

    def visit_If(self, node):
        try:
            t = ast.unparse(node.test).lower()
        except Exception:
            t = ""
        soft = any(k in t for k in ("hasattr", "getattr", "config", "flag", "env",
                                     "capability", "available", "enabled", "if_",
                                     "fallback", "mock", "optional", "mode"))
        if soft:
            self._guard_depth = getattr(self, "_guard_depth", 0) + 1
            self.generic_visit(node)
            self._guard_depth -= 1
        else:
            self.generic_visit(node)

    def visit_Try(self, node):
        self._guard_depth = getattr(self, "_guard_depth", 0) + 1
        self.generic_visit(node)
        self._guard_depth -= 1


def process(rel):
    row = next((r for r in scope if r["path"] == rel), None)
    src = open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace").read()
    try:
        tree = ast.parse(src)
    except SyntaxError as exc:
        return {"path": rel, "slice": row["slice"], "lines": row["lines"],
                "parse_error": str(exc), "findings": [], "edges": []}
    imports = []
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom):
            tgt = resolve_module(node.module or "", node.level, rel)
            for a in node.names:
                sub = mod_index.get((node.module or "") + "." + a.name) if node.module else None
                imports.append({"name": a.asname or a.name, "orig": a.name,
                                "module": node.module or "", "rel": sub or tgt or "",
                                "is_module": bool(sub), "line": node.lineno})
        elif isinstance(node, ast.Import):
            for a in node.names:
                tgt = mod_index.get(a.name)
                imports.append({"name": a.asname or a.name, "orig": a.name,
                                "module": a.name, "rel": tgt or "",
                                "is_module": bool(tgt), "line": node.lineno})
    an = Analyzer(rel, src, imports, tree)
    an.event_pubs, an.event_subs, an.local_types = [], [], {}
    an._guard_depth = 0
    an.visit(tree)
    info = traits.get(rel, {})
    return {
        "path": rel, "slice": row["slice"], "lines": row["lines"], "bytes": row["bytes"],
        "doc": (ast.get_docstring(tree) or "")[:600],
        "classes": info.get("classes", []), "funcs": info.get("funcs", []),
        "imports": imports,
        "findings": an.findings, "edges": an.file_edges,
        "event_pubs": an.event_pubs, "event_subs": an.event_subs,
    }


by_slice = defaultdict(list)
errors = []
for i, row in enumerate(scope):
    rel = row["path"]
    if not rel.endswith(".py"):
        continue
    try:
        f = process(rel)
    except Exception as exc:  # never hide a failure
        errors.append((rel, repr(exc)))
        f = {"path": rel, "slice": row["slice"], "lines": row["lines"],
             "parse_error": repr(exc), "findings": [], "edges": []}
    by_slice[row["slice"]].append(f)
    edges.extend(f["edges"])

os.makedirs(os.path.join(OUT, "facts"), exist_ok=True)
for s, fl in by_slice.items():
    json.dump(fl, open(os.path.join(OUT, "facts", s + ".json"), "w", encoding="utf-8"),
              indent=1)

# event bus cross-check
pub = defaultdict(list)
sub = defaultdict(list)
for f in by_slice and [x for fl in by_slice.values() for x in fl]:
    for name, line, fn in f.get("event_pubs", []):
        pub[name].append((f["path"], line, fn))
    for name, line, fn in f.get("event_subs", []):
        sub[name].append((f["path"], line, fn))
orphan_pubs = {k: v for k, v in pub.items() if k not in sub}
orphan_subs = {k: v for k, v in sub.items() if k not in pub}
json.dump({"pubs": pub, "subs": sub, "orphan_pubs": orphan_pubs,
           "orphan_subs": orphan_subs},
          open(os.path.join(OUT, "tools", "event_bus.json"), "w", encoding="utf-8"), indent=1)

print("FILES_PROCESSED", sum(len(v) for v in by_slice.values()))
print("EDGES", len(edges))
print("ERRORS", len(errors))
for e in errors[:20]:
    print("  ERR", e)
print("EVENT_NAMES published", len(pub), "subscribed", len(sub),
      "orphan_pubs", len(orphan_pubs), "orphan_subs", len(orphan_subs))
print("TRANSPORTS", Counter(e["transport_type"] for e in edges).most_common())
print("STATUS", Counter(e["wire_status"] for e in edges).most_common())
kind = Counter()
for fl in by_slice.values():
    for f in fl:
        for x in f.get("findings", []):
            kind[x["kind"]] += 1
print("FINDINGS", kind.most_common())
