#!/usr/bin/env python3
"""Compares one scene drawn by gpui and by Blood: run.py COUNT GPUI BLOOD [--rounds N] [--json FILE]

Each program draws the same window for a given number of frames, then quits. A short and a long run
differ only by their frames, so their difference is what a frame costs, without the startup.
The programs take turns, because the machine is never idle. Run it on the capture output.
"""
import argparse, json, os, re, statistics, subprocess, time

SHORT, LONG = 60, 300
ROWS = 2000


def run(count, program, frames, mode, env=None, memory=False):
    begin = time.monotonic()
    child = subprocess.Popen([count, program, str(frames), mode, str(ROWS)], stderr=subprocess.PIPE, text=True, env=env)
    peak = {}
    if memory:
        kids = f"/proc/{child.pid}/task/{child.pid}/children"
        while child.poll() is None:
            try:
                pid = open(kids).read().split()[0]
                for name, file in (("rss", "status"), ("pss", "smaps_rollup")):
                    text = open(f"/proc/{pid}/{file}").read()
                    key = r"VmHWM:\s+(\d+)" if name == "rss" else r"^Pss:\s+(\d+)"
                    found = re.search(key, text, re.M)
                    if found:
                        peak[name] = max(peak.get(name, 0), int(found[1]))
            except (OSError, IndexError):
                pass
            time.sleep(0.05)
    err = child.communicate()[1]
    line = [l for l in err.splitlines() if l.startswith('{"instructions"')]
    if not line or json.loads(line[-1])["status"] != 0:
        raise SystemExit(f"{program} {frames} {mode} failed:\n{err[-2000:]}")
    return json.loads(line[-1]) | {"wall_s": time.monotonic() - begin, "log": err} | peak


def commits(log):
    return len(re.findall(r"wl_surface[#@]\d+\.commit", log))


def main():
    args = argparse.ArgumentParser()
    args.add_argument("count")
    args.add_argument("gpui")
    args.add_argument("blood")
    args.add_argument("--rounds", type=int, default=3)
    args.add_argument("--json")
    o = args.parse_args()
    programs = {"gpui": o.gpui, "blood": o.blood}
    out = {"load": os.getloadavg(), "rows": ROWS, "frames": [SHORT, LONG], "modes": {}}
    for name, program in programs.items():
        seen = run(o.count, program, LONG, "scroll", os.environ | {"WAYLAND_DEBUG": "client"})
        out.setdefault("commits", {})[name] = commits(seen["log"])
    for mode in ("still", "scroll"):
        cost = {name: [] for name in programs}
        for _ in range(o.rounds):
            for name, program in programs.items():
                short, long = (run(o.count, program, n, mode, memory=n == LONG) for n in (SHORT, LONG))
                n = LONG - SHORT
                cost[name].append({
                    "instructions": (long["instructions"] - short["instructions"]) / n,
                    "cpu_ms": (long["user_s"] + long["system_s"] - short["user_s"] - short["system_s"]) / n * 1e3,
                    "wall_ms": (long["wall_s"] - short["wall_s"]) / n * 1e3,
                    "start_instructions": short["instructions"] - (long["instructions"] - short["instructions"]) / n * SHORT,
                    "rss_mib": long.get("rss", 0) / 1024,
                    "pss_mib": long.get("pss", 0) / 1024,
                })
        out["modes"][mode] = cost
        for name, rounds in cost.items():
            print(mode, name, *(f"{k}={statistics.median(r[k] for r in rounds):,.3f} [{min(r[k] for r in rounds):,.3f} {max(r[k] for r in rounds):,.3f}]" for k in rounds[0]), sep="  ")
    print("commits over", LONG, "frames:", out["commits"])
    if o.json:
        json.dump(out, open(o.json, "w"), indent=1)


main()
