# `focus.daily`

The names of the daily notes, and what templates become. It reads and writes nothing: the desk creates the notes and saves them.

- `pattern.blood`: `Pattern.parse(text).write(at)`, dates in the letters of Moment that Obsidian uses. A `Moment` is the time on the wall and how far it is from Greenwich, for `Z` and `ZZ`.
- `days.blood`: `Days.new(folder, pattern)`, then `path(date)`. The text of a new one is its template, `filled` for that day.
- `template.blood`: `filled` for `{{title}}`, `{{date}}` and `{{time}}`, with the `Formats` of those that say none, `captured` for the line of quick capture, `appended` for a line at the end of a note, `templates` for the notes that can be chosen.

To put a template in a note that exists, fill it, then call `focus.core.inserted(note, at, text)`: it joins the properties of both.

A quick capture is `appended(note, captured(line, typed, title, at))` on the note that the settings name, or on the one of today, which begins with its template when there is none. `Vault.create` refuses a path out of the vault.

## What differs from the Rust version

- More letters are read: `DDD` and `DDDD` (the day of the year), `W` and `WW` with `GGGG` (the week), `E`, `Q`, `s` and `ss`, `Z` and `ZZ` (the distance from Greenwich).
- What is typed for a quick capture goes at the end of the line when its form has no `{{text}}`.
- A line of quick capture uses the line ends of the note.
- A template put in a note keeps the line ends of the note, and its lists get what they lack in the form they have. The properties whose values were left out are told, for a message.
- A line that ends with a carriage return alone is a line too.
