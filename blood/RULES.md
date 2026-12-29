# How Focus is written

Focus is written in Blood, to get the most out of it: where Blood has a way, a package, a type or an algorithm, take it. The versions up to 0.6.0 were in Rust, and their source is in the history of the repository (`git show v0.6.0`). The sections "What differs from the Rust version" of the packages compare with them.

## Layout

- `focus/NAME/` is the package `focus.NAME`, in the namespace `focus.NAME`. `focus.text` holds what several packages need about words.
- `pkg/ui`, `pkg/abi`: Blood's own packages, patched (`pkg/FOCUS-PATCHES.md`). Everything else of Blood comes with a `Dep` that has a `source`, which `tools/pin.py` writes, then `blood pkg lock`.
- Fixtures, templates and tables a package needs are in its own folder, with their license.
- One file per subject, tests beside it in `NAME_tests.blood`.

## Rules

- Follow the whole of https://github.com/anomalyco/blood/tree/dev/skills/blood to the letter: `SKILL.md`, `references/`, `examples/`, and the style and naming guides they send to (`blood guide style`, `blood guide naming`). Where older code or this file says otherwise, the guide wins, but for the comments. `tools/blood_rules.py [PATH]` checks what a script can and `blood lint` does not: `pub` or `priv` on every item and field, `{ x => .. }` closures, no failure dropped by `_`, scoped groups in a view, no silent clone. `blood-lint.json` turns the naming rules on.
- Enums for states, services in `needs`, failures in `fails`, comprehensions, no flags as `bool` parameters. Look for a package or a function of `std` before writing one: `bind` is the binary codec, `std.json` reads JSON, `std.path.join` joins paths.
- What belongs to the user does not change: notes are never altered beyond the edit asked for, and the vaults, the settings, the history and the synced files that exist are read, or converted without loss. Caches and indexes are free to change.
- A test says something about what the user gets. Prove the rest with what Blood has: `pkg/verify` for properties and models, `std.sim` and `Tasks.Deterministic` for what runs at the same time, contracts (`requires`, `ensures`), refined types and `linear` for what must not be written at all.
- Use what only Blood gives: compile-time tables, derives, services in place of mocks, views and arenas in hot paths, SIMD, structured concurrency, `@budget(max_heap_allocs: 0)` on what has to be free of allocations, springs and shared elements in the interface.
- Text from a vault, a server or a file is hostile: no trap may be reachable from it. Bound recursion, check offsets, use `std.SecureMap` for its keys.
- No comment in the code, whatever its language, but the `SAFETY` note of unsafe code: names say it. What a reader has to know is in the README of the package.
- No `%` between two `f64` in a program: it calls `fmod`, and one that is built with a new glibc asks for 2.38 (`tools/package.sh` refuses it). `rest_of` of `focus.bases` does the same.
- If Blood lacks something, write it here. If a package of Blood is wrong, copy it to `pkg/`, fix it there and describe the change in `pkg/FOCUS-PATCHES.md`.

## Commands

From this folder, in `nix develop ..`:

```sh
blood check focus/NAME && blood test focus/NAME && blood lint focus/NAME
blood map --sig 'std.text.*'     # signatures; also a package of Blood
blood guide TOPIC                # language, ownership, effects, traps, perf, ...
```

`blood test` builds without optimization, `blood build` with. Measure with `blood bench` or a built program, never with a test.

## What the ownership checker wants

- A slice of a `str` is a view. Kept in a struct, returned or sent away it needs `.clone()`: `l.source[a..b].clone()`.
- A binding of `is` or of `let .. else` is a copy of the place it looks at. `if x is .Some(y) { y.push(..) }` is refused, but after `let .Some(y) = x else { .. }` a change of `y` builds and is lost. Take the value with `std.mem.take(mut x)`, change it, and put it back.
- A cancel of a scope ends the `Channel.recv` and `send` that wait in it: they answer that the channel is closed. A `std.tasks.CancelSource` is no scope, so what waits for an answer has to look at it from time to time.
- Two slices of a `str` in one expression whose owner is also moved there are refused (`live_view`). Put the split in a function that borrows the text.
- `.Variant(x)` needs an expected type: annotate the `let` (`let p: Pattern = match ..`).
- `Vec.get`, `Vec.pop`, `split_once`, `find` raise `NotFound`; they do not give an `Option`. `(try v.pop()).ok() is .Some(x)` gives one. `v.get_view(i)` does.
- A list read front to back while its items are taken: reverse it once, then `pop`.
- `x - 1` on an empty length traps. Test for empty first.
- `Show` writes the type: `Field.Tag`, not `Tag`.
- `ui.FACE_USER` (16) is the first slot a font file can take.
- `std.text.Char` is a `u32` with a condition: `let c: u32 = next.c` widens it, `std.text.Char(c)` narrows it. There is no `.to_u32()`.
- `match (move a, move b)` gives views of both. Test one side with `is`, return early, then `match move a`.
- Names are always whole: `focus.kit.Tokens`, never `kit.Tokens`. Two files of a package share one namespace, `priv` functions included.
- In a view, `v.row(key, box) { mut v => .. }`. A helper that wraps a group takes `body: (mut ui.View<Msg>) -> ()` last and calls it inside the block; nothing outside `pkg/ui` calls `open_row` or `end`.
- A private type of one file is `Owner.Companion`. One that two files share has a name without a dot (`PartView`): a private companion is not seen from another file.
- A `for` lends each element for one turn. A list of views that leaves the function is filled over the index: `for i in 0..n { views.push(view_of_part(p.parts[i])) }`.
- `bind.Pack.unpack` needs to know its type from a return: put it in a function that returns it.
- A function `Type.make` that is called by its whole name (`App.new(..)`) and its type are `pub`, in the package too: a private one is not found.
- What `mut a.x` lends to a call cannot be read by a closure of that call (`with_page(mut a.tabs) { mut page => page.f(a.ops) }`): give it as an argument, or take the value out, change it and put it back.
- The names of types, free functions and test helpers are one for the whole package, its test files included.
- `blood test` waits for ever without a word when a definition is refused: run `blood check` first.
- A package that reaches `.Fs` or `.Scheduler` says so in `caps`; so does each `Dep` on it, and the package that has the `Dep`.

## The version of Blood

The compiler and `std` are those of the last release. `workspace.blood` names it (`toolchain`), and `README.md`, `NOTICE` and `nix/package.nix` say it again, which `tools/check.sh versions` compares. The packages of Blood follow its branch `dev` between two releases, as long as they build with that compiler: `tools/pin.py COMMIT` writes the commit in each `Dep`, `tools/pin.py release` goes back to the tag of the compiler, and `package.lock` keeps what it was. `pkg/ui`, `pkg/abi` and `pkg/zip` are of the same commit, which `tools/upstream.txt` says. To move to another release:

```sh
../tools/pin.py release && sed -i 's/toolchain: ".*"/toolchain: "X.Y.Z"/' workspace.blood && blood pkg update && blood pkg lock
```

Read its `UPGRADE.md`, merge `pkg/ui`, `pkg/abi` and `pkg/zip` with those of its tag, and write what is left of ours in `pkg/FOCUS-PATCHES.md`. A package that needs a newer `std` than the release waits for the next one.

## Random tests

A test that draws what it tries takes its seed: `test "..." (seed: u64)`, then `verify.TrialOptions { seed, trials: N }` or `std.rand.seeded(seed)`. `blood test` runs the seeds 0 to 7, always the same. Try others after a change of what they test: `blood test focus/NAME --seeds 1000:200`.
