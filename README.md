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
[![Blood 0.0.30](https://img.shields.io/badge/blood-0.0.30-0b0b0c?style=flat-square&labelColor=303033)](blood/workspace.blood)
[![Platforms: Linux and Windows, x86_64](https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20x86__64-0b0b0c?style=flat-square&labelColor=303033)](#state-of-the-project)
[![Interface: English, French, Arabic, Chinese](https://img.shields.io/badge/interface-en%20%7C%20fr%20%7C%20ar%20%7C%20zh--CN-0b0b0c?style=flat-square&labelColor=303033)](#languages)

</div>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="media/hero-light.png">
  <img src="media/hero-dark.png" alt="A note with the file tree on the left and the outline on the right, dark theme" width="100%">
</picture>

Focus opens an Obsidian vault as it is and draws it on the GPU, without a web view. Search, the graph, an assistant and a server for your agents come with it. Close Focus, open Obsidian on the same folder, and your notes are where you left them.

Focus is written in [Blood](https://github.com/anomalyco/blood). Versions up to 0.6.0 were written in Rust, and their source is in the history of this repository.

## Why Focus

### Your notes stay files

A vault is a folder of Markdown files, and Focus keeps it one: it converts nothing, and opening a vault creates nothing in it. Links resolve by Obsidian's rules, and embeds, callouts, frontmatter, Bases tables, formulas and Mermaid diagrams are drawn in the page. Focus can sync a vault itself through a private git repository; Syncthing, git and Obsidian Sync keep working on the folder too, and Focus recognizes their conflict copies. Before a write replaces a note, the previous text is kept outside the vault as a version.

### No browser inside

Obsidian, Logseq, Joplin and the Notion desktop application each run in Electron, a copy of Chromium shipped with the application. Focus is one program of 34 MB that draws its interface itself. A letter is on screen 4.2 ms after its key, and 5.0 ms after it in a note of 10,000 lines. With nothing moving, the window draws no picture.

### An assistant you control

You choose the model: DeepSeek, OpenCode, OpenAI, Anthropic, or one on your own machine through Ollama, LM Studio or vLLM. Secrets are masked before a request leaves, the notes sent are shown as chips, and a write the model proposes waits for your confirmation. One switch in the settings turns every AI feature off.

### Your agents in your vault

`focus-mcp` gives Claude Code, Codex CLI, Gemini CLI, Cursor and any other Model Context Protocol client the tools to search, read and write your notes, without a Focus window open. It is read only until you pass `--write`, and a write can carry the version of the note the agent read: if the note changed since, the write is refused.

### A pentest notebook in the same vault

Ops mode keeps an engagement as Markdown next to your notes: hosts imported from nmap, findings imported from Burp Suite or written by hand and scored with CVSS 3.1 and 4.0, credentials, a timestamped journal, checklists, and a timer that can be paused. Variables fill the commands of any note, so the notes you already have become your command library. The report comes out as Markdown, HTML or PDF, or goes to SysReptor.

### Nothing to sign up for

Focus needs no account and sends no telemetry. It makes no network call at launch unless you turn update offers on, and an update replaces nothing until its signature and its checksum are verified. The source is public under the AGPL: anyone can read what the application does with your notes.

## Focus and Obsidian

Both open the same folder, so you do not have to choose: Focus on the desktop, Obsidian on the phone, one vault between them.

| | Focus | Obsidian |
|---|---|---|
| Notes | A folder of Markdown files | The same folder |
| Interface | Native, drawn on the GPU | Electron (Chromium and Node.js) |
| Source code | Public, AGPL-3.0-or-later | Closed |
| Assistant | Built in: DeepSeek, OpenCode, OpenAI, Anthropic or a local model; one switch turns it off | None built in; community plugins |
| Access for agents | `focus-mcp`, an MCP server shipped with Focus, read only by default | Obsidian CLI or community MCP plugins |
| Penetration tests | Ops mode | Templates and community plugins |
| Systems | Linux and Windows 11, on x86_64 | Windows, macOS, Linux, iOS, Android |
| Extensions | None | Community plugins and themes |
| Canvas | Read for its links, not drawn | Drawn and edited |
| Sync | [Built in, through a private git repository](#sync-through-git), or any tool that syncs a folder | Obsidian Sync (paid) or any tool that syncs a folder |
| Price | Free | Free; Sync, Publish and a commercial license are paid options |

Obsidian is the better choice when you need a phone, macOS, canvases or a workflow built on plugins.

## Performance

Measured on 24 December 2026 on an AMD Ryzen 7 PRO 4750U, on a made-up vault of 10,000 notes (34 MB), against the last Focus in Rust, medians of three rounds:

| | Blood | Rust |
|---|---:|---:|
| First opening, to the first picture | 0.79 s | 1.31 s |
| Later opening, to the first picture | 0.25 s | 0.43 s |
| A letter to its picture, note of 200 lines | 4.2 ms | 12.0 ms |
| A letter to its picture, note of 10,000 lines | 5.0 ms | 15.3 ms |
| From a picture to the next while scrolling | 17 ms | 45 ms |
| Memory after a later opening (PSS) | 187 MB | 209 MB |
| Work for a notch of the wheel, in millions of instructions | 65 | 22 |
| Search of two words that every note has | 0.5 s | 0.1 s, a part of the result |

There was no graphics card: a renderer in software stood for it, the same for both. The whole table, what Blood loses and how it is measured are in [blood/bench/app/README.md](blood/bench/app/README.md). [bench/toolkit/README.md](bench/toolkit/README.md) compares the toolkits alone, `ui` of Blood and gpui.

## Screenshots

All images show `fixtures/demo-vault`, an invented vault in English (the method notebook of a penetration test team and one demonstration engagement). `tools/shots.sh` takes them.

| | |
|---|---|
| <img src="media/live-block.png" alt="Live view: the note is drawn, and the marks of the paragraph under the caret show"> | <img src="media/search.png" alt="The search panel with the query tag:cvss severity and results grouped by note"> |
| Live: a note is written where it is read. | Search: operators, results grouped by note. |
| <img src="media/graph.png" alt="The graph of the demonstration vault, a colour for each folder"> | <img src="media/diagrams.png" alt="A note with Mermaid diagrams drawn in the page"> |
| The graph of the vault. | Mermaid diagrams, drawn in the page. |
| <img src="media/ops.png" alt="Ops mode: the engagement, its variables and its journal beside a note"> | <img src="media/ops-findings.png" alt="The findings of the demonstration engagement, sorted by severity"> |
| Ops mode: the engagement, its variables, its journal. | Findings, scored with CVSS 3.1 and 4.0. |
| <img src="media/ops-hosts.png" alt="The hosts of the demonstration engagement with their systems and open ports"> | <img src="media/palette.png" alt="The palette with the query incident over a note"> |
| Hosts, with nmap import. | The palette: notes and commands. |
| <img src="media/settings.png" alt="The settings"> | <img src="media/arabic.png" alt="The window in Arabic, mirrored"> |
| Settings. | Arabic: a mirrored window. |

## What Focus does

- **Notes and Obsidian compatibility.** Opens a vault folder as it is: wiki links and Markdown links with Obsidian's resolution rules, embedded notes, callouts, footnotes, tags, `%%comments%%`, frontmatter, formulas, tabs and `<details>`, and Obsidian Bases (`.base`) as tables. Writes are atomic and autosaved, and an external change to an open note is detected. A note that the disk refuses is said so, tried again, and never lost without a question.
- **Diagrams.** Mermaid flowcharts, sequences, states, classes, entities, gantt charts, pies, mind maps and timelines, drawn in the page and in the exports.
- **Views, tabs and halves.** Live, the default (the note is drawn, and is written where it is read), Edit (the source) and Read. The numbers of the lines are shown in all three when the setting asks for them. Blocks are moved by their handle, one or several at a time, and the language of a code block turns into a copy button under the pointer. Every emoji of Unicode 18 is drawn in colour, the ones made of several included, and is copied, pasted and deleted as one. Tabs sit in one half or two side by side (`Ctrl \`).
- **PDF.** A document of the vault opens in a tab, with its outline in the right panel: scroll, zoom, find, select and copy. Focus reads the format itself, scanned pages included; one that asks for a password is refused.
- **Images.** PNG, JPEG, WebP, GIF, SVG, BMP, TIFF and ICO, in the page and in a viewer. A GIF or a WebP that moves plays while it is in sight, and stays still for those who ask for less motion.
- **Note history.** Before a write replaces a note, the previous content is kept as a version outside the vault (`~/.local/share/focus/history/`, 14 days and 200 MB per vault by default). "Versions" compares a version with the current text and gives back the whole of it or a part.
- **Daily notes.** "Open today's note" opens or creates the note of the day from its template, and a calendar shows the month with the days that have a note.
- **Files.** Focus is offered in the "Open with" menu of a file manager for Markdown files and folders. Files and folders dropped on the tree, or pasted into it, are copied into the vault without overwriting anything. Renaming or moving a note mends the links to it.
- **Search.** An index kept on disk with `"phrase"`, `a OR b`, `-excluded`, `/regex/`, `tag:`, `path:`, `file:`, `title:`, `heading:`, `task:` and `prop:`, words in the same `line:`, `block:` or `section:`, the nearest word when nothing matches, replace across the vault with a preview, and a fuzzy palette (`Ctrl K`).
- **Search by meaning.** Off by default. It finds notes by what they say, with a model on your own machine (Ollama, LM Studio or a llama.cpp server) or, if you choose it and say yes for the vault, an online service. The vectors stay in the cache of Focus, outside the vault.
- **Sync.** A vault syncs through a private git repository on GitHub, Forgejo, Gitea or any git server. A note changed on two devices keeps your text and gets the other version in a copy to merge in "Versions".
- **Graph.** The whole vault, and the neighbours of a note in the right panel, with the mouse or the keyboard.
- **Assistant.** Streaming, reasoning and tool calls: it searches the vault, reads the notes it finds and names them, with the providers above or any server of the OpenAI chat completions format, and MCP servers of your own.
- **Ops mode.** Engagements and certification exams stored as Markdown, with hosts, findings, CVSS calculators, credentials, journal, checklists, evidence and a command library taken from your own notes.
- **Import and export.** Import of `.md`, `.txt`, `.html`, folders, zip archives and Notion exports. Export of a note to standalone HTML, Markdown and PDF, and of a folder or a vault to zip.
- **Accessibility.** The window speaks to screen readers (AT-SPI), everything can be reached with the keyboard, and input methods work.

## State of the project

The version in Blood replaced the Rust one on `main` on 24 December 2026. It opens the same vaults, settings, histories and conversations.

Every push runs `.github/workflows/ci.yml`: the check of the compiler, the lint, the tests in four parts and the text checks of `tools/check.sh`, then the archive and the AppImage, which are started on a machine without Nix, the Nix package, and the archive of Windows, which `tools/try-windows.ps1` starts on Windows: it writes a note with the keyboard, prints a PDF, asks the server of the agents and closes the window. `blood/focus/app/check.sh` drives the window itself, with a keyboard and a pointer, on a desktop without a screen; it stays on the development machine.

Not verified:

- Blood is young, version 0.0.30. Its own TLS and ed25519 are not audited: `curl` carries every request, so no key goes through them.
- Windows is new in 0.11.0. It was tried in one machine, a virtual Windows 11 without a graphics card: opening a vault, writing, also with a French keyboard, searching, pasting and dropping files, the graph, the assistant with a model that is made up, a sync with a conflict, the PDF export, the keyring, the agents. The tests of the packages run on Linux only, and no real graphics card, screen reader or input method was tried on Windows.
- Only x86_64 is built.
- A real screen reader and a real input method: programs that speak as they do stood for them.
- The online services of the search by meaning were never called with a real key.
- The Arabic and Chinese translations are not reviewed by native speakers.

## Install

Each [release](https://github.com/didntchooseaname/focus/releases/latest) carries these files for x86_64, `SHA256SUMS.txt` and its signature:

| File | Use |
|---|---|
| `Focus-<version>-x86_64.AppImage` | `chmod +x` the file and run it |
| `focus-<version>-linux-x86_64.tar.gz` | `focus`, `focus-mcp`, the libraries they need, the desktop entry and the icon: unpack it and run `bin/focus` |
| `focus-<version>-windows-x86_64.zip` | `focus.exe` and `focus-mcp.exe` for Windows 11, from 0.11.0 on: unpack the whole folder and run `focus.exe` |

An AppImage of 0.6.0 offers the new version by itself when its update offers are on. A folder made from an archive of 0.6.0 does not: unpack the new archive in its place.

On Windows:

- The programs are not signed, so SmartScreen warns at the first start: "More info", then "Run anyway". Compare the sum of the archive with `SHA256SUMS.txt` first: `Get-FileHash focus-<version>-windows-x86_64.zip`.
- `focus.exe` looks for the `assets` folder beside it: keep them together. There is no installer, no entry in the Start menu, and links that start with `obsidian://` do not open Focus.
- A new version is offered, not installed: unpack the new archive in place of the old folder. The settings are in `%APPDATA%\focus`, the versions of the notes and the caches in `%LOCALAPPDATA%\focus`.
- Keys and tokens go to the Credential Manager of Windows. The sync needs [Git for Windows](https://git-scm.com/download/win); the assistant uses the `curl.exe` that Windows has.
- Focus prints a PDF with its own engine, shows no notification of the system and draws emoji in one colour in its window, not in a PDF.

### From the source

Linux on x86_64, with [Nix](https://nixos.org/download/) and Blood 0.0.30, which [its installer](https://github.com/anomalyco/blood/blob/v0.0.30/tools/install/install.sh) brings. The flake has the rest, and `tools/build.sh` enters it by itself:

```sh
tools/build.sh                 # target/focus: bin/, lib/ and share/
target/focus/bin/focus Notes   # opens the vault of a folder
./install-desktop.sh           # copies it to ~/.local/lib/focus and puts it in the menu
./install-desktop.sh --remove  # takes it away; notes and settings stay
```

`install-desktop.sh` does not take the place of another Focus unless it is asked with `--replace`. The links that start with `obsidian://` stay with the application that has them: `./install-desktop.sh --obsidian` has Focus open them, and `--no-obsidian` gives them back.

### Nix

The flake builds `focus` and `focus-mcp` for x86_64-linux, and brings Blood by itself:

```sh
nix run github:didntchooseaname/focus
nix profile add github:didntchooseaname/focus
nix run github:didntchooseaname/focus#focus-mcp -- --vault <path>
```

No binary cache serves it. `overlays.default` adds the package to nixpkgs as `focus-notes`. On NixOS the Vulkan driver comes from `hardware.graphics.enable = true`. Focus cannot replace files in the Nix store: its banner says so when a new version is out, and `nix profile upgrade --all` or your configuration brings it.

In a NixOS configuration, the tag of a release keeps to that release, and `github:didntchooseaname/focus` follows `main`:

```nix
{
  inputs.focus.url = "github:didntchooseaname/focus/v0.14.0";
  inputs.focus.inputs.nixpkgs.follows = "nixpkgs";
}
```

```nix
environment.systemPackages = [ inputs.focus.packages.x86_64-linux.default ];
```

### What it needs

A desktop on Wayland or X11, xkbcommon, fontconfig, FreeType, HarfBuzz, D-Bus and a Vulkan driver, with glibc 2.34 or later for a packaged build. `curl` and `git` carry what goes over the network. A browser of the Chromium family prints the PDF exports with the layout of the HTML page; without one, Focus writes them itself.

### Updates

Focus can offer its own updates. The first launch asks, and the answer is off until you say yes. When on, Focus asks GitHub for the latest release and shows what is new. The release is offered only if its list of sums carries a valid signature of the release key (`assets/release.pub`). The new version is started once beside the old one before it takes its place, and gives it back if it does not reach its window. To check a download by hand:

```sh
minisign -Vm SHA256SUMS.txt -p assets/release.pub
sha256sum --check --ignore-missing SHA256SUMS.txt
```

## Getting started

Open a folder with `focus <folder>`, or pick one on the first launch. Focus writes to the vault only on an action of yours. Settings are in `~/.config/focus/`, caches in `~/.cache/focus/`, conversations and note versions in `~/.local/share/focus/`. Press `Ctrl K` and type a note name, or `>` for a command.

| Shortcut | Action |
|---|---|
| `Ctrl K`, `Ctrl P`, `Ctrl O` | open the palette |
| `Ctrl Shift P` | open the palette on commands |
| `Ctrl Shift F` | search the vault |
| `Ctrl E` | switch between writing and reading |
| `Ctrl Shift B`, `Ctrl Alt B`, `Ctrl J` | left panel, right panel, bottom panel |
| `Ctrl \` | split: the note goes to the other half |
| `Ctrl Tab` | next tab |
| `Ctrl ,` | settings |
| `F1` | every shortcut, which can be changed there |
| `/` | menu of what can be inserted |

`focus capture "text"` adds a line to the note of the day, through the window that runs or without one. `focus obsidian://open?vault=Work&file=Plan` follows an Obsidian address; one that writes asks first. `focus --help` has the rest.

| Variable | Effect |
|---|---|
| `FOCUS_CONFIG_DIR`, `FOCUS_DATA_DIR`, `FOCUS_CACHE_DIR` | the folders of the settings, of what is kept and of the caches |
| `DEEPSEEK_API_KEY` | the key of DeepSeek; wins over the keyring |
| `FOCUS_SYNC_TOKEN` | the access token of the sync; wins over the keyring |
| `FOCUS_GIT` | the git program of the sync |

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

`focus-mcp` is a program without a window that speaks the Model Context Protocol on standard input and output:

```sh
focus-mcp --vault <path> [--write]
```

In an AppImage it is `Focus-<version>-x86_64.AppImage --mcp --vault <path>`. The help note "Connect an agent to Focus" (Help) gives the command for each client. A skill for Claude Code is in `assets/skill/`.

## Security

Focus has no telemetry and makes no network call at start unless you turned update offers on. Keys and tokens stay in the environment or the system keyring, never in the settings, and a key never goes to an address without TLS, except this machine. Writes proposed by the assistant wait for confirmation. The pictures of the network need `https` and one yes for each note.

A vault received from someone else cannot make Focus write outside it. Focus runs nothing from `.obsidian/`, writes no file there when a vault opens, and reads only settings from it. A write whose folder resolves outside the vault through a symbolic link is refused. An unknown vault asks once whether it is trusted; until then the assistant only reads, and `focus-mcp --write` serves it read only. An imported settings file starts nothing: neither a server nor a sync.

If Focus stops on an error, its next start says so. The report is `crash.log` in the folder of its data: the version, the system, the error and the calls that led to it, and no word of a note. Nothing is sent. It is what to join to an issue.

## Development

```sh
nix develop                                          # .#software on a machine without a graphics card
tools/check.sh                                       # everything but the window; its step `windows` compiles for Windows
FOCUS_CHECK_PATH=focus/search tools/check.sh test    # one package
blood/focus/app/check.sh PROGRAM POINTER [FOLDER]    # the window; its pictures go to FOLDER
```

On a new clone, `tools/fetch.sh` brings the packages of `blood/package.lock`; `tools/check.sh` and `tools/build.sh` begin with it. `tools/upstream.py` says what is new in Blood since what Focus has of it, and the workflow `upstream` keeps an issue of it. The rules of the code are in [blood/RULES.md](blood/RULES.md), and each package of `blood/focus/` has its README:

| Package | Role |
|---|---|
| `core`, `text`, `link`, `index`, `history` | the vault: files, metadata, links, watching, versions |
| `search`, `semantic`, `meaning` | search by words, by meaning |
| `graph` | the graph and its layout |
| `md`, `pdf`, `pictures` | the Markdown dialect, diagrams, formulas, exports, documents and images |
| `bases`, `tabling` | the tables of Obsidian Bases |
| `ai`, `chat`, `tools`, `redact`, `mcp` | the assistant, its tools, the masking of secrets, the MCP server |
| `ops`, `operating`, `sysreptor` | engagements, hosts, findings, reports |
| `sync`, `syncing`, `update`, `updating` | git sync, updates |
| `page`, `desk`, `kit`, `view/*`, `app` | the page where notes are written, the panels and the window |
| `system`, `dbus`, `atspi`, `keyring`, `heard` | the desktop, screen readers, the keyring |

A release is published from `main` when its CI is green and the commits since the last one hold a feature, a fix, a performance change or a breaking change. Its number comes from the types of those commits (`tools/release.py next`). Write that number into the sources before the push (`tools/release.py stamp VERSION`): the flake takes its version from them, at the tag too. The same files can be made here:

```sh
tools/build.sh
tools/package.sh archive       # dist/focus-VERSION-linux-x86_64.tar.gz
tools/package.sh appimage      # dist/Focus-VERSION-x86_64.AppImage
tools/try-package.sh           # starts them without a window
tools/windows.sh               # dist/focus-VERSION-windows-x86_64.zip
```

`tools/windows.sh` builds for Windows from Linux. The first time, xwin brings the SDK and the C runtime of Microsoft into `target/windows/sdk`, under the [license of Microsoft](https://visualstudio.microsoft.com/license-terms/) that the script accepts; `FOCUS_WINDOWS_SDK` names a folder that has them already.

## Languages

English is the default and the fallback. French, Arabic (with a mirrored window) and Simplified Chinese are complete. Texts live in `locales/<language>/<domain>.ftl`; a test fails when a language lacks a key or a variable that English has. A folder `~/.config/focus/locales/<language>/` completes or replaces them. The help notes are in `locales/<language>/templates/help/`.

## Third party components

Fonts, icons, the packages of Blood that Focus changes (`blood/pkg`, described in `FOCUS-PATCHES.md`) and wgpu-native are listed with their licenses in [NOTICE](NOTICE).

## License

Copyright (C) 2026 The Focus authors.

Focus is free software: you can redistribute it and/or modify it under the terms of the GNU Affero General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. It is distributed without any warranty. The text is in [LICENSE](LICENSE). Third party components keep their own licenses, listed in [NOTICE](NOTICE).

The authors reserve the use of this repository for text and data mining, including the training of machine learning models, under Article 4(3) of Directive (EU) 2019/790. This is a statement of the rights holders, not a term of the license.
