import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
BIN = sys.argv[2]
WANT = set(sys.argv[3:])
WORK = ROOT / "target/test-block-plus"

NOTE = """## Section

A paragraph under the title.
It goes on a second line.

- one
- two

Last paragraph."""
TIGHT = "## Tight heading\nRight under the heading.\n"

OPEN = ["view live", "wait 600", "caret 1:0", "wait 300"]


def after(text, needle, what):
    at = text.index(needle) + len(needle)
    return text[:at] + what + text[at:]


CASES = {
    "heading-below-paragraph": ("Plus.md", OPEN + ["handle plus It goes on", "wait 300", "pick h2", "wait 300", "type Added"],
                                lambda t: after(t, "a second line.", "\n\n## Added"), True),
    "quote-below-heading": ("Plus.md", OPEN + ["handle plus Section", "wait 300", "pick quote", "type said"],
                            lambda t: after(t, "## Section", "\n\n> said"), False),
    "below-the-last-block": ("Plus.md", OPEN + ["handle plus Last paragraph", "wait 300", "pick bullets", "type end"],
                             lambda t: t + "\n\n- end", True),
    "below-a-list-entry": ("Plus.md", OPEN + ["handle plus one", "wait 300", "pick tasks", "type task"],
                           lambda t: after(t, "- one", "\n\n- [ ] task\n"), False),
    "escape-leaves-the-note-as-it-was": ("Plus.md", OPEN + ["handle plus It goes on", "wait 300", "key escape"],
                                         lambda t: t, False),
    "a-blank-line-keeps-the-next-block-apart": ("Tight.md", OPEN + ["handle plus Tight heading", "wait 300", "pick h3", "type Three"],
                                                lambda t: after(t, "## Tight heading", "\n\n### Three\n"), True),
}


def vault():
    base = WORK / "base"
    shutil.rmtree(WORK, ignore_errors=True)
    (base / ".obsidian").mkdir(parents=True)
    (base / ".obsidian/app.json").write_text("{}")
    (base / "Plus.md").write_text(NOTE)
    (base / "Tight.md").write_text(TIGHT)
    return base


def run(name, note, steps):
    case = WORK / name
    shutil.rmtree(case, ignore_errors=True)
    shutil.copytree(WORK / "base", case / "vault")
    script = case / "script.focus"
    script.write_text("\n".join([f"open {note}", "wait 800", *steps, "wait 1500", "quit", ""]))
    env = dict(os.environ, FOCUS_BIN=BIN, FOCUS_SHOT_DIR=str(case))
    with open(case / "log.txt", "w") as log:
        code = subprocess.run([str(ROOT / "tools/shot.sh"), str(script), str(case / "vault")],
                              env=env, stdout=log, stderr=subprocess.STDOUT, timeout=600).returncode
    return case, code


def main():
    base = vault()
    failed = 0
    for name, (note, steps, expect, caret) in CASES.items():
        if WANT and name not in WANT:
            continue
        original = (base / note).read_text()
        dump = WORK / name / "end.json"
        case, code = run(name, note, steps + ["wait 300", f"dump {dump}"])
        got = (case / "vault" / note).read_text()
        wanted = expect(original)
        log = (case / "log.txt").read_text()
        errors = [line for line in log.splitlines() if "focus: script, line" in line]
        try:
            in_place = json.loads(dump.read_text())["caret_shown"]
        except (OSError, ValueError):
            in_place = None
        if code == 0 and got == wanted and not errors and (in_place or not caret):
            print(f"ok   {name}")
            continue
        failed += 1
        print(f"FAIL {name}: status {code}, caret in place at the end: {in_place}, see {case}/log.txt")
        for line in errors:
            print(f"     {line}")
        if got != wanted:
            print(f"     got    {got!r}")
            print(f"     wanted {wanted!r}")
    sys.exit(1 if failed else 0)


main()
