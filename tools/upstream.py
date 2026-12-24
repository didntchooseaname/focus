#!/usr/bin/env python3
"""Says what is new in Blood since what Focus has of it.

  tools/upstream.py [CLONE]    a table in Markdown, then the titles of the commits; nothing when all is up to date

CLONE is a clone of the repository of Blood that is up to date. Without one, a clone without files is made in
target/upstream and brought up to date.
"""

import hashlib
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
URL = "https://github.com/anomalyco/blood.git"
BRANCH = "origin/dev"
MOST_TITLES = 40


def git(clone, *args):
    done = subprocess.run(["git", "-C", str(clone), *args], capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"git {args[0]}: {done.stderr.strip()}")
    return done.stdout


def bring():
    clone = ROOT / "target" / "upstream"
    if not (clone / ".git").exists():
        clone.parent.mkdir(exist_ok=True)
        subprocess.run(["git", "clone", "--quiet", "--filter=blob:none", "--no-checkout", URL, str(clone)], check=True)
    git(clone, "fetch", "--quiet", "--tags", "origin")
    return clone


def order(tag):
    return tuple(int(part) for part in tag[1:].split("."))


def blob(data):
    """The name that git gives to a file with these bytes."""
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def taken():
    """What Focus has: (copy, read or pin), path and commit."""
    lines = (ROOT / "tools" / "upstream.txt").read_text().splitlines()
    rows = [tuple(line.split()) for line in lines if line and not line.startswith("#")]
    lock = (ROOT / "blood" / "package.lock").read_text()
    pins = re.findall(r'url: "https://github\.com/anomalyco/blood\.git".*?commit: "(\w+)".*?path: "([^"]+)"', lock, re.DOTALL)
    return rows + [("pin", path, commit) for commit, path in sorted(set(pins), key=lambda pin: pin[1])]


def changed_here(clone, path, commit):
    """The files of a copy that are not as they were taken."""
    changed = set()
    for line in git(clone, "ls-tree", "-r", commit, path + "/").splitlines():
        entry, name = line.split("\t", 1)
        ours = ROOT / "blood" / name
        if ours.exists() and blob(ours.read_bytes()) != entry.split()[2]:
            changed.add(name)
    return changed


def main():
    clone = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else bring()
    rows, titles = [], []
    ours = re.search(r'toolchain: "([^"]+)"', (ROOT / "blood" / "workspace.blood").read_text()).group(1)
    newest = max((tag for tag in git(clone, "tag").split() if re.fullmatch(r"v\d+\.\d+\.\d+", tag)), key=order)
    if order(newest) > order("v" + ours):
        rows.append(("the compiler", ours, newest[1:]))
    for kind, path, commit in taken():
        log = git(clone, "log", "--format=%h %s", f"{commit}..{BRANCH}", "--", path).splitlines()
        if not log:
            continue
        news = f"{len(log)} commits"
        if kind == "copy":
            touched = set(git(clone, "diff", "--name-only", commit, BRANCH, "--", path).splitlines())
            news += f", {len(touched)} files, {len(touched & changed_here(clone, path, commit))} of them changed here too"
        rows.append((f"`{path}`", commit[:8], news))
        titles.append((path, log))
    if not rows:
        return
    print("| Of Blood | Here | New there |\n|---|---|---|")
    for row in rows:
        print("| " + " | ".join(row) + " |")
    for path, log in titles:
        print(f"\n### {path}\n")
        for line in log[:MOST_TITLES]:
            commit, title = line.split(" ", 1)
            print(f"- {commit} {title.replace('#', 'no. ')}")
        if len(log) > MOST_TITLES:
            print(f"- and {len(log) - MOST_TITLES} more")


if __name__ == "__main__":
    main()
