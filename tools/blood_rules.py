#!/usr/bin/env python3
"""blood_rules.py [--advice] [PATH..]: what Blood's own guide asks and `blood lint` does not check.

The guide is https://github.com/anomalyco/blood/tree/dev/skills/blood, with the style and naming
guides it sends to. PATHs are folders or files under blood/ (default: all of it but pkg/).
A line of tools/blood-rules-allowed.txt lets a finding through: RULE PATH: TEXT OF THE LINE.
"""

import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOOD = ROOT / "blood"
ALLOWED = ROOT / "tools" / "blood-rules-allowed.txt"

ITEM = re.compile(r"^(?:@[\w.]+(?:\([^)]*\))?\s+)*(linear struct|linear enum|fn|struct|enum|const|type|service|layer|bundle|trait|error)\b")
STRUCT = re.compile(r"^(?:@[\w.]+(?:\([^)]*\))?\s+)*(?:pub |priv )?(?:linear )?struct\s+[\w.]+(?:<[^{]*>)?\s*\{")
PRELUDE = re.compile(r"\bstd\.(Vec|Option|Result|Map|Set|Ordering|NotFound|Box|Eq|Copy)\b(?!\w)")
CONTAINERS = "row|col|stack|scroll|grid|list|box|rich"

LINES = [
    ("pipe_closure", "xs.filter { x => .. }, f({ a, b => .. }), A -> B", re.compile(r"(?:[(,:{]|=>)\s*(?:move )?\|[^|]*\|(?!\|)")),
    ("typed_constructor", "[] or Map.new()", re.compile(r"\b(?:Vec|Map|Set)\.new<")),
    ("prelude_prefix", "the bare prelude name", PRELUDE),
    ("silent_clone", "get_view, get_view_str, append_move or append_copy", re.compile(r"\.(?:lookup|lookup_str|lookup_bytes|get_str|append_cloned)\(")),
    ("let_mut", "let", re.compile(r"\blet mut\b")),
    ("semicolon", "nothing", re.compile(r";\s*$")),
    ("block_comment", "// lines", re.compile(r"/\*|\*/")),
    ("literal_suffix", "the bare number, the other side gives its type", re.compile(r"(?:[-+*/%&|^<>]|[=!<>+*/-]=)\s*\d[\d_]*[ui](?:8|16|32|64)\b(?!\s*(?:<<|\.))|:\s*[ui]\d+\s*=\s*\d[\d_]*[ui]\d+\b")),
    ("layer_binding", "provide { Layer }", re.compile(r"\bprovide\s*\{[^}]*\w\s=\s[\w.]+[^}]*\}")),
    ("short_name", "Options, Config or Context", re.compile(r"\b\w*(?:Opts|Cfg|Ctx)\b")),
    ("self_assign", "x += ..", re.compile(r"(?<![.\w])(\w+) = \1 [-+*/%|&^] ")),
    ("free_call", "the dot call", re.compile(r"\bstd\.(?:text\.(?:trim|starts_with|ends_with|contains|split|replace|lines|find|is_char_boundary)|slice\.eq|bytes\.is_valid_utf8)\(")),
    ("libc_print", "std.sys.Stdio", re.compile(r"\bstd\.os\.(?:print|eprint|exit)\(")),
    ("left_dbg", "nothing", re.compile(r"(?<![\w.])dbg\(")),
    ("vec_slice", "v[a..b]", re.compile(r"\b(?!std\b)\w+\.slice\(")),
]


def mask(source):
    """The source with the inside of strings, characters and comments blanked, line by line the same length."""
    out, i, n = [], 0, len(source)
    holes = []
    state = "code"
    raw_end = ""
    while i < n:
        c = source[i]
        if state == "code":
            if source.startswith("//", i):
                while i < n and source[i] != "\n":
                    out.append(" ")
                    i += 1
                continue
            m = re.match(r'r(#*)"', source[i:]) if c == "r" and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")) else None
            if m:
                raw_end = '"' + m[1]
                out.append(" " * (len(m[0]) - 1) + '"')
                i += len(m[0])
                state = "raw"
                continue
            if source.startswith('"""', i):
                out.append('"""')
                i += 3
                state = "block"
                continue
            if c == '"':
                state = "str"
            elif c == "'":
                m = re.match(r"'(?:\\.[^']*|[^'\\])'", source[i:])
                if m:
                    out.append("'" + " " * (len(m[0]) - 2) + "'")
                    i += len(m[0])
                    continue
            elif holes and c == "{":
                holes[-1][0] += 1
            elif holes and c == "}":
                if holes[-1][0] == 0:
                    state = holes.pop()[1]
                    out.append(" ")
                    i += 1
                    continue
                holes[-1][0] -= 1
            out.append(c)
            i += 1
            continue
        if state == "raw":
            if source.startswith(raw_end, i):
                out.append('"' + " " * (len(raw_end) - 1))
                i += len(raw_end)
                state = "code"
                continue
        else:
            if c == "\\" and i + 1 < n:
                out.append("  " if source[i + 1] != "\n" else " \n")
                i += 2
                continue
            if source.startswith("$$", i):
                out.append("  ")
                i += 2
                continue
            if source.startswith("${", i):
                holes.append([0, state])
                out.append("  ")
                i += 2
                state = "code"
                continue
            end = '"""' if state == "block" else '"'
            if source.startswith(end, i):
                out.append(end)
                i += len(end)
                state = "code"
                continue
        out.append("\n" if c == "\n" else " ")
        i += 1
    return "".join(out)


def block_end(code, start):
    """The offset just after the brace that closes the one at `start`."""
    depth = 0
    for i in range(start, len(code)):
        if code[i] == "{":
            depth += 1
        elif code[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(code)


def top_level(body):
    """`body` with everything inside a bracket blanked."""
    out, depth = [], 0
    for c in body:
        if c in "([{":
            depth += 1
        out.append(c if depth == 0 or c == "\n" else " ")
        if c in ")]}":
            depth -= 1
    return "".join(out)


def scan(path, advice):
    source = path.read_text()
    code = mask(source)
    raw_lines = source.split("\n")
    lines = code.split("\n")
    starts = [0]
    for line in lines:
        starts.append(starts[-1] + len(line) + 1)
    test_file = path.name.endswith("_tests.blood")

    def line_of(offset):
        low, high = 0, len(starts) - 1
        while low + 1 < high:
            middle = (low + high) // 2
            low, high = (middle, high) if starts[middle] <= offset else (low, middle)
        return low

    found = []

    def report(rule, hint, number):
        found.append((rule, hint, number + 1, raw_lines[number].strip()))

    for number, line in enumerate(lines):
        if ITEM.match(line):
            report("visibility", "pub or priv", number)
        for rule, hint, pattern in LINES:
            if pattern.search(line):
                report(rule, hint, number)
        if re.search(r"//+\s*hand:", raw_lines[number]):
            report("hand_stamp", "nothing", number)
        if test_file and '"/tmp/' in raw_lines[number]:
            report("tmp_literal", "std.test.TempDir or std.sys.MemFs", number)

    offset = 0
    for number, line in enumerate(lines):
        if STRUCT.match(line):
            open_at = starts[number] + line.index("{")
            end = block_end(code, open_at)
            body = top_level(code[open_at + 1:end - 1])
            at = open_at + 1
            for piece in re.split(r"[,\n]", body):
                text = re.sub(r"^\s*(?:@[\w.]+\s*)*", "", piece)
                if re.match(r"(?!pub |priv )(?:r#)?\w+\s*:", text):
                    report("field_visibility", "pub or priv", line_of(at + len(piece) - len(piece.lstrip())))
                at += len(piece) + 1

    for m in re.finditer(r"\bcatch\s*\{", code):
        end = block_end(code, m.end() - 1)
        body = top_level(code[m.end():end - 1])
        arm = re.search(r"(?:^|[\n,]|\s)_\s*=>(?!\s*\?)", body)
        if arm:
            report("catch_all", "name the failures, or _ => ?", line_of(m.end() + arm.end() - 1))

    for m in re.finditer(r"\b(\w+)\.(?:open_(?:%s)\w*|begin_(?:memo|rich|canvas)\w*)\(" % CONTAINERS, code):
        number = line_of(m.start())
        after = "\n".join(lines[number + 1:number + 2])
        if "defer" not in after:
            report("open_group", "v.row(key, box) { v => .. }, or an immediate defer v.end(move g)", number)

    for m in re.finditer(r"(?m)^\s*(?:pub |priv )?(?:fn|test)\b", code):
        brace = code.find("{", code.find(")", m.end()) if "test" not in m[0] else m.end())
        if brace < 0:
            continue
        end = block_end(code, brace)
        head, body = code[m.start():brace], code[brace:end]
        texts = set(re.findall(r"\b(\w+):\s*(?:view )?str\b", head + body))
        lists = texts | set(re.findall(r"\b(\w+):\s*(?:view )?(?:\[|Vec<|std\.bytes\.Bytes)", head + body))
        for s in re.finditer(r"(?<![\w.])(\w+)\.len\b(?!\s*[(:])", body):
            if s[1] in lists:
                report("len_field", ".len()", line_of(brace + s.start()))
        for s in re.finditer(r"\blet (\w+) = (\w+)\[[^\]\n]*\.\.[^\]\n]*\]\s*$", body, re.M):
            if s[2] in texts:
                report("view_str", "let x: view str = s[a..b]", line_of(brace + s.start()))
        for s in re.finditer(r"\b(\w+)\.clear\(\)", body):
            if s[1] in texts or re.search(r'\blet %s = ""' % s[1], body):
                report("text_clear", 'a fresh "" or std.bytes.Bytes', line_of(brace + s.start()))
        for s in re.finditer(r"\bfor (\w+) in 0\.\.([\w.]+)\.len\(\)\s*\{", body):
            inner = body[s.end() - 1:block_end(body, s.end() - 1)]
            uses = len(re.findall(r"\b%s\b" % s[1], inner))
            plain = len(re.findall(r"(?<![\w.])%s\[%s\](?!\s*=[^=])" % (re.escape(s[2]), s[1]), inner))
            if uses and uses == plain and "mut %s[" % s[2] not in inner:
                report("index_loop", "for x in xs", line_of(brace + s.start()))

    for m in re.finditer(r"(?m)^\s*(?:pub |priv )fn (\w+)\.(\w+)\((?:mut |move )*(\w+)", code):
        brace = code.find("{", code.find(")", m.end()))
        if brace < 0:
            continue
        for s in re.finditer(r"(?<![\w.])%s\((?:mut |move )*%s\s*[,)]" % (m[2], m[3]), code[brace:block_end(code, brace)]):
            report("self_call", "x.%s(..), or another name for the function" % m[2], line_of(brace + s.start()))

    for m in re.finditer(r"\bmatch\b[^{\n]*\{", code):
        end = block_end(code, m.end() - 1)
        arms = re.findall(r"=>", top_level(code[m.end():end - 1]))
        body = code[m.end():end - 1]
        if len(arms) == 2:
            values = [v.strip() for v in re.findall(r"=>\s*([^\n,}]*)", body)]
            if {"true", "false"} == set(values[:2]) or re.search(r"_\s*=>\s*(?:\(\)|\{\s*\})", body):
                report("one_case_match", "is, or if .. is", line_of(m.start()))
        if advice and re.search(r"(?m)^\s*\.\w+.*=>", body) and re.search(r"(?:^|[\n,])\s*_\s*=>", top_level(body)):
            report("advice_wildcard", "name every variant", line_of(m.start()))
    return found


def folders(paths):
    """Packages and folders: names, sizes, splits."""
    found = []
    for folder in sorted({p.parent for p in paths}):
        files = [p.name for p in folder.glob("*.blood") if p.name != "package.blood"]
        code = [f for f in files if not f.endswith("_tests.blood")]
        where = folder.relative_to(BLOOD)
        if len(code) > 25:
            found.append(("folder_size", "a subfolder", where, f"{len(code)} files"))
        if folder.name in ("util", "utils", "misc", "helpers", "common"):
            found.append(("folder_name", "what the files are about", where, folder.name))
        for prefix, count in Counter(f.split("_")[0] for f in code if "_" in f).items():
            count += f"{prefix}.blood" in code
            if count >= 3:
                found.append(("folder_split", f"{prefix}.blood beside {prefix}/", where, f"{count} files start with {prefix}"))
        manifest = folder / "package.blood"
        if manifest.exists():
            name = re.search(r'name: "([^"]+)"', manifest.read_text())
            space = {m for f in code for m in re.findall(r"(?m)^namespace ([\w.]+)", (folder / f).read_text())}
            if name and space and space != {name[1].replace("-", "_")}:
                found.append(("package_name", "one name for the package and its namespace", where, f"{name[1]}: {', '.join(sorted(space))}"))
    return found


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    roots = [BLOOD / a for a in args] or [BLOOD]
    paths = sorted({
        p for r in roots for p in ([r] if r.is_file() else r.rglob("*.blood"))
        if not p.relative_to(BLOOD).parts[0] in ("pkg", ".blood") and p.name not in ("package.blood", "workspace.blood")
    })
    allowed = set()
    if ALLOWED.exists():
        allowed = {l.strip() for l in ALLOWED.read_text().split("\n") if l.strip() and not l.startswith("#")}
    total = Counter()
    for path in paths:
        name = path.relative_to(BLOOD)
        for rule, hint, number, text in scan(path, "--advice" in sys.argv):
            if f"{rule} {name}: {text}" in allowed:
                continue
            total[rule] += 1
            print(f"{name}:{number}: {rule}: {text[:110]}  (write {hint})")
    for rule, hint, where, text in folders(paths):
        total[rule] += 1
        print(f"{where}: {rule}: {text}  (write {hint})")
    if total:
        print(f"{sum(total.values())} findings: " + ", ".join(f"{r} {c}" for r, c in total.most_common()))
    else:
        print(f"ok: {len(paths)} files")
    return 1 if any(not r.startswith("advice") for r in total) else 0


if __name__ == "__main__":
    sys.exit(main())
