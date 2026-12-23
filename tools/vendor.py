#!/usr/bin/env python3
"""Keeps the crates of vendor/ equal to their published release plus the patches of Focus.

  tools/vendor.py check [crate...]        compares vendor/ with releases plus patches
  tools/vendor.py build [crate...]        writes vendor/<crate>-<version> from them
  tools/vendor.py save [crate...]         writes the changes made in vendor/ to 90-focus.patch
  tools/vendor.py try <crate> <version>   applies the patches to another release
  tools/vendor.py report                  lists new releases, and patches they would break

vendor/patches/sources.toml names the release and checksum of each crate. The patches of a
crate are applied in the order of their names: first the ones taken from upstream, then the
ones of Focus. FOCUS-PATCHES.md, in each vendored crate, says what every change is for.
"""

import argparse
import concurrent.futures
import filecmp
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
VENDOR = ROOT / "vendor"
PATCHES = VENDOR / "patches"
SOURCES = PATCHES / "sources.toml"
CACHE = ROOT / "target" / "vendor"
OWN = "90-focus.patch"
NOTES = "FOCUS-PATCHES.md"
LEFT_OUT = ("Cargo.toml.orig", ".cargo_vcs_info.json", ".cargo-ok")
FAILED = re.compile(r"^Hunk #(\d+) FAILED at (\d+)", re.MULTILINE)
RELEASE = re.compile(r"^\d+\.\d+\.\d+$")


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "crate-version-check"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def releases(crate):
    """The published versions of a crate that are not yanked, with their checksums."""
    name = crate.lower()
    folder = {1: "1", 2: "2", 3: f"3/{name[:1]}"}.get(len(name), f"{name[:2]}/{name[2:4]}")
    lines = fetch(f"https://index.crates.io/{folder}/{name}").decode().splitlines()
    entries = [json.loads(line) for line in lines if line]
    return {entry["vers"]: entry["cksum"] for entry in entries if not entry["yanked"]}


def order(version):
    return tuple(int(part) for part in version.split("-")[0].split("+")[0].split("."))


def newest(versions):
    return max((v for v in versions if RELEASE.match(v)), key=order, default=None)


def sources():
    return tomllib.loads(SOURCES.read_text())


def pristine(crate, version, checksum, into):
    """Unpacks the published release of a crate, without the files cargo adds to it."""
    CACHE.mkdir(parents=True, exist_ok=True)
    archive = CACHE / f"{crate}-{version}.crate"
    if not archive.exists() or hashlib.sha256(archive.read_bytes()).hexdigest() != checksum:
        archive.write_bytes(fetch(f"https://static.crates.io/crates/{crate}/{crate}-{version}.crate"))
    found = hashlib.sha256(archive.read_bytes()).hexdigest()
    if found != checksum:
        archive.unlink()
        sys.exit(f"{crate} {version}: the archive has checksum {found}, not {checksum}")
    with tarfile.open(archive) as files:
        files.extractall(into, filter="data")
    folder = into / f"{crate}-{version}"
    for name in LEFT_OUT:
        (folder / name).unlink(missing_ok=True)
    return folder


def patches(crate, own=True):
    return [path for path in sorted((PATCHES / crate).glob("*.patch")) if own or path.name != OWN]


def apply(patch, folder):
    """Applies one patch and returns the hunks that do not fit, as (file, line)."""
    run = subprocess.run(
        ("patch", "-p1", "-f", "--no-backup-if-mismatch", "-i", str(patch)),
        cwd=folder,
        capture_output=True,
        text=True,
        env={**os.environ, "LC_ALL": "C"},
    )
    failures, name = [], None
    for line in run.stdout.splitlines():
        if line.startswith("patching file "):
            name = line.removeprefix("patching file ").strip("'")
        elif failed := FAILED.match(line):
            failures.append((name, int(failed.group(2))))
        elif "No file to patch" in line or line.startswith("can't find file"):
            failures.append(("a file that is gone", 0))
    if run.returncode and not failures:
        sys.exit(f"{patch.name}: {run.stdout}{run.stderr}")
    return failures


def assemble(crate, version, checksum, into, own=True):
    folder = pristine(crate, version, checksum, into)
    failures = [(patch.name, *hunk) for patch in patches(crate, own) for hunk in apply(patch, folder)]
    return folder, failures


def differences(left, right):
    """The files that are not the same in two folders, apart from the notes of Focus."""

    def walk(base):
        return {str(p.relative_to(base)) for p in base.rglob("*") if p.is_file()} - {NOTES}

    a, b = walk(left), walk(right)
    changed = [name for name in a & b if not filecmp.cmp(left / name, right / name, shallow=False)]
    return sorted(changed + list(a ^ b))


def chosen(names):
    known = sources()
    for name in names:
        if name not in known:
            sys.exit(f"{name} is not in {SOURCES.relative_to(ROOT)}")
    return [(name, known[name]) for name in names or known]


def compare(item):
    crate, source = item
    with tempfile.TemporaryDirectory() as scratch:
        folder, failures = assemble(crate, source["version"], source["sha256"], pathlib.Path(scratch))
        return folder.name, failures, differences(folder, VENDOR / folder.name)


def check(names):
    wrong = 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        compared = list(pool.map(compare, chosen(names)))
    for folder, failures, differ in compared:
        if not failures and not differ:
            print(f"ok    {folder}")
            continue
        wrong = 1
        print(f"FAIL  {folder}: {len(failures)} hunks do not apply, {len(differ)} files differ")
        for line in [f"{patch}: {name}:{at}" for patch, name, at in failures] + differ[:20]:
            print(f"      {line}")
    if wrong:
        print("tools/vendor.py save writes the changes of vendor/ to the patches,")
        print("tools/vendor.py build writes the patches to vendor/")
    return wrong


def build(names, force):
    wrong = 0
    for crate, source in chosen(names):
        with tempfile.TemporaryDirectory() as scratch:
            folder, failures = assemble(crate, source["version"], source["sha256"], pathlib.Path(scratch))
            if failures:
                wrong = 1
                print(f"FAIL  {folder.name}: {len(failures)} hunks do not apply, left as it was")
                continue
            target = VENDOR / folder.name
            differ = differences(folder, target) if target.exists() else []
            if differ and not force:
                wrong = 1
                print(f"FAIL  {folder.name}: {len(differ)} files hold other changes; save them, or use --force")
                continue
            notes = target / NOTES
            if notes.exists():
                shutil.copy(notes, folder / NOTES)
            if target.exists():
                shutil.rmtree(target)
            shutil.copytree(folder, target)
            print(f"ok    {folder.name}")
    return wrong


def save(names):
    for crate, source in chosen(names):
        with tempfile.TemporaryDirectory() as scratch:
            scratch = pathlib.Path(scratch)
            folder, failures = assemble(crate, source["version"], source["sha256"], scratch, own=False)
            if failures:
                sys.exit(f"{folder.name}: a patch taken from upstream does not apply: {failures[0]}")
            folder.rename(scratch / "a")
            shutil.copytree(VENDOR / folder.name, scratch / "b", ignore=shutil.ignore_patterns(NOTES))
            diff = subprocess.run(
                ("git", "diff", "--no-index", "--no-prefix", "--no-renames", "--no-color", "a", "b"),
                cwd=scratch,
                capture_output=True,
            )
            if diff.returncode > 1:
                sys.exit(diff.stderr.decode())
        own = PATCHES / crate / OWN
        own.parent.mkdir(parents=True, exist_ok=True)
        if diff.stdout:
            own.write_bytes(re.sub(rb"(?m)^index [0-9a-f.]+(?: \d+)?\n", b"", diff.stdout))
        else:
            own.unlink(missing_ok=True)
        print(f"ok    {crate}: {diff.stdout.count(b'\n@@ ')} hunks")
    return 0


def attempt(crate, version, keep=None):
    """Applies the patches of a crate to another of its releases."""
    published = releases(crate)
    if version not in published:
        sys.exit(f"{crate} {version} is not published")
    with tempfile.TemporaryDirectory() as scratch:
        folder, failures = assemble(crate, version, published[version], pathlib.Path(scratch))
        if keep:
            target = pathlib.Path(keep) / folder.name
            shutil.copytree(folder, target)
    hunks = sum(path.read_bytes().count(b"\n@@ ") for path in patches(crate))
    return failures, hunks


def try_release(crate, version, keep):
    chosen([crate])
    failures, hunks = attempt(crate, version, keep)
    print(f"{crate} {version}: {hunks - len(failures)} of {hunks} hunks apply")
    for patch, name, at in failures:
        print(f"  {patch}: {name}:{at}")
    if keep:
        print(f"written to {pathlib.Path(keep) / f'{crate}-{version}'}, with a .rej file per file that needs work")
    return 0


def direct_dependencies():
    """The crates the workspace asks for by name, with the versions in Cargo.lock."""
    manifests = [ROOT / "Cargo.toml", ROOT / "app" / "Cargo.toml", *sorted((ROOT / "crates").glob("*/Cargo.toml"))]
    names = set()
    for manifest in manifests:
        data = tomllib.loads(manifest.read_text())
        tables = [data, data.get("workspace", {}), *data.get("target", {}).values()]
        for table in tables:
            for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
                for name, value in table.get(kind, {}).items():
                    value = value if isinstance(value, dict) else {}
                    if "path" not in value and not value.get("workspace"):
                        names.add(value.get("package", name))
    locked = {}
    for package in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]:
        if package["name"] in names and "source" in package:
            known = locked.get(package["name"])
            if known is None or order(package["version"]) > order(known):
                locked[package["name"]] = package["version"]
    return locked


def report():
    vendored = {name: source["version"] for name, source in sources().items()}
    others = {name: version for name, version in direct_dependencies().items() if name not in vendored}

    def look(item):
        try:
            return item, newest(releases(item[0]))
        except urllib.error.URLError as error:
            return item, error

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        found = list(pool.map(look, [*vendored.items(), *sorted(others.items())]))
    unknown = [name for (name, _), latest in found if not isinstance(latest, str)]
    behind = [(*item, latest) for item, latest in found if isinstance(latest, str) and order(latest) > order(item[1])]
    lines = []
    ours = [entry for entry in behind if entry[0] in vendored]
    if ours:
        lines += ["## Vendored crates", "", "| Crate | Here | Published | Patches that need work |", "|---|---|---|---|"]
        for name, version, latest in ours:
            failures, hunks = attempt(name, latest)
            work = ", ".join(sorted({f"`{file}`" for _, file, _ in failures}))
            state = f"{len(failures)} of {hunks} hunks: {work}" if failures else f"none of {hunks} hunks"
            lines.append(f"| {name} | {version} | {latest} | {state} |")
        lines.append("")
    rest = [entry for entry in behind if entry[0] not in vendored]
    if rest:
        lines += ["## Other dependencies", "", "| Crate | Here | Published |", "|---|---|---|"]
        lines += [f"| {name} | {version} | {latest} |" for name, version, latest in rest]
        lines.append("")
    if unknown:
        lines += [f"Not found on crates.io: {', '.join(unknown)}.", ""]
    print("\n".join(lines) if lines else "Every dependency is at its latest release.")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("check", "build", "save"):
        command = commands.add_parser(name)
        command.add_argument("crates", nargs="*")
        if name == "build":
            command.add_argument("--force", action="store_true", help="drop changes that no patch holds")
    command = commands.add_parser("try")
    command.add_argument("crate")
    command.add_argument("version")
    command.add_argument("--keep", metavar="FOLDER", help="where to leave the patched release")
    commands.add_parser("report")
    args = parser.parse_args()
    if args.command == "check":
        return check(args.crates)
    if args.command == "build":
        return build(args.crates, args.force)
    if args.command == "save":
        return save(args.crates)
    if args.command == "try":
        return try_release(args.crate, args.version, args.keep)
    return report()


if __name__ == "__main__":
    sys.exit(main())
