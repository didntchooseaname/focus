#!/usr/bin/env python3
"""Times two builds of Focus, as they are, on the same made-up vault and the same private screen.

    run.py make VAULT [NOTES]                       the made-up vault: 10,000 notes, and two long ones
    run.py measure VAULT OUT.json NAME=PROGRAM..    one line for each session, added to OUT.json
    run.py table OUT.json                           the medians

PROGRAM is a path, or `rust:PATH` for the version that takes its vault with --vault. `measure` needs sway,
wtype, bwrap, perf and the pointer of tools/input in PATH, as `pointer`. It takes --rounds N and --only PART
(cold, warm, small, large, scroll, palette, common, rare). Nothing leaves the machine: a program has no network,
a home of its own, and a compositor of its own that shows on no screen."""
import json, os, random, re, shutil, signal, statistics, subprocess, sys, tempfile, time

WORDS = """directory garden journal forest storm market window engine bread recipe password lantern movement
voyage meeting report letter harvest library budget payment river signal audit ticket mountain client winter
privilege kernel orchard network bridge copper island needle pepper quartz saddle timber velvet willow""".split()
LONG = {"Long note of 200 lines": 200, "Long note of 10000 lines": 10_000}
SMALL, LARGE = LONG
LETTERS = "the lantern of the river market is a win"
COMMON, RARE = "orchard quartz", "7731"
WIDTH, HEIGHT = 1600, 1000


def period():
    """One sample for so many instructions. The kernel stops the count for the rest of a millisecond when the samples
    come faster than it allows, and it lowers what it allows by itself: 20 million instructions in a millisecond, which
    no thread reaches, must stay under it."""
    with open("/proc/sys/kernel/perf_event_max_sample_rate") as rate:
        return max(500_000, 20_000_000_000 // int(rate.read()))


def sentence(rng, count):
    return " ".join(rng.choice(WORDS) for _ in range(count)).capitalize() + "."


def note(rng, i, count):
    lines = ["---", f"tags: [area/t{i % 40}, kind{i % 7}]", f"date: 2026-{1 + i % 12:02}-{1 + i % 28:02}", "---", f"# Note {i}", ""]
    for part in range(6):
        lines += [f"## {rng.choice(WORDS).capitalize()} {part}", "", sentence(rng, 40), ""]
        lines += [f"It follows [[Note {rng.randrange(count)}]] and **{rng.choice(WORDS)}**, with `{rng.choice(WORDS)}`.", sentence(rng, 25), ""]
        if part == 2:
            lines += [f"- [ ] {sentence(rng, 6)}", f"- [x] {sentence(rng, 6)}", ""]
        if part == 4:
            lines += ["```sh", f"echo {rng.choice(WORDS)} | sort", "```", ""]
    return "\n".join(lines)


def long_note(rng, wanted):
    lines = ["# A long note", ""]
    while len(lines) < wanted:
        lines += [f"## {rng.choice(WORDS).capitalize()} {len(lines)}", "", sentence(rng, 14), sentence(rng, 9), "",
                  f"- {sentence(rng, 5)}", f"- See [[Note {rng.randrange(1000)}]] and *{rng.choice(WORDS)}*.", f"- [ ] {sentence(rng, 4)}", ""]
    return "\n".join(lines[:wanted]) + "\n"


def make(folder, count=10_000):
    rng = random.Random(7)
    for i in range(count):
        path = f"{folder}/Folder {i % 50}/Sub {i % 600}/Note {i}.md"
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as out:
            out.write(note(rng, i, count))
    for name, lines in LONG.items():
        with open(f"{folder}/{name}.md", "w") as out:
            out.write(long_note(rng, lines))


class Session:
    """A program in a compositor of its own, recorded from its first instruction."""

    def __init__(self, program, vault, home):
        self.run = tempfile.mkdtemp(prefix="bench-app.", dir=os.environ["XDG_RUNTIME_DIR"])
        self.home, self.marks, self.period = home, {}, period()
        with open(f"{self.run}/config", "w") as out:
            out.write(f"xwayland disable\noutput HEADLESS-1 resolution {WIDTH}x{HEIGHT}\nseat seat0 fallback true\ndefault_border none\nbindsym F12 kill\n")
        env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "SWAYSOCK", "DBUS_SESSION_BUS_ADDRESS")}
        env |= {"XDG_RUNTIME_DIR": self.run, "WLR_BACKENDS": "headless", "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": "pixman", "LIBGL_ALWAYS_SOFTWARE": "1"}
        self.sway = subprocess.Popen(["sway", "-c", f"{self.run}/config"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.wait_for(lambda: any(re.fullmatch(r"wayland-\d+", n) for n in os.listdir(self.run)), 10, "the compositor")
        for name in ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
            env.pop(name, None)
        env |= {"WAYLAND_DISPLAY": next(n for n in os.listdir(self.run) if re.fullmatch(r"wayland-\d+", n)), "HOME": f"{home}/home", "LC_ALL": "C.UTF-8",
                "FOCUS_CONFIG_DIR": f"{home}/config", "FOCUS_DATA_DIR": f"{home}/data", "FOCUS_CACHE_DIR": f"{home}/cache", "FOCUS_CAPTURE_CLASS": "focus-capture"}
        self.env = env
        for name in ("home", "config"):
            os.makedirs(f"{home}/{name}", exist_ok=True)
        if not os.path.exists(f"{home}/config/settings.json"):
            with open(f"{home}/config/settings.json", "w") as out:
                out.write('{"language": "en"}')
        path, given = (program[5:], ["--vault", vault]) if program.startswith("rust:") else (program, [vault])
        self.name = os.path.basename(path)[:15]
        shell = ["bash", "-c", f'echo "$EPOCHREALTIME" > {self.run}/started; exec "$@"', "bash", path, *given]
        x11 = ["--tmpfs", "/tmp/.X11-unix"] if os.path.isdir("/tmp/.X11-unix") else []
        jail = ["bwrap", "--dev-bind", "/", "/", "--tmpfs", "/dev/dri", *x11, "--unshare-net", "--die-with-parent", *shell]
        self.to_monotonic = time.monotonic() - time.time()
        record = ["perf", "record", "-q", "-k", "mono", "-e", "instructions:u", "-c", str(self.period), "-o", f"{self.run}/perf.data", "--", *jail]
        with open(f"{self.run}/wire", "w") as wire, open(f"{self.run}/said", "w") as said:
            self.app = subprocess.Popen(record, env=env | {"WAYLAND_DEBUG": "client", "FOCUS_KEEP_STDERR": "1"}, stdout=said, stderr=wire)
        self.wait_for(lambda: os.path.exists(f"{self.run}/started") and self.pid(), 10, "the program")
        with open(f"/proc/{self.pid()}/environ", "rb") as seen:
            assert not any(one.startswith(b"DISPLAY=") for one in seen.read().split(b"\0")), "the program could reach the desktop"

    def wait_for(self, ready, seconds, what):
        until = time.monotonic() + seconds
        while not ready():
            if time.monotonic() > until:
                raise RuntimeError(f"{what} did not start: {self.run}")
            time.sleep(0.02)

    def pid(self):
        for entry in os.listdir("/proc"):
            if entry.isdigit():
                try:
                    with open(f"/proc/{entry}/comm") as comm, open(f"/proc/{entry}/environ", "rb") as env:
                        if comm.read().strip() == self.name and f"XDG_RUNTIME_DIR={self.run}".encode() in env.read().split(b"\0"):
                            return int(entry)
                except OSError:
                    pass
        return None

    def mark(self, name):
        self.marks[name] = time.monotonic()

    def rest(self, seconds):
        time.sleep(seconds)

    def keys(self, *args):
        subprocess.run(["wtype", "-s", "600", *args, "-s", "50"], env=self.env, check=True)

    def point(self, orders):
        subprocess.run(["pointer"], input=orders, text=True, env=self.env, check=True)

    def memory(self):
        with open(f"/proc/{self.pid()}/smaps_rollup") as rollup:
            found = {k: int(v) for k, v in re.findall(r"(\w+): +(\d+) kB", rollup.read())}
        return {"rss": found["Rss"] / 1024, "pss": found["Pss"] / 1024, "private": (found["Private_Clean"] + found["Private_Dirty"]) / 1024}

    def close(self):
        subprocess.run(["wtype", "-s", "300", "-k", "F12", "-s", "50"], env=self.env)
        try:
            self.app.wait(15)
        except subprocess.TimeoutExpired:
            os.kill(self.pid(), signal.SIGTERM)
            self.app.wait(15)
        self.sway.terminate()
        self.sway.wait()
        self.read_wire()
        self.read_samples()

    def discard(self):
        shutil.rmtree(self.run, ignore_errors=True)

    def read_wire(self):
        """The frames and the keys, in seconds of the monotonic clock."""
        now, self.frames, self.pressed, self.turned = time.time(), [], [], []
        day, attached = now - now % 86400, set()
        with open(f"{self.run}/wire", errors="replace") as wire:
            for line in wire:
                if found := re.match(r"\[ *(\d+)\.(\d+)\] *(.*)", line):
                    low = int(found[1]) * 1000 + int(found[2])
                    at = ((int(now * 1e6) - low) // 2**32 * 2**32 + low) / 1e6
                elif found := re.match(r"\[(\d\d):(\d\d):(\d\d\.\d+)\] *(.*)()", line):
                    at = day + int(found[1]) * 3600 + int(found[2]) * 60 + float(found[3])
                    found = [None, None, None, found[4]]
                else:
                    continue
                at += self.to_monotonic
                what = re.sub(r"\{.*?\} *", "", found[3])
                if one := re.search(r"-> wl_surface[@#](\d+)\.attach\((.*?),", what):
                    if "nil" not in one[2] and "null" not in one[2]:
                        attached.add(one[1])
                elif one := re.search(r"-> wl_surface[@#](\d+)\.commit\(", what):
                    if one[1] in attached:
                        attached.discard(one[1])
                        self.frames.append(at)
                elif re.search(r"wl_keyboard[@#]\d+\.key\(\d+, \d+, \d+, (1|Pressed)", what):
                    self.pressed.append(at)
                elif re.search(r"wl_pointer[@#]\d+\.axis\(", what):
                    self.turned.append(at)
        with open(f"{self.run}/started") as started:
            self.started = float(started.read()) + self.to_monotonic

    def read_samples(self):
        """When each `period` of instructions was done, and by whom. What stands for the graphics card, the renderer
        in software and the code that it makes, is counted apart."""
        kinds = subprocess.run(["perf", "report", "--stats", "-i", f"{self.run}/perf.data"], capture_output=True, text=True).stdout
        self.held = sum(int(n) for n in re.findall(r"\bTHROTTLE events: +(\d+)", kinds))
        told = subprocess.run(["perf", "script", "-i", f"{self.run}/perf.data", "-F", "comm,pid,tid,time,ip,dso"], capture_output=True, text=True).stdout
        self.samples, self.of_window, self.who = [], [], {}
        for line in told.splitlines():
            found = re.match(r" *(.*?) +(\d+)/(\d+) +(\d+\.\d+): +[0-9a-f]+ \((.*)\)$", line)
            if not found or found[1] in ("bwrap", "bash", "perf"):
                continue
            card = found[1].startswith("llvmpipe") or re.search(r"libvulkan_|libLLVM|libgallium|perf-\d+\.map", found[5]) is not None
            self.samples.append((float(found[4]), card))
            if found[1] == self.name and found[2] == found[3] and not card:
                self.of_window.append(float(found[4]))
            key = (found[1], os.path.basename(found[5]), card)
            self.who[key] = self.who.get(key, 0) + self.period / 1e6

    def work(self, start, end):
        """Millions of instructions of the program, and of the threads that draw for the graphics card."""
        inside = [card for at, card in self.samples if start <= at < end]
        return (len(inside) - sum(inside)) * self.period / 1e6, sum(inside) * self.period / 1e6

    def quiet_from(self, start, end):
        """The end of the last tenth of a second in which the program did more than drawing a frame: 25 million
        instructions."""
        bins = {}
        for at, card in self.samples:
            if start <= at < end and not card:
                bins[int((at - start) * 10)] = bins.get(int((at - start) * 10), 0) + 1
        busy = [i for i, count in bins.items() if count * self.period > 25e6]
        return (max(busy) + 1) / 10 if busy else 0.0


def waits(session, start, end):
    """The time from each key to the frame after it, in milliseconds."""
    out = []
    for at in session.pressed:
        if start <= at < end:
            after = next((f for f in session.frames if f > at), None)
            if after is not None and after - at < 2:
                out.append((after - at) * 1000)
    return out


def opened(program, vault, home, patience):
    s = Session(program, vault, home)
    s.rest(patience)
    s.mark("rested")
    memory = s.memory()
    return s, memory


def start_figures(s, memory):
    end = s.marks["rested"]
    first = next(iter(s.frames), None)
    if first is None:
        raise RuntimeError(f"no frame: {s.run}")
    until = s.quiet_from(s.started, end)
    before = [f for f in s.frames if f < end]
    out = {"first frame, ms": (first - s.started) * 1000, "first frame, thread of the window, M": len([at for at in s.of_window if at < first]) * s.period / 1e6,
           "first frame, all threads, M": s.work(s.started, first)[0], "all read, s": until,
           "last frame, s": before[-1] - s.started, "all read, M": s.work(s.started, end)[0], "all read, drawing, M": s.work(s.started, end)[1]}
    return out | {f"rest {k}, MB": v for k, v in memory.items()}


def open_note(s, name):
    s.keys("-M", "ctrl", "-k", "k", "-m", "ctrl", "-s", "500", "-d", "30", name, "-s", "900", "-k", "Return", "-s", "2500")


def typed(s, label, *place):
    """Types forty letters where PLACE leads, one each 120 ms. A press on the title gives it the keyboard."""
    s.point("move 300 72\nwait 200\nclick left\nwait 500\n")
    s.keys(*place, "-s", "700")
    s.mark("from")
    s.keys("-d", "120", LETTERS)
    s.mark("typed")
    s.rest(4)
    s.mark("to")
    return dict(s.marks), label


def letter_figures(s, marks, label):
    keys = [at for at in s.pressed if marks["from"] <= at < marks["typed"]]
    count, first, last = len(keys), keys[0], keys[-1] + 0.12
    own, card = s.work(first, last)
    found = waits(s, first, last)
    return {f"{label}, letters": count, f"{label}, a letter, M": own / count, f"{label}, a letter, drawing, M": card / count,
            f"{label}, to its frame, ms": statistics.median(found), f"{label}, frames a letter": len([f for f in s.frames if first <= f < last]) / count,
            f"{label}, once it stopped, M": s.work(last, marks["to"])[0]}


def part_start(program, vault, home, which):
    s, memory = opened(program, vault, home, 25 if which == "cold" else 10)
    s.close()
    out = {f"{which}, {k}": v for k, v in start_figures(s, memory).items()}
    return s, out


def part_note(program, vault, home, name, label):
    s, _ = opened(program, vault, home, 10)
    s.mark("open")
    open_note(s, name)
    s.rest(3)
    memory = s.memory()
    top = typed(s, f"{label}, top", "-M", "ctrl", "-k", "Home", "-m", "ctrl", "-s", "300", "-k", "End")
    s.keys("-M", "ctrl", "-k", "Home", "-m", "ctrl", "-s", "500")
    end = typed(s, f"{label}, end", "-M", "ctrl", "-k", "End", "-m", "ctrl")
    s.close()
    return s, letter_figures(s, *top) | letter_figures(s, *end) | {f"{label} open, {k}, MB": v for k, v in memory.items()}


def part_scroll(program, vault, home):
    s, _ = opened(program, vault, home, 10)
    open_note(s, LARGE)
    s.rest(2)
    s.point("move 420 300\nwait 300\n")
    s.mark("from")
    s.point("move 420 301\nwait 500\n" + "wheel 0 1\nwait 60\n" * 60 + "wait 1200\n")
    s.mark("to")
    s.close()
    turns = [at for at in s.turned if s.marks["from"] <= at < s.marks["to"]]
    first, last = turns[0], turns[-1] + 0.6
    own, card = s.work(first, last)
    frames = [f for f in s.frames if first <= f < last]
    gaps = [(b - a) * 1000 for a, b in zip(frames, frames[1:])]
    return s, {"scroll, a notch, M": own / 60, "scroll, a frame, M": own / len(frames), "scroll, a frame, drawing, M": card / len(frames),
               "scroll, frames": len(frames), "scroll, between frames, ms": statistics.median(gaps)}


def part_palette(program, vault, home):
    s, _ = opened(program, vault, home, 10)
    s.keys("-k", "Escape")
    s.mark("from")
    s.keys("-M", "ctrl", "-k", "k", "-m", "ctrl", "-s", "900")
    s.mark("shown")
    s.keys("-d", "150", "note 7731")
    s.mark("typed")
    s.rest(1)
    s.mark("to")
    s.close()
    call = [at for at in s.pressed if s.marks["from"] <= at < s.marks["shown"]][-1]
    keys = [at for at in s.pressed if s.marks["shown"] <= at < s.marks["typed"]]
    own, card = s.work(keys[0], keys[-1] + 0.3)
    return s, {"palette, opening, M": s.work(call, call + 0.8)[0], "palette, to its frame, ms": waits(s, call, call + 0.001)[0],
               "palette, a letter, M": own / len(keys), "palette, a letter, drawing, M": card / len(keys), "palette, a letter to its frame, ms": statistics.median(waits(s, keys[0], keys[-1] + 0.01))}


def part_search(program, vault, home, query, label):
    s, _ = opened(program, vault, home, 10)
    s.keys("-M", "ctrl", "-M", "shift", "-k", "f", "-m", "shift", "-m", "ctrl", "-s", "900")
    s.mark("from")
    s.keys("-d", "150", query)
    s.mark("typed")
    s.rest(4)
    s.mark("to")
    if shown := os.environ.get("BENCH_PICTURES"):
        subprocess.run(["grim", f"{shown}/{s.name}-{label}.png"], env=s.env)
    s.close()
    keys = [at for at in s.pressed if s.marks["from"] <= at < s.marks["typed"]]
    until = s.quiet_from(keys[-1], s.marks["to"])
    return s, {f"{label}, all letters, M": s.work(keys[0], s.marks["to"])[0], f"{label}, answered after the last, s": until}


PARTS = {
    "cold": lambda p, v, h: part_start(p, v, h, "cold"), "warm": lambda p, v, h: part_start(p, v, h, "warm"),
    "small": lambda p, v, h: part_note(p, v, h, SMALL, "200 lines"), "large": lambda p, v, h: part_note(p, v, h, LARGE, "10,000 lines"),
    "scroll": part_scroll, "palette": part_palette,
    "common": lambda p, v, h: part_search(p, v, h, COMMON, "common"), "rare": lambda p, v, h: part_search(p, v, h, RARE, "rare"),
}


def rewind(home, vault, source):
    """Has each part start as the first opening left things: no note is open, and what was typed is gone."""
    for name in os.listdir(f"{home}.after"):
        shutil.rmtree(f"{home}/{name}")
        shutil.copytree(f"{home}.after/{name}", f"{home}/{name}", symlinks=True)
    for name in LONG:
        shutil.copy2(f"{source}/{name}.md", f"{vault}/{name}.md")


def measure(source, out, programs, rounds, only):
    base = tempfile.mkdtemp(prefix="bench-app-", dir=os.environ.get("TMPDIR"))
    try:
        for turn in range(rounds):
            for name, program in programs if turn % 2 == 0 else programs[::-1]:
                home, vault = f"{base}/{name}-{turn}", f"{base}/{name}-{turn}/vault"
                os.makedirs(home)
                subprocess.run(["cp", "-a", "--reflink=auto", source, vault], check=True)
                subprocess.run(["grep", "-rqF", "no note has these words", vault])
                for part in (["cold"] + [p for p in only if p != "cold"]):
                    if part != "cold":
                        rewind(home, vault, source)
                    session, found = PARTS[part](program, vault, home)
                    load = os.getloadavg()[0]
                    with open(out, "a") as lines:
                        lines.write(json.dumps({"program": name, "round": turn, "part": part, "load": round(load, 1), "held": session.held, **found}) + "\n")
                    print(f"{name} {part} (load {load:.0f}): " + ", ".join(f"{k.split(', ', 1)[1]} {v:.1f}" for k, v in found.items()), flush=True)
                    session.discard()
                    if part == "cold":
                        shutil.copytree(home, f"{home}.after", ignore=lambda at, names: ["vault"] if at == home else [], symlinks=True)
                shutil.rmtree(home)
                shutil.rmtree(f"{home}.after")
    finally:
        shutil.rmtree(base, ignore_errors=True)


def table(path):
    lines = [json.loads(line) for line in open(path)]
    names = list(dict.fromkeys(line["program"] for line in lines))
    keys = list(dict.fromkeys(k for line in lines for k in line if k not in ("program", "round", "part", "load", "held")))
    print("| | " + " | ".join(names) + " |\n|---|" + "---:|" * len(names))
    for key in keys:
        cells = []
        for name in names:
            found = [line[key] for line in lines if line["program"] == name and key in line]
            cells.append(f"{statistics.median(found):.1f} ({min(found):.1f} to {max(found):.1f}, {len(found)})" if found else "")
        print(f"| {key} | " + " | ".join(cells) + " |")
    print(f"load {min(line['load'] for line in lines)} to {max(line['load'] for line in lines)}")
    print(f"times that the kernel held the count back: {sum(line['held'] for line in lines)}")


def main(args):
    if args[:1] == ["make"] and len(args) in (2, 3):
        return make(args[1], int(args[2]) if len(args) == 3 else 10_000)
    if args[:1] == ["table"] and len(args) == 2:
        return table(args[1])
    if args[:1] != ["measure"] or len(args) < 4:
        sys.exit(__doc__)
    rounds, only, programs = 5, list(PARTS), []
    rest = iter(args[3:])
    for one in rest:
        if one == "--rounds":
            rounds = int(next(rest))
        elif one == "--only":
            only = next(rest).split(",")
        else:
            programs.append(tuple(one.split("=", 1)))
    measure(args[1], args[2], programs, rounds, only)


if __name__ == "__main__":
    main(sys.argv[1:])
