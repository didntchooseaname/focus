# focus.settings

The settings of Focus, what it keeps for each vault, and the folders where all of it goes.

- `settings.blood`: `Settings`, with a group for each page: `general`, `appearance`, `editor`, `files`,
  `search`, `graph`, `ai`, `ops`, `shortcuts`, `transfer`, each in the file of its name (`Shortcuts` is
  in `transfer.blood`), and `vaults`.
- `vault.blood`: `VaultSettings`, with `sync` (`sync.blood`), the types of the properties, the
  bookmarks, the recent notes, the engagement, the open folders and the session.
- `file.blood`: `Settings.open`, `VaultSettings.open`, `File.save`. `secrets.blood`: the secrets that a
  file still holds. `old.blood`: how `settings.json`, the file of the version in Rust, is read.
- `folders.blood`: `Folders.find()`, `for_vault(root)`, `close_to_others()` for the start, and `assets_near(program, given)`, the fonts and the icons that belong to a program.
- `row.blood`, `page.blood`, `refusal.blood`: what a window needs to show the settings.
- `section.blood`, `held.blood`, `checked.blood`: `Section`, the derive that makes all of the above from
  the fields; how each type is written in the file; the texts that keep a rule.

## Reading and saving

    let opened = Settings.open(folders)              // never fails: see `opened.origin`
    keep(opened.secrets)                             // in the keyring, before the first save
    opened.file.drop_secrets()                       // once they are there
    opened.settings.appearance.theme = .Light
    opened.file.save(opened.settings)?

`focus.json` has the settings and `vaults/<hash of the path>.json` those of a vault, beside
`settings.json`, which is read when the new file is not there and never written. Until the first save,
each start converts it again.

The file holds what is not at its default, in groups: `{"editor": {"autosave_ms": 1200}}`. A name ends
with its unit, a choice is a name, nothing is `null`. A save reads the file again and writes only what
changed since, so these stay:

- the keys that this version does not know;
- a value that was refused, until its setting changes. `opened.refused` has them, each with the reason;
- what another window changed.

A file that is not JSON, not UTF-8, longer than 16 MiB or not a file gives the defaults, the origin
`Unreadable` and a `save` that fails, until someone repairs or removes it. For an old file that cannot
be read, that is until the next start.

The files are for their owner only (0600, in folders 0700) and take the place of the one before when
they are whole on the disk. A link is read, and a save replaces the link, not what it leads to. No
secret is written: the variables of an MCP server are, without their values.

## Showing the settings

    for row in rows<Settings>() {
        // row.page, row.label, row.control, row.description(m), row.value(settings)
    }
    try { row.set(mut settings, .Number(17.0))? } catch { why => tell(why.text(m)) }

`rows<VaultSettings>()` has the page of the synchronization and `rows<Endpoint>()` the address and the
model of one provider. `reset` is on a row too. A setting that has an editor of its
own (the shortcuts, the actions, the servers, the vaults) has no row.

## Taking the settings elsewhere

    let out = exported(settings, vault, redactor)
    let read = imported(text, mut settings, mut vault)?

The document is the one of the first version, `focus-settings` 1, and each reads what the other writes.
It has no secret, whatever the name of the setting: the variables of the servers are without their
values, and what `focus.redact` takes for a secret is cut out of every text, with the names of the
settings in `out.cut`. `imported` puts each value through the rules of a typed one. What it refuses stays
as it was and is in `read.refused`, without the value when Focus does not know the name. The folders of
the vaults and the trust in them are not in the document, and one that has them brings nothing.

The actions of the assistant also go alone, to someone else for instance: `exported_actions` writes a list, and
`read_actions` reads one, or one action. Each is on its own, and the ones that are not whole are named.

## Adding a setting

Add a field with its default, and in `locales/` its texts: `SettingsEditorWrapLabel` and
`SettingsEditorWrapDesc` for `Editor.wrap`. A text that is missing is an error of the build. The bounds of
a number are the rule of its type, `u32 where self >= 2 && self <= 8`; those of a time are in
`@Section(unit: .Seconds, low: 0, high: 3600)`. `@Section(hidden: true)` is for what no window shows.

## Differences from the first version

- A choice is kept by its name and not by its place in a list, which could not change.
- A vault has its own session: going from one to another finds the tabs again.
- One wrong value loses only itself. It made the whole file unreadable when it was at the top.
- The language of the answers is one setting, and was two. That of the question is the default. The first version reads it in a document as that of the interface.
- What is refused when typed is refused in the file too: a server for the search by meaning that is not
  on this machine, an online service without TLS, or a folder out of the vault.
- The search by meaning can use an online service. What the reader answered to it is in the settings of the vault
  (`VaultSettings.meaning`, one answer for each service). It is neither exported nor imported.
- A folder that `FOCUS_CONFIG_DIR`, `FOCUS_DATA_DIR` or `FOCUS_CACHE_DIR` names keeps its rights, as it may be shared or hold other things: only what Focus
  made in it is closed to the others, where the whole folder was. `close_to_others` never follows a link and never touches what another user owns.
- Without a home, `Folders.find` gives nothing, where the files went to the root of the disk.
- An export has no secret in any text. The first version left out the key of the provider by its name, and
  wrote the instructions, the arguments of a server and the address of a repository as they were.
