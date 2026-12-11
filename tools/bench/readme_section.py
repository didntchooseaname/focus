#!/usr/bin/env python3
"""Writes the "Performance" section of the README from docs/benchmarks/results.json.

    python3 tools/bench/readme_section.py [results.json] [--readme README.md]

Without --readme the section goes to standard output. With it, the section replaces the existing
"## Performance" section of the file, or is inserted before "## Screenshots". Every number comes
from the JSON. Standard library only.
"""
import argparse
import json
import re

SIZES = (1000, 10000, 100000)


class Results:
    def __init__(self, data):
        self.data = data
        self.items = data["measurements"]
        self.machine = data["machine"]

    def row(self, ident, notes=None, hz=None):
        found = [m for m in self.items if m["id"] == ident and (notes is None or m["vault_notes"] == notes) and (hz is None or m.get("output_hz") == hz)]
        if not found:
            raise KeyError(f"{ident} notes={notes} hz={hz}")
        return found[0]

    def value(self, ident, field="median", notes=None, hz=None):
        return self.row(ident, notes, hz)[field]


def fmt(value):
    if value >= 100:
        return f"{value:,.0f}"
    if value >= 1:
        return f"{value:.1f}"
    return f"{value:.2f}"


def gpu_name(text):
    inside = re.search(r"\[(.*?)\]", text)
    vendor = text.split(" Corporation")[0].split()[0]
    return f"{vendor} {inside.group(1)}" if inside else text


def picture(name, alt):
    return f'<picture><source media="(prefers-color-scheme: light)" srcset="media/bench-{name}-light.svg"><img src="media/bench-{name}-dark.svg" alt="{alt}"></picture>'


def build(data):
    r = Results(data)
    m = r.machine
    hz = m["output_refresh_hz"][0]
    day = m["date_utc"][:10]
    app = m["app_binary"].get("commit", m["commit"])
    window = max(r.value(f"startup.window_created.{cache}", notes=n) for n in SIZES for cache in ("no_cache", "with_cache"))
    out = ["## Performance", ""]
    out.append(
        f"Measured on {day} with the release build of commit {app}, on an {m['cpu']} with an {gpu_name(m['gpu'])} under {m['compositor']}, output at {hz} Hz. "
        f"A key press in the Live view, where a note is edited as it is drawn, reaches the screen in {fmt(r.value('latency.key_to_frame.inplace_200_lines', hz=hz))} ms at the median, "
        f"{fmt(r.value('latency.key_to_frame.inplace_10000_lines', hz=hz))} ms in a note of 10,000 lines. "
        f"A note of 10,000 lines opens in {fmt(r.value('latency.open_10000_lines', hz=hz))} ms. "
        f"A word is found among 100,000 notes in {fmt(r.value('search.one_term', notes=100000))} ms. "
        f"The window is on screen {fmt(window)} ms after launch at the latest, whatever the size of the vault. "
        f"With a note shown and nothing focused, the window draws {r.value('idle.note_shown.frame_requests_30s', hz=hz):,.0f} frames and uses {r.value('idle.note_shown.cpu_ms_30s', hz=hz):,.0f} ms of processor time in 30 s."
    )
    out += ["",
            picture("latency", "Bar chart of the time from a key press to the presented frame in the Live view, a block opened as source and the Edit view, for notes of 200 and 10,000 lines, median and 95th percentile"), "",
            picture("search", "Bar chart of full-text search latency for one term: median, 95th and 99th percentile, for vaults of 1,000, 10,000 and 100,000 notes"), "",
            picture("startup", "Bar chart of median startup time by vault size, window shown, first frame and vault ready, without and with the index cache"), ""]
    out.append(
        f"What costs more: a key press in the Edit view, the Markdown source, takes {fmt(r.value('latency.key_to_frame.edit_200_lines', hz=hz))} ms, and {fmt(r.value('latency.key_to_frame.edit_10000_lines', hz=hz))} ms in a note of 10,000 lines; "
        f"at 100,000 notes Focus holds {fmt(r.value('memory.one_note.private_anonymous', notes=100000))} MiB of private memory with one note open, against {fmt(r.value('memory.one_note.private_anonymous', notes=1000))} MiB at 1,000 notes; "
        f"the graph layout takes {fmt(r.value('graph.settle.notes', notes=100000))} ms to settle; "
        f"without its index cache the vault is ready after {fmt(r.value('startup.vault_ready.no_cache', notes=100000))} ms instead of {fmt(r.value('startup.vault_ready.with_cache', notes=100000))} ms. "
        "The vaults are generated with a fixed seed, the page cache of the system was warm, and no other application was measured. "
        "`tools/bench/run.sh --full` measures again and writes every figure with its percentiles to `docs/BENCHMARKS.md`."
    )
    out.append("")
    return "\n".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("results", nargs="?", default="docs/benchmarks/results.json")
    parser.add_argument("--readme")
    args = parser.parse_args()
    with open(args.results) as handle:
        section = build(json.load(handle))
    if not args.readme:
        print(section)
        return
    with open(args.readme) as handle:
        text = handle.read()
    match = re.search(r"^## Performance\n.*?(?=^## )", text, flags=re.S | re.M)
    if match:
        text = text[: match.start()] + section + "\n" + text[match.end():]
    else:
        at = text.index("## Screenshots")
        text = text[:at] + section + "\n" + text[at:]
    with open(args.readme, "w") as handle:
        handle.write(text)


if __name__ == "__main__":
    main()
