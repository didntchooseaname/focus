# focus.i18n

The texts of the interface in every language, and the numbers, sizes, durations, dates and shortcuts
written as each language does.

- `messages.blood`: `Messages.load(user_folder)`, then `text`, `format`, `template`, `set_language`,
  `reload`.
- `embedded/texts.blood`: `Text`, the texts that say the same each time, and `Message`, those that show
  values. A text that does not exist, or a value that is missing, is a type error.
- `dates.blood`, `keys.blood`: `number`, `decimal`, `bytes`, `duration`, `date` and `date_time` of an
  instant, `civil_date` and `civil_date_time` of a date already in a zone, `keys`.
- `direction.blood`: `Direction.from_text(text)`, from its first strong character.
- `syntax.blood`, `resolve.blood`, `plural.blood`, `numbers.blood`: the Fluent language. All of its
  syntax is read, because the folder of the user may hold any; `NUMBER` and `DATETIME` are not known
  to it and are written as `{NUMBER()}`.
- `audit.blood`: `Catalog.read(texts)` and `departures(reference)`, what a language lacks.
- `embedded/`: the files of `locales/`, written as Blood sources.

## Asking for a text

    m.text(.UiCmdOpenNote)                      // a view, with no allocation: ask on every frame
    m.format(.GraphNodeLinks(links.len()))      // one value: `2 545 links`
    m.format(.UiMergeLinks { links: 3, destination: name })

An `i64` chooses a plural and is written with the separators of the language. The other values are
written as given: `m.number(n)`, `m.bytes(n)` or `m.date(at)` first for a number, a size or a date. A
value is a view, so an interpolated text needs a name first: `let shown = "$a/$b"`.

## Changing a text

After a change in `locales/`, run these two from `blood/`. A test fails until both are done.

    blood run focus/i18n/tool -- embed ../locales focus/i18n/embedded
    blood run focus/i18n/tool -- name focus/i18n/embedded

`focus.i18n.tool` is a package of its own, so the texts ask for nothing but files. It also has `check`, `lengths`, `unused FOLDER...` and `bench`.

## Plurals

The categories are those of Unicode, compared with ICU 78 for 43 languages, up to 2300 and with one
decimal. One is left out: whole millions in the Romance languages, which no text of Focus tells apart.

## Differences from the first version

- A number past a hundred counts by its last digits: Arabic says `few` for 103.
- A text that a language lacks is looked for when the language is chosen, not each time it is shown.
- `keys("ctrl-shift--")` gives `Ctrl Shift -`, and no longer `CTRL-SHIFT -`.
- An instant is a `std.time.Timestamp`: from the year 1677 to the year 2262.
- A file that cannot be read is reported in the words of this program, and no longer of the system.
