# focus.clerk

Does what the settings window asks for and cannot do itself: the keyring, the servers, and the files that are
for other programs. The window asks and never waits.

```blood
let c = Clerk.new()?
fork { c.serve() }                         // until c.close()
c.survey(root)                             // the settings show, or another vault is open: News.Agents, News.Folder
c.keep(typed)                              // or look, forget, move_secret: News.Secret
c.try_provider(settings.ai.endpoint())     // News.Models
c.try_server(config)                       // News.Tools
c.try_repository(sync)                     // News.Repository; create_repository: News.Created
c.write_agents(root)                       // or install_skill, empty_conversations, export_settings: News.Did
c.import_settings(path)                    // News.Document, for `focus.settings.imported`
c.import_actions(path)                     // News.Actions, for `focus.settings.read_actions`; export_actions: News.Did
c.write_text(path, text)                   // what the reader exports, for them alone: News.Wrote
c.look_over(root)                          // a vault opens: News.Survey, for the question of `focus.view.trust`
for news in c.news() { .. }                // when c.descriptor() can be read
```

- `clerk.blood`: `Clerk`, and what stops a question. `news.blood`: what the settings ask for, and the answers.
- `secrets.blood`: the task of the keyring. `trials.blood`: the ones that ask the servers, git, and look over a
  vault.
- `papers.blood`: the task of the files. `skill.blood`: the text of the skill, the one of `assets/skill`.

`focus.view.settings` takes `Task`, `Outcome` and `News` from here, so that it needs no window to be tested
and this package needs no panel.

## What it promises

- A secret, a file and a server never wait for each other. A key is kept before it is tried.
- A new question ends the last one about the same thing. `close` ends all of them at once, and what was asked
  of the keyring and of the disk is still done.
- A secret that gets another name is written, read back, and only then taken from its old name.
- `survey` with another root is a border: what was asked for the vault before is not told any more. The window
  forgets what it showed as running for it.
- `look_over` walks through all the folders of a vault, which can take long. Another one ends it, and `close` too.
  It needs no `survey`, and no secret.
- In `AGENTS.md` only what stands between the two marks of Focus is replaced. A file that is no text in UTF-8,
  or that is a link out of the vault, stays as it is, and the reader is told. What is written keeps its rights.
- No secret is in the file of the settings, nor in what is told.

## What differs from the Rust version

- `AGENTS.md` that could not be read as text was replaced by the text of Focus alone. It is left as it is.
- With the end mark deleted, the second update took what the reader had written after the first mark. A mark
  that is alone is left where it is, and the text goes to the end of the file.
- A link `AGENTS.md` was followed out of the vault.
- `AGENTS.md` is not written again when nothing changes in it, and a write that is cut leaves the old text.
- The conversations are all tried when one cannot be deleted.
- A secret that the keyring does not let go is told.
- What is in the place of a key or a token and is none is the answer of the test: no server is asked.
- A secret in a text of the reader, such as the instructions, is not in the exported settings either, and the
  settings that had one are named. Only the key and the values of the servers were left out.
- A second check was ignored while the first one ran. It ends the first one now.
- In an AppImage the command for the agents names the image, with `--mcp`: the folder that the image runs from has another name at each start.

## Tests

The keyring, the answers of the providers and of GitHub, and the environment are doubles. The servers of tools
are small scripts, and the files are in folders of the test. No test reads the settings or the keyring of
who runs it.
