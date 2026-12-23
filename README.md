<div align="center">

<picture>
  <source media="(prefers-color-scheme: light)" srcset="media/banner-light.svg">
  <img src="media/banner-dark.svg" alt="Focus" width="100%">
</picture>

**Focus opens your Markdown notes and Obsidian vaults.**

Your Obsidian vault in a native application: the same Markdown files, drawn without a web view.

[![CI](https://img.shields.io/github/actions/workflow/status/didntchooseaname/focus/ci.yml?branch=main&style=flat-square&label=ci&labelColor=303033)](https://github.com/didntchooseaname/focus/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/didntchooseaname/focus?style=flat-square&label=release&color=0b0b0c&labelColor=303033)](https://github.com/didntchooseaname/focus/releases/latest)
[![License: AGPL-3.0-or-later](https://img.shields.io/badge/license-AGPL--3.0--or--later-0b0b0c?style=flat-square&labelColor=303033)](LICENSE)
[![Rust edition 2024](https://img.shields.io/badge/rust%20edition-2024-0b0b0c?style=flat-square&labelColor=303033)](Cargo.toml)
[![Platform: Linux, Windows builds untested](https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20untested-0b0b0c?style=flat-square&labelColor=303033)](#state-of-the-project)
[![Display server: Wayland tested, X11 untested](https://img.shields.io/badge/display-Wayland%20tested%2C%20X11%20untested-0b0b0c?style=flat-square&labelColor=303033)](#state-of-the-project)
[![Interface: English, French, Arabic, Chinese](https://img.shields.io/badge/interface-en%20%7C%20fr%20%7C%20ar%20%7C%20zh--CN-0b0b0c?style=flat-square&labelColor=303033)](#languages)

</div>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="media/hero-light.png">
  <img src="media/hero-dark.png" alt="A note in Reading view with the file tree on the left and the outline on the right, Dark theme" width="100%">
</picture>

Focus opens an Obsidian vault as it is and draws it on the GPU, in Rust, without a web view. Search, the graph, an assistant and a server for your agents come with it. Close Focus, open Obsidian on the same folder, and your notes are where you left them.

## Why Focus

### Your notes stay files

A vault is a folder of Markdown files, and Focus keeps it one: it converts nothing, and opening a vault creates nothing in it. Links resolve by Obsidian's rules, and embeds, callouts, frontmatter, Bases tables and Mermaid diagrams render. Focus can sync a vault itself through a private git repository on GitHub, Forgejo or Gitea; Syncthing, git and Obsidian Sync keep working on the folder too, and Focus recognizes their conflict copies. Before a write replaces a note, the previous text is kept outside the vault as a version, at most one every 5 minutes.

### No browser inside

Obsidian, Logseq, Joplin and the Notion desktop application each run in Electron, a copy of Chromium shipped with the application. Focus is a Rust program that draws its interface with GPUI, the toolkit of the Zed editor. A key press is drawn in 2.2 ms, and in 3.7 ms in a note of 10,000 lines. With a note on screen and the editor not focused, the window draws no frame until something changes.

### Search for large vaults

A trigram index kept on disk finds a word among 100,000 notes in 5.0 ms at the median. Queries take `"phrases"`, `OR`, `-exclusions`, `/regex/` and filters on tags, paths, headings, tasks and properties, and a replace runs across the whole vault. With its cache, a vault of 100,000 notes can be searched 659 ms after launch. The index is built in the background: notes can be opened and found by name as soon as their files are read, and a search typed before the index is ready waits for it rather than returning part of the results.

### An assistant you control

You choose the model: DeepSeek, OpenCode (pay as you go or the Go subscription), OpenAI, Anthropic, or one on your own machine through Ollama, LM Studio or vLLM. With DeepSeek and OpenCode the reasoning effort (none, low, high, max) is picked beside the prompt box. Secrets are masked before a request leaves, the notes sent are shown as chips, and a write the model proposes waits for your confirmation. When an answer uses all its tool steps, the model is asked to answer with what it found, and tool calls it still writes as text are never shown. One switch in the settings turns every AI feature off.

### Your agents in your vault

`focus-mcp` gives Claude Code, Codex CLI, Gemini CLI, Cursor and any other Model Context Protocol client the tools to search, read and write your notes, without a Focus window open. It is read only until you pass `--write`, and a write can carry the version of the note the agent read: if the note changed since, the write is refused.

### A pentest notebook in the same vault

Ops mode keeps an engagement as Markdown next to your notes: hosts imported from nmap, findings imported from Burp Suite or written by hand and scored with CVSS 3.1 and 4.0, credentials, a timestamped journal, checklists, and a timer that can be paused. Variables in the Exegol convention fill the commands of any note, so the notes you already have become your command library. The report comes out as Markdown, HTML or PDF, or goes to SysReptor.

### Nothing to sign up for

Focus needs no account and sends no telemetry. It makes no network call at launch unless you turn update offers on, and an update replaces nothing until its minisign signature and checksum are verified. The source is public under the AGPL: anyone can read what the application does with your notes.

## Focus and Obsidian

Both open the same folder, so you do not have to choose: Focus on the desktop, Obsidian on the phone, one vault between them.

| | Focus | Obsidian |
|---|---|---|
| Notes | A folder of Markdown files | The same folder |
| Interface | Native, Rust, drawn on the GPU | Electron (Chromium and Node.js) |
| Source code | Public, AGPL-3.0-or-later | Closed |
| Assistant | Built in: DeepSeek, OpenAI, Anthropic or a local model; one switch turns it off | None built in; community plugins |
| Access for agents | `focus-mcp`, an MCP server shipped with Focus, read only by default | Obsidian CLI (desktop 1.12.4, February 2026) or community MCP plugins |
| Penetration tests | Ops mode | Templates and community plugins |
| Systems | Linux; Windows builds, never run on Windows yet | Windows, macOS, Linux, iOS, Android |
| Extensions | None | Community plugins and themes |
| Canvas | Read for its links, not drawn | Drawn and edited |
| Sync | [Built in, through a private git repository on GitHub, Forgejo or Gitea](#sync-through-git), or any tool that syncs a folder | Obsidian Sync (paid) or any tool that syncs a folder |
| Price | Free | Free; Sync, Publish and a commercial license are paid options |

Obsidian is the better choice when you need a phone, macOS, canvases or a workflow built on plugins.

## Other notes applications

Logseq in its database version, Joplin and Notion keep notes in a database: SQLite on your disk for the first two, Notion's servers behind an account for the third. Getting the notes out of them takes an export. CherryTree, common for pentest notes, stores a notebook in its own SQLite or XML format. A Focus vault is plain files: `grep`, git, a backup and any editor read them as they are.

## Performance

Measured on 2026-12-10 with the release build of commit 6a2720119f, on an AMD Ryzen 7 5800X 8-Core Processor with an NVIDIA GeForce RTX 3070 under Hyprland, output at 60 Hz. A key press in the Live view, where a note is edited as it is drawn, reaches the screen in 2.2 ms at the median, 3.7 ms in a note of 10,000 lines. A note of 10,000 lines opens in 1.2 ms. A word is found among 100,000 notes in 5.0 ms. The window is on screen 216 ms after launch at the latest, whatever the size of the vault. With a note shown and nothing focused, the window draws 0 frames and uses 30 ms of processor time in 30 s.

<picture><source media="(prefers-color-scheme: light)" srcset="media/bench-latency-light.svg"><img src="media/bench-latency-dark.svg" alt="Bar chart of the time from a key press to the presented frame in the Live view, a block opened as source and the Edit view, for notes of 200 and 10,000 lines, median and 95th percentile"></picture>

<picture><source media="(prefers-color-scheme: light)" srcset="media/bench-search-light.svg"><img src="media/bench-search-dark.svg" alt="Bar chart of full-text search latency for one term: median, 95th and 99th percentile, for vaults of 1,000, 10,000 and 100,000 notes"></picture>

<picture><source media="(prefers-color-scheme: light)" srcset="media/bench-startup-light.svg"><img src="media/bench-startup-dark.svg" alt="Bar chart of median startup time by vault size, window shown, first frame and vault ready, without and with the index cache"></picture>

What costs more: a key press in the Edit view, the Markdown source, takes 3.2 ms, and 11.1 ms in a note of 10,000 lines; at 100,000 notes Focus holds 387 MiB of private memory with one note open, against 50.0 MiB at 1,000 notes; the graph layout takes 4,054 ms to settle; without its index cache the vault is ready after 2,422 ms instead of 652 ms. The vaults are generated with a fixed seed, the page cache of the system was warm, and no other application was measured. `tools/bench/run.sh --full` measures again and writes every figure with its percentiles to `docs/BENCHMARKS.md`.

## Screenshots

All images are taken with `tools/shot.sh` on a copy of `fixtures/demo-vault`, an invented vault of 82 notes in English (a penetration test team's method notebook and one demonstration engagement), in 1600 x 1000 pixels. They are produced by `tools/shots/readme/run.sh`.

| | |
|---|---|
| <img src="media/live-block.png" alt="Live view: the note is rendered, and the paragraph under the caret shows its Markdown source"> | <img src="media/search.png" alt="Search panel in the left bar with the query tag:cvss severity and results grouped by note"> |
| Live view: a click opens the Markdown source of one block. | Search: operators, results grouped by note. |
| <img src="media/graph.png" alt="Graph tab with the notes of the demonstration vault as a cluster of linked nodes"> | <img src="media/note-tabs.png" alt="A note with tabs rendered from a tabs block, containing a code block and a callout"> |
| The graph of the vault. | Tabs inside a note. |
| <img src="media/ops.png" alt="Ops mode: engagement selector, variables and a journal panel with 20 entries next to a note"> | <img src="media/ops-findings.png" alt="Findings page of the demonstration engagement with five findings sorted by severity and the CVSS calculator"> |
| Ops mode: engagement, variables resolved in the code blocks of any note, journal. | Findings with the CVSS 3.1 and 4.0 calculator. |
| <img src="media/ops-hosts.png" alt="Hosts page of the demonstration engagement with four hosts, their systems, status and open ports"> | <img src="media/palette.png" alt="The palette with the query incident over a note"> |
| Hosts, with nmap import. | The palette: notes and commands. |
| <img src="media/settings.png" alt="Settings window on the Appearance section"> | <img src="media/arabic.png" alt="Interface in Arabic with the mirrored layout, showing an English note"> |
| Settings. | Arabic: mirrored layout; the direction of a paragraph follows its first strong character. |
| <img src="media/ai.png" alt="AI panel in the right bar: a question, the note read through a tool, and an answer with a table and a link"> | |
| The AI panel with a scripted client (no network): the context chip, the tool call and a streamed answer. | |

## What Focus does

- **Notes and Obsidian compatibility.** Opens a vault folder as it is: wiki links and Markdown links with Obsidian's resolution rules, embeds, callouts, footnotes, tags, `%%comments%%`, frontmatter, Mermaid, tabs and `<details>`, and Obsidian Bases (`.base`) as tables. Writes are atomic, autosaved 800 ms after the last key, and an external change to an open note is detected.
- **Views, tabs and groups.** Live, the default (the note is rendered, and a click on a block shows the source of that block), Edit (Markdown source) and Read. Tabs sit in one group or two side by side (`Ctrl \`); a note open in both groups is one document. Tabs, groups and widths are restored at launch.
- **Note history.** Before a write replaces a note, the previous content is kept as a version if the last one is more than 5 minutes old, outside the vault (`~/.local/share/focus/history/`, 14 days and 200 MB per vault by default). "Versions" compares a version with the current text and restores it.
- **Daily notes.** "Open today's note" opens or creates the note of the day from its template, and a calendar in the left bar shows the month with the days that have a note (a dot when it has open tasks); a click or `Enter` on another day opens or creates its note the same way. The week starts with the language of the interface or with the day chosen in the settings.
- **Files.** Focus is offered in the "Open with" menu of a file manager for Markdown files and folders; a file outside any vault opens as a loose note, saved in place. Files and folders dropped on the tree, or pasted into it after a copy in a file manager, are copied into the vault without overwriting anything. `Ctrl C` in the tree puts notes and folders on the clipboard for a file manager, and an item dragged out of the tree is copied to the application under the pointer (Wayland only).
- **Search.** A persistent trigram index with `"phrase"`, `a OR b`, `-excluded`, `/regex/`, `tag:`, `path:`, `file:`, `title:`, `heading:`, `task:` and `prop:`, replace across the vault, and a fuzzy palette (Ctrl K). Search by meaning, off by default, finds notes by what they say with an embeddings model on your own machine (Ollama, LM Studio or a llama.cpp server): Focus refuses any address that is not on the machine, and the vectors stay in its cache, outside the vault.
- **Sync.** A vault syncs through a private git repository on GitHub, Forgejo, Gitea or any git server: when it opens, at an interval, after a pause in your changes, on demand and when Focus closes. A note changed on two devices keeps your text and gets the other version in a copy to merge in "Versions"; many deletions at once wait for your answer; every version the sync replaces is kept in "Versions".
- **Graph.** The whole vault, and a local graph in the right bar.
- **Assistant.** DeepSeek, OpenCode, OpenAI, Anthropic, Ollama, LM Studio, vLLM or any server of the OpenAI chat completions format, with streaming, reasoning, tool calls and assisted search. Secrets are masked before anything is sent, the context sent is shown as chips, and every write proposed by the assistant waits for confirmation. One switch in the settings turns every AI feature off.
- **MCP server and agents.** `focus-mcp` serves the vault to Claude Code, Codex CLI, Gemini CLI, Cursor and other clients, read only by default.
- **Ops mode.** Engagements and certification exams stored as Markdown (external, internal, web, red team, lab and exam), with a timer that can be paused. Hosts from an nmap scan, a text or CSV file, a paste or by hand, each with its proofs and flags. Findings with CVSS 3.1 and 4.0 calculators and CWE identifiers, edited in place. The issues of a Burp Suite XML export become findings, one per issue type and host, with each location, request and response under Evidence; a second import adds only what is new, and the XML is read with entities refused. A picture or any other file pasted or dropped into a finding is saved in the engagement's `Evidence/<finding>/` folder, named by date and time, and linked at the cursor or in the Evidence section. Credentials that can set the variables, a timestamped journal, checklists, and a command library taken from the code blocks of your own notes, with variables in the Exegol convention resolved in any note. Reports are assembled in Markdown, HTML and PDF, and an engagement exports to SysReptor.
- **Platforms.** Wayland and X11 in one binary, chosen at run time.
- **Import and export.** Import of `.md`, `.txt`, `.html`, folders, zip archives and Notion exports. Export of a note to standalone HTML, Markdown and PDF, and of a folder or a vault to zip.
- **Languages.** English, French, Arabic (mirrored layout) and Simplified Chinese; a folder of your own translations can add or replace texts.

## State of the project

Checked on 2026-11-15 by running the release build of f586837 from `tools/shot.sh` on a virtual Wayland output: 23 scripted runs, among them typing, Live editing, undo, tab groups, note versions, files from outside, open with, fullscreen, Ops dialogs and variables, and scrolling.

Looked at in the screenshots above: the file tree, note tabs, Read and Live views, search, the graph, the Ops sidebar and journal panel, the settings window and the mirrored Arabic layout. The other features are covered by the tests of each crate.

Not verified:

- X11 was never launched. The binary contains both backends, and the code that sets the window class was read but not run.
- No AI provider was called with a real key or server. The clients are tested against a local test server, and the AI panel was run with a scripted client only.
- Dragging an item out of the tree was not run against a compositor: the scripted runs inject their events into the application, and none holds a real button.
- Fullscreen under Hyprland on a physical screen: the run passes on the virtual output only.
- The Arabic and Chinese translations are not reviewed by native speakers.
- A second user account, a locked or missing system keyring, the PDF export, the download of remote images and the zip import of a hostile archive were not tested.

Every push runs `.github/workflows/ci.yml`: formatting, clippy with warnings denied, the tests of the workspace, the text checks of `tools/check.sh`, a dependency audit and a type check of both Windows targets. The scripted interface runs need a Hyprland session and stay on the development machine. The Windows builds were never started on Windows.

## Install

Each [release](https://github.com/didntchooseaname/focus/releases/latest) carries four files, `SHA256SUMS.txt` and its signature:

| System | File | Use |
|---|---|---|
| Linux x86_64 | `Focus-<version>-x86_64.AppImage` | `chmod +x` the file and run it |
| Linux x86_64 | `focus-<version>-linux-x86_64.tar.gz` | `focus`, `focus-mcp`, the desktop entry and the icon, to install as shown under "Build and run" |
| Windows x64 | `focus-<version>-windows-x64.zip` | `focus.exe` and `focus-mcp.exe`, unsigned |
| Windows 11 on ARM64 | `focus-<version>-windows-arm64.zip` | the same, for ARM64 |

The Linux files are built on Ubuntu 22.04 and need glibc 2.35 or newer, a Wayland compositor or an X server and a Vulkan capable driver. The AppImage carries libxkbcommon; fontconfig and the Vulkan loader come from the system. `focus --version` prints the version.

A release is published from `main` when the commits since the last one hold a feature, a fix, a performance change or a breaking change; its number comes from those commit types (`tools/release.py`).

`SHA256SUMS.txt.minisig` is the [minisign](https://jedisct1.github.io/minisign/) signature of the list of sums, made with the key of `assets/release.pub`. To check a download by hand:

```
minisign -Vm SHA256SUMS.txt -p assets/release.pub
sha256sum --check --ignore-missing SHA256SUMS.txt
```

### Nix

The repository is a flake for x86_64-linux. It builds `focus` and `focus-mcp` from source with the latest stable Rust of [rust-overlay](https://github.com/oxalica/rust-overlay), since GPUI needs Rust 1.100 and nixpkgs has 1.99:

```
nix run github:didntchooseaname/focus
nix profile add github:didntchooseaname/focus
nix run github:didntchooseaname/focus#focus-mcp -- --vault <path>
```

No binary cache serves it: the first run compiles the workspace, 17 min with two cores on the development machine (2026-12-05). It is built with [crane](https://github.com/ipetkov/crane): the dependencies, the vendored GPUI included, are a derivation of their own, built again only when `Cargo.lock`, a manifest or `vendor/` changes, so a new commit compiles the workspace's crates alone. `nix flake check` also runs clippy (`-D warnings`) and rustfmt. `overlays.default` adds the package to nixpkgs as `focus-notes`. On NixOS the Vulkan driver comes from `hardware.graphics.enable = true`. Focus cannot replace files in the Nix store: leave "Offer updates" off and update with `nix profile upgrade --all`.

### Updates

Focus can offer its own updates. The first launch asks, the answer is off until you say yes, and Settings › General › "Offer updates" changes it. When on, Focus asks GitHub for the latest release 10 seconds after launch and every hour, and shows a banner with the running version, the new one, a link to the release notes and "Download". The release is offered only if its list of sums carries a valid signature of the release key; "Download" fetches the file of the package you run (the AppImage, the Linux archive, the Windows zip of your architecture), checks it against that list, replaces `focus` and `focus-mcp` where they are, and offers to restart. Nothing is replaced when a check fails. Where Focus cannot write its own folder, the banner says so and the release page has the files. A build from the sources takes its version from `git describe` (0.3.4 on the tag v0.3.4, 0.3.4+5.gabc1234 five commits later), so only a newer release is offered, and it is never replaced in place: its folder holds cargo's `.cargo-lock`, and the banner links to the release page instead.

## Build and run

Focus needs Rust 1.100 or later (rustc 1.100.1 was used) and the development files of fontconfig, libxcb, libxkbcommon and libxkbcommon-x11 with `pkg-config`. At run time it needs a Wayland compositor or an X server and a Vulkan capable driver. The package names depend on the distribution; the list comes from the dependency tree in `Cargo.lock` and from `ldd` on the binary.

```
cargo build --release -p focus -p focus-mcp
target/release/focus --vault <path to a vault>
```

For a build of your own, `cargo build --profile release-fast -p focus -p focus-mcp` writes `target/release-fast/focus` with thin link-time optimization and 16 code units instead of one. On an AMD Ryzen 7 PRO 4750U, a change in the app builds again in 2 min 29 s instead of 7 min 29 s with the release profile used for the published packages, and a change in `focus-core` in 3 min 10 s instead of 8 min. The binary is larger, 95.6 MB instead of 73.3 MB.

`tools/pgo.sh` builds `target/release/focus` from a profile of its use: it compiles Focus once to count the code that runs, plays `tools/pgo.focus` on a hidden Hyprland output, then compiles it again from those counts. It needs `llvm-profdata` (`rustup component add llvm-tools`) and took 51 min on the same laptop while it was busy with other work. `tools/pgo.sh target/pgo/<name>.profdata` builds from a profile already taken. Built in the Nix shell, the binary uses the loader of the system, so on NixOS it needs nix-ld. On the frame bench, without link-time optimization, most gestures then run 13 to 18 % fewer instructions. The published packages are not built this way.

The first build of the GPUI dependencies took 16 min 24 s with `-j 3` on the development machine (2026-11-12). Without `--vault`, Focus reopens the last vault it remembers, or shows the language and vault screens. `focus obsidian://open?vault=Work&file=Plan` follows an Obsidian address in the open vault (in the window already running, if any); one that writes asks first. `focus --capture "text"` (or `--capture -` to read the standard input) appends a line to the capture note of the settings, today's note by default, through the running window without raising it, or directly in the vault opened last; it opens no window, prints where the line went on the standard error and exits with 0 when written, 1 when the write failed and 2 when there was nothing to write or no vault. Focus does not register itself for `obsidian://` addresses. To choose it, write a desktop entry such as `~/.local/share/applications/focus-obsidian.desktop` with `Exec=focus %u`, `MimeType=x-scheme-handler/obsidian;` and `NoDisplay=true`, then run `xdg-mime default focus-obsidian.desktop x-scheme-handler/obsidian`. `./install-desktop.sh [vault]` registers a desktop entry for the built binary. The entry opens Markdown files and does not claim folders, so the file manager stays the program that opens them: open a folder as a vault with `focus <folder>` or the file manager's "Open with". To install by hand, with `focus.desktop` as a template that expects `focus` on the `PATH`:

```
install -Dm755 target/release/focus ~/.local/bin/focus
install -Dm644 assets/icons/focus.png ~/.local/share/icons/hicolor/256x256/apps/focus.png
install -Dm644 focus.desktop ~/.local/share/applications/focus.desktop
```

| Variable | Effect |
|---|---|
| `FOCUS_CONFIG_DIR` | settings folder; in script mode the only place settings are read and written |
| `FOCUS_CACHE_DIR` | root of the per-vault caches (default `$XDG_CACHE_HOME/focus`) |
| `DEEPSEEK_API_KEY` | API key; wins over the keyring and the key file |
| `FOCUS_SYNC_TOKEN` | access token of the sync; wins over the keyring |
| `FOCUS_GIT` | the git program the sync runs (default `git` on the `PATH`) |
| `FOCUS_PROFILE=1` | prints start-up timings |

Optional programs: a Chromium based browser on the `PATH`, which prints PDF exports with the layout of the HTML page (without one, Focus writes the PDF itself), `secret-tool` to keep the API key and the sync token in the system keyring, and `git` for the sync.

Tests and checks:

```
cargo test -j 3 -p focus-core -p focus-search -p focus-md -p focus-ai -p focus-ops -p focus-i18n -p focus-mcp -p focus-sync
cargo clippy --all-targets -j 3
```

The tests of `focus-sync` run git against local repositories. `tests/live.rs` runs two devices against a real server, conflicts and deletions included; it creates the repository and pushes to it, so it only runs when asked, on a scratch repository you delete after:

```
FOCUS_SYNC_LIVE_FORGE=forgejo FOCUS_SYNC_LIVE_SERVER=https://git.example.org \
FOCUS_SYNC_LIVE_REPOSITORY=you/focus-sync-scratch FOCUS_SYNC_LIVE_TOKEN=... \
cargo test -p focus-sync --test live -- --ignored
```

## Getting started

Open a folder with `--vault`, or pick one on the first launch screen. Focus writes to the vault only on an action of yours and creates nothing in it when it opens. Settings are in `~/.config/focus/`, caches in `~/.cache/focus/`, conversations and note versions in `~/.local/share/focus/`. Press `Ctrl K` and type a note name or `>` for a command.

| Shortcut | Action |
|---|---|
| `Ctrl K`, `Ctrl P`, `Ctrl O` | open the palette |
| `Ctrl Shift P` | open the palette on commands |
| `Ctrl Shift F` | search the vault |
| `Ctrl E` | switch between editing and reading |
| `Ctrl Shift B`, `Ctrl Alt B`, `Ctrl J` | left bar, right bar, bottom panel |
| `Ctrl ,` | settings |
| `Ctrl Tab` | next tab |
| `Ctrl \` | split right: the note goes to the other group of tabs |
| `/` | slash menu in the source editor |

The full list is in `locales/en/templates/help/keyboard-shortcuts.md`.

## Backup and sync

Focus syncs a vault itself [through git](#sync-through-git), or leaves the sync to the tool you choose: a vault is a folder of files, so any tool that syncs a folder works with it, and Focus is made to live next to one. It does not back up a vault. With any sync:

- a note rewritten on disk while it is open reloads, and the text it showed is kept as a version first;
- when you had unsaved changes, a banner offers "Reload", "Keep my version", "Keep both" and "Merge", and no conflict marker is ever written into a note;
- the conflict copies left by Focus, Syncthing and Obsidian Sync are listed in "Versions" beside the note, where "Merge" shows the copy next to the note, lets you take each differing block from one side or both, saves into the note (refused if the note changed on disk meanwhile) and then offers to move the copy to the trash.

Focus keeps nothing of its own in the vault: settings, caches and note versions are in `~/.config/focus/`, `~/.cache/focus/` and `~/.local/share/focus/`, and stay on each machine. Obsidian rewrites `.obsidian/workspace.json` and `.obsidian/workspace-mobile.json` as you move around in it; leaving those two files out of the sync avoids needless conflicts. Folders whose name starts with a dot, such as Syncthing's `.stversions`, are not read as notes.

### Sync through git

Settings, Sync, for the open vault (each vault has its own settings and repository):

1. Turn on "Sync this vault" and choose the service: GitHub, Forgejo, Gitea, or Other git for any address git accepts, SSH included.
2. For Forgejo and Gitea, write the server address, such as `https://codeberg.org`. Write the repository as `owner/name`.
3. Paste an access token and press Enter. "Create a token" opens the page of the service. GitHub: a fine-grained token limited to the repository, with Contents in read and write. Forgejo and Gitea: `write:repository` and `read:user`, plus `write:user` to create the repository from Focus.
4. "Check" tests the token, the repository and the access of git without changing anything. If the repository does not exist, "Create the repository" creates it, private.

The first sync turns the vault into a git repository if it is not one, and an empty folder receives the notes of the repository. A folder that is already a git repository keeps its history; one that sits inside another repository is refused.

A sync saves the open notes, records the changes in a commit that names the device, brings in the changes of the server, merges them and sends the result. It runs when the vault opens, every 5 minutes, 60 seconds after the last change, on demand (the status bar, the palette or the settings) and when Focus closes, at most 10 seconds then. Each of these can be changed or turned off, and the direction can be one way: "Receive only" never sends anything, "Send only" stops when the server has news. The status bar shows the last sync, the conflict copies waiting and the errors; an error is shown once, not at every attempt.

Nothing is lost:

- Local changes are committed before anything comes in, and Focus never forces a push nor rewrites the history: every state that was synced stays in the history of the repository, on the server and on each device.
- When a note changed on both sides, the note keeps your text and the other version goes into a copy next to it, `Plan (Sync conflict laptop 20261218193000).md`, which "Versions" merges block by block. You can choose to keep this device or the server instead; the version set aside is then kept in "Versions". No conflict marker is written into a note.
- A change always wins over a deletion: a note edited on one device and deleted on another stays, with the edit.
- When the sync replaces a note, its previous text is kept in "Versions", marked "Before a sync replaced it"; a note it deletes stays in the git history.
- When one sync would delete more than 10 files, on the server because they were deleted here, or here because another device deleted them, the deletions wait and Focus asks: bring them back or delete them on the server too, or keep them or delete them here too. Kept files are sent back to the server. A renamed folder is not a deletion. The limit is a setting; 0 asks for every deletion.
- A sync cut off in the middle of a merge, by a crash or a power loss, is finished at the next one, and a note typed into meanwhile is kept as a copy. A stop asked when Focus closes only interrupts the network steps, never a commit or a merge.
- Files larger than 50 MB and the patterns of "Leave out" (by default the two Obsidian workspace files) stay on the device. A file the repository already holds keeps syncing until it is removed from the repository: leaving it out never deletes it on the other devices.

The token is kept in the system keyring, or read from `FOCUS_SYNC_TOKEN`. It goes to git as an HTTP header for its own server only, never in an address, a command line or `.git/config`. Focus needs `git` on the `PATH` (or `FOCUS_GIT`); without a token, git uses its own credentials, so SSH keys and credential helpers keep working.

### Other ways to sync

| Tool | Desktop | Phone, with Obsidian | Cost |
|---|---|---|---|
| [Syncthing](https://syncthing.net) | Linux, Windows, macOS | Android: Syncthing-Fork; iOS: SyncTrain or Möbius Sync | Free, open source |
| [Nextcloud](https://nextcloud.com) | The desktop client syncs a folder | The Remotely Save plugin over WebDAV | Free when self-hosted |
| [Proton Drive](https://proton.me/drive) | The official application on Windows and macOS; on Linux, no official sync client yet: the official command line tool uploads and downloads, and rclone has an unofficial `protondrive` backend | No sync of a local folder | Free plan, paid plans for more storage |
| S3 or WebDAV storage | [`rclone bisync`](https://rclone.org/bisync/) | The Remotely Save plugin | Set by the provider; free when self-hosted |
| [Obsidian Sync](https://obsidian.md/sync) | `obsidian-headless` (open beta, Node.js 22 or newer), with no Obsidian window | Obsidian | Paid |
| git | Focus itself, or any git client by hand or on a timer | The Obsidian Git community plugin, whose mobile support is marked experimental | Free; GitHub, Codeberg or a server of your own |

Syncthing needs no server: two devices sync whenever both are on. A device that stays on, a machine at home or a server, lets the others sync without being on at the same time, and it can be declared untrusted so that it keeps only an encrypted copy.

A client that can leave files online only, such as Nextcloud with virtual files, must keep the vault folder available offline: Focus reads every note when it opens a vault, to build its index. With `rclone bisync`, the first run needs `--resync`, which merges both sides: run it once with `--dry-run` and read what it would do. Obsidian's documentation asks not to run `obsidian-headless` on a device where Obsidian also syncs the vault.

### Backup

A sync carries a deletion or a damaged file to every device. A backup is a copy the sync cannot reach, kept with its history:

- a snapshot tool such as [restic](https://restic.net) or [borg](https://www.borgbackup.org) on a timer, to another disk or another machine;
- a git repository of the vault, committed on a timer and pushed to another machine; the sync of Focus does this, and its history gives back any state it synced, but not the files it leaves out;
- Syncthing's file versioning on one device, which keeps replaced and deleted files in `.stversions`.

The note versions of Focus are not a backup. They hold the previous text of a note Focus replaced or saw replaced, at most one every 5 minutes, 14 days and 200 MB per vault by default, on that machine only.

## Connect an agent

`focus-mcp` is a program without interface that speaks the Model Context Protocol on standard input and output:

```
focus-mcp --vault <path> [--write]
```

The help note "Connect an agent to Focus" (Help menu) gives the command for each client. A Claude Code skill is in `assets/skill/`.

## Security

Focus has no telemetry and makes no network call at start unless you turned update offers on: it then requests the list of the latest release from GitHub, with no identifier. Provider keys stay in the environment or the system keyring (the DeepSeek key may also be in a file of mode 0600), never in the settings. Writes proposed by the assistant wait for confirmation. The sync contacts only the server you set, and its token stays in the keyring.

A vault received from someone else cannot make Focus write outside it. Focus runs nothing from `.obsidian/`, writes no file there when a vault opens, and reads only settings from it: attachment folder, link style, templates and daily notes folders, bookmarks and property types. A write whose folder resolves outside the vault through a symbolic link is refused, an attachment folder that climbs out of the vault falls back to its root, and a symbolic link already at the place of a new note or of a temporary file is never followed. Symbolic links to files outside the vault are not indexed unless you turn that on.

When a vault holds symbolic links that lead outside it, or Obsidian plugins, Focus opens it restricted until you trust it: a dialog lists what it found, the status bar shows "Restricted", the AI can read the vault but its write tools are off, and `focus-mcp --write` serves it read-only. "Trust this vault" is remembered by the real path of the vault, in the settings of the machine.

If Focus stops on an error, it writes the message, the place in the code and the thread to `crash.log` in its data folder (`~/.local/share/focus` on Linux, `%LOCALAPPDATA%\focus\data` on Windows), keeps the last 256 KiB, and says so at the next launch. Nothing is sent.

## Architecture

Service crates have no dependency on GPUI.

| Crate | Role |
|---|---|
| `focus-core` | the vault: disk walk, note metadata, links, watching, atomic writes, attachments, settings file |
| `focus-search` | trigram index, query language, fuzzy matching |
| `focus-graph` | graph construction and force layout |
| `focus-md` | the Markdown dialect, Mermaid, highlighting, HTML, Markdown, PDF and zip export, import |
| `focus-bases` | table views of Obsidian Bases |
| `focus-ai` | DeepSeek client, secret masking, key storage, conversations, MCP client |
| `focus-ops` | engagements, hosts, findings, CVSS, journal, checklists, exam profiles |
| `focus-mcp` | the vault tools shared by the assistant and the `focus-mcp` program |
| `focus-i18n` | Fluent translations, language, direction, number and date formats |
| `focus-update` | latest release, signature and checksum verification, replacement of the programs in place |
| `focus-sync` | sync of a vault through git: commit, fetch, merge, conflict copies, deletion guard, push; the GitHub, Forgejo and Gitea API |
| `focus-kit` | design tokens, embedded fonts, icons, base components, mirroring helpers |
| `focus-view-*` | reading, search, graph, AI, Ops, transfer and vault screens |
| `app` | the `focus` binary: window, shell, tabs, editor, palette, settings |

## Languages

English is the default and the fallback. French, Arabic and Simplified Chinese are complete in the interface, and the Arabic and Chinese texts are not reviewed by native speakers. Texts live in `locales/<language>/<domain>.ftl`; a test fails when a language lacks a key or a variable that English has. A folder `~/.config/focus/locales/<language>/` completes or replaces them. Chinese uses the installed CJK font.

## Documentation

The help notes of the application are in `locales/<language>/templates/help/`; the Help menu opens them.

## Third party components

Fonts, icons and the vendored crates (gpui 0.3.0 with its Linux, Windows, wgpu and Direct3D 11 crates, gpui-component and gpui-base 1.1.0, mermaid-rs-renderer 0.3.1, each with its patches in `FOCUS-PATCHES.md`) are listed with their licenses in [NOTICE](NOTICE).

## License

Copyright (C) 2026 The Focus authors.

Focus is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. It is distributed without any warranty. The text is in [LICENSE](LICENSE). Third party components keep their own licenses, listed in [NOTICE](NOTICE).

The authors reserve the use of this repository for text and data mining, including the training of machine learning models, under Article 4(3) of Directive (EU) 2019/790. This is a statement of the rights holders, not a term of the license.
