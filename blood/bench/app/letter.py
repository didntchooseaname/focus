"""letter.py make VAULT | measure VAULT OUT.json ROUNDS NAME=PROGRAM..: what a letter costs in notes that have tables and searches among their words. The parts of bench/app/run.py do the work."""
import importlib.util, json, os, random, sys, tempfile, shutil, subprocess
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), "run.py")
spec = importlib.util.spec_from_file_location("bench_run", R); run = importlib.util.module_from_spec(spec); sys.dont_write_bytecode = True; spec.loader.exec_module(run)
TABLE = "```base\nfilters: file.hasTag(\"kind3\")\nviews:\n  - type: table\n    name: Kinds\n    order: [file.name, date, tags]\n    sort:\n      - property: date\n        direction: DESC\n```\n"
EMBED = "![[Kinds.base]]\n"
QUERY = "```query\norchard quartz\n```\n"
RARE = "```query\n7731\n```\n"
NOTES = {"Zebra plain": [], "Zebra tables": [TABLE, EMBED], "Zebra searches": [QUERY, RARE], "Zebra all": [TABLE, QUERY, EMBED, RARE]}
def make(folder):
    run.make(folder)
    with open(f"{folder}/Kinds.base", "w") as out: out.write(TABLE.split("\n", 1)[1].rsplit("```", 1)[0])
    rng = random.Random(11); words = run.long_note(rng, 200)
    for name, blocks in NOTES.items():
        head, rest = words.split("\n", 1)
        with open(f"{folder}/{name}.md", "w") as out: out.write(head + "\n\n" + "\n".join(blocks) + rest)
def part(name):
    def go(program, vault, home):
        s, _ = run.opened(program, vault, home, 10); run.open_note(s, name); s.rest(4)
        if shown := os.environ.get("BENCH_PICTURES"): subprocess.run(["grim", f"{shown}/{name}.png"], env=s.env)
        top = run.typed(s, name, "-M", "ctrl", "-k", "Home", "-m", "ctrl", "-s", "300", "-k", "End")
        if shown: subprocess.run(["grim", f"{shown}/{name}-after.png"], env=s.env)
        s.close(); return s, run.letter_figures(s, *top)
    return go
run.LONG = {name: 0 for name in NOTES} | {"Kinds": 0}
def rewind(home, vault, source):
    for name in os.listdir(f"{home}.after"):
        shutil.rmtree(f"{home}/{name}"); shutil.copytree(f"{home}.after/{name}", f"{home}/{name}", symlinks=True)
    for name in NOTES: shutil.copy2(f"{source}/{name}.md", f"{vault}/{name}.md")
run.rewind = rewind
run.PARTS = {"cold": run.PARTS["cold"]} | {name: part(name) for name in NOTES}
if sys.argv[1] == "make": make(sys.argv[2])
elif sys.argv[1] == "table": run.table(sys.argv[2])
else: run.measure(sys.argv[2], sys.argv[3], [one.split("=", 1) for one in sys.argv[5:]], int(sys.argv[4]), list(NOTES))
