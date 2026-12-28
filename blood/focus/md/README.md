# focus.md

Reads Markdown as notes write it: CommonMark, the tables, tasks, footnotes and formulas of GitHub, and what Obsidian adds (wiki links, embeds, callouts, highlights, tags, block anchors, comments, properties), with the tabs and directives of mdBook. The package has no capability: it takes a text and gives a tree.

```blood
let note = focus.md.parse(source, .Kept)
for i in 0..note.len() {
    let part = note.part(source, i)
    for block in part.roots() { .. }
}
```

## The tree

- A `Note` is a row of parts, in the order of the source. A part is a block at the top level, or all that a `<details>` holds: it was read without looking at the others.
- `note.part(source, i)` lends a `Part`: its blocks and inlines are in two flat lists, and `Blocks` and `Inlines` are stretches of them. `part.blocks(list)`, `part.inlines(list)` and `part.words(words)` give slices and texts without a copy.
- A `Place` counts from the start of its part, so a part does not change when the text above it does. `part.span(place)` is the place in the source.
- `Words` are a place in the source whenever the text reads as it is written there, so that a caret in one is a caret in the other. An escape, an entity or a comment that cuts them makes them a text of their own.
- `note.part_at(byte)` goes from the source to the tree, `note.footnotes()` gives the footnotes in the order of their numbers.
- `note.comments(source)` gives the places of the `%%comments%%`, which are not in the tree.
- A heading, an item and a callout have the place of their `marker`, and a block of code that of what is `inside` its fences: what an editor hides, shows or changes.
- `Part.heading_name` gives the words that a link to a heading names, `split_target` the note and the anchor of a link, `property_links` the links in the properties, `callout_kind` the color and the name of a callout.

## After an edit

```blood
let parser = focus.md.Parser.new()
let note = parser.read(source, .Kept)
let change = note.edit(mut parser, source_after, focus.md.Edit { at, removed: 0, added: 1 })
```

- Only the parts that the edit touches are read again. `Change` tells which: `added` parts from `first` on took the place of `removed` parts. The others hold what they held, and those after only start elsewhere.
- All of the note is read again when the edit changes a definition, a comment, the tabs of a book, the properties or a `<details>` that is not closed, because what is far from them can change too. `Change` still names only the parts that are not the same.
- `Change.renumbers` tells that footnotes of other parts have another number.
- A property test edits notes at random, erases whole blocks of them, and compares each tree with that of the whole note.

On a note of 10,000 lines (293 KB), best of 40 on a busy machine: 12.4 ms for the whole tree, which takes 51 ms in Rust, and 4 to 9 us for a letter typed in a paragraph, without an allocation once the memory is there.

## The colors of code

```blood
let language = focus.md.language_named("sh") ?? focus.md.detect_in_note(code, hints) ?? .Text
let reader = focus.md.CodeReader.new(language)
let tones = focus.md.Tones.new()
reader.line(line, mut tones)
for t in tones.view_of() { .. }
```

- `Language` has 37 of them. `language_named` knows them by the names that fences use, `Language.id` and `Language.label` write them.
- `CodeReader` reads one line after the other, without an allocation once the memory is there. A copy of it goes on from the same place: after an edit, a view reads again until the reader is equal to the one it kept for that line. `tones_of` reads all of a code at once.
- A `Toned` is a place in the line and a `Tone`, which says what the text is and not its color.
- The package `syntax` reads Blood, C, C++, JavaScript, JSON, Python, Rust, SQL and TypeScript, and what is here adds the names of functions, types and members to it. The others are read here: the languages made of words from one table each (`code/grammar.blood`), and those with a form of their own (shell, PowerShell, cmd, HTML and XML, CSS, YAML, TOML, HTTP, assembly, consoles, differences) by a reader each.
- The words of all languages are in one table made when the package is built (`code/vocabulary.blood`).
- `detect` names the language of a code that does not say it, or gives `None` when nothing stands out. `detect_in_note` leans to the languages that the note already names, and to what its path says.

The time for real files of up to 300 KB, best of 40 on a busy machine, in MB each second:

| | Rust | Blood | | Rust | Blood | | Rust | Blood |
|---|---|---|---|---|---|---|---|---|
| assembly | 34 | 70 | Go | 32 | 56 | PowerShell | 80 | 93 |
| bash | 119 | 67 | HTML | 1 | 80 | Python | 29 | 28 |
| C | 37 | 25 | JavaScript | 25 | 19 | Ruby | 39 | 69 |
| C# | 35 | 64 | JSON | 238 | 84 | Rust | 26 | 28 |
| CSS | 108 | 74 | Lua | 47 | 73 | SQL | 53 | 80 |
| Perl | 55 | 82 | PHP | 41 | 92 | TOML, YAML | 129, 124 | 91, 129 |

C, JavaScript and JSON are slower than in Rust because of the time that `syntax` takes. The slowest still reads a line of 80 bytes in 4 us.

What `detect` says of 1,120 pieces cut at random from files of 28 languages, right and wrong; it does not answer for the others:

| lines | Rust | Blood |
|---|---|---|
| 3 | 291, 66 wrong | 475, 59 wrong |
| 8 | 419, 106 wrong | 647, 69 wrong |
| 20 | 543, 78 wrong | 810, 56 wrong |

## Drawings

```blood
let drawing = focus.md.draw(code, style, measure)?
```

- `draw` reads the diagram of a block of code named `mermaid` and gives its `Scene` (fills, strokes, labels) with the `links` of its shapes. `measure` says how wide a text is with the font of the screen or of the page. The kinds are those of the slash menu: flowchart, sequence, state, class, entity relationship, gantt, pie, mind map and timeline. Any other one fails with `UnsupportedDiagram`: show its code.
- The package `mermaid` lays out flowcharts, sequences and states. `diagrams` has the others, one file for each kind: it reads the lines, then sets the shapes on a `Board`. Classes and entities are placed by the package as the boxes of a flowchart, and `ties.blood` draws the ends of their lines.
- A ruler that must have measured its texts before, as that of a window, takes the two steps apart: `Sketch.read` gives a drawing without places, `texts` lists what it writes and in which font, and `lay` sets it.
- A `click A "[[Note]]"` makes a link of a shape, and a `[[Note]]` does in what a shape, an arrow or a group is named, in every kind.
- `Drawing.words` says what is written in a drawing, each text once and in its order, for whoever cannot see it.
- The words of a shape, of an axis or of a part are dark or light after the ground that they are on, with a contrast of 4.5 at least, also when the note chose the color of the ground.
- A mistake is a `mermaid.Error` with its line. The kinds of `diagrams` say theirs with the names of `reading.blood`, which `focus.view.album` puts in words.
- A flowchart of a note takes 0.3 ms, and each of the other kinds 0.03 to 0.24 ms with the diagrams of the tests, without the time to measure their words. The limits of the package bound the others: 1,444 arrows take 6 ms, and more than 256 KB of source is refused. The other kinds stop at 400 shapes, 1,500 lines between them, 32 levels in a mind map and the year 9999, and a test writes 400 notes at random for each of them.

What differs from the drawings of Focus in Rust, which took them from another package:

- A long name is cut in lines, also in Chinese and in an address, and not only at its spaces.
- `box` draws a frame around participants, and `@{ "type": .. }` is read and left out: the participant is a box.
- A mistake says its line and what is wrong. The code showed alone, or a drawing without the line.
- The bar of a gantt that is too short for its name has it at its side.
- Left out: the line of today in a gantt and `tickInterval`, the icons of a mind map, the themes of `%%{init}%%` (the colors are those of Focus), and `autonumber off` in the middle of a sequence.

## A note that goes out

```blood
provide { Nearby.Nothing } {
    let file = focus.md.NoteFile { path: "Notes/Scan.md", text: source }
    let page = focus.md.to_html(file, focus.md.HtmlOptions { title: "Scan", language: "en" })
    let piece = focus.md.to_html_piece(file)
    let markdown = focus.md.to_standard_markdown(file)
}
```

- `Nearby` is a service: whoever exports says what address a target has, and which note, file or picture it is. `Nearby.Nothing` is a note alone. A picture that is not in the page, and a link to a file, take the address that it gives: the export can put files where it wants. `page_anchor` is the id that the page of another note has for a heading or a block.
- `to_html` makes one page that stands alone: rules, fonts, pictures and drawings are in it, and it asks no other machine for anything but the pictures that the note itself has there. It has a script only when there is code to copy, and its policy allows that one by its hash. `HtmlOptions` has the theme, the colors of code, the fonts with their files, the labels, and whether pictures and drawings are inside. Pages that go out together can share one `font_sheet`.
- `to_html_piece` gives the same without a page: no rules, no script, no classes that need them, and drawings as code. It is what is pasted elsewhere.
- `to_standard_markdown` copies the source and writes another way only what other readers do not know, so that standard Markdown comes out byte for byte. A property test writes notes at random and exports them twice.
- A note, an included file or a piece of one that is shown is in all three, up to 3 deep and 16 MiB in all, and never in itself.
- `export_html`, `export_markdown` and `export_pdf` give the same with `left_out`: the pictures, notes and letters that are not in what they made, each once and with the reason. Tell the reader.

Two limits of the standard Markdown, where a note exported twice can come out another way than exported once:

- A fence that starts on the same line as a `%%comment%%` is not seen as a fence until that comment is gone.
- A line right under the title of a callout goes on with that title. The export parts the two, and escapes what would start a list, a quote, a heading or a fence there, but not what starts a block of HTML, nor a fence that is indented by four spaces or more.

On the note of 10,000 lines: 37 ms for the page, 33 ms for the piece, 24 ms for the Markdown, with the reading.

## A note on paper

```blood
let pdf = focus.md.to_pdf(file, focus.md.HtmlOptions { title: "Scan", language: "en", fonts })?
```

- `to_pdf` writes the pages itself, on A4 and with the light colors. It needs the files of the fonts (TrueType, in `Fonts.files`) and fails with `NoFont` when it can read none. Each character takes the font of its face, then the nearest one that has it; `FontFile.features` says what of a font is used.
- `export/pdf/` has a file for each step: `font`, `lookups`, `place` and `shape` turn text into glyphs, `sides` and `breaks` find the order and the ends of its lines, `phrase` and `lines` lay out a paragraph, `blocks`, `tables`, `listing`, `shows` and `scene` put a note in a `Book` of rows, `pages` cuts the book, `paint`, `embedding`, `document` and `file` write it.
- Glyphs are joined, moved and marked as HarfBuzz does it with the same features: the texts of the tests come out the same in Inter, Sora, JetBrains Mono and Noto Sans Arabic. Only Latin, Greek, Cyrillic and Arabic have what a script needs; another one shows its letters one by one.
- An emoji is the picture that a font of pictures has for it (`CBDT`, as Noto Color Emoji), in a font of the file (`Type3`) so that it is searched and copied as the rest: `emoji`. A sign that is also a letter (`U+2764`, `©`, `1`) is one until its variation selector asks for the emoji, as in the window. The 5,225 sequences of Unicode 17 give the glyphs that HarfBuzz gives. Without such a font, or in the words of an SVG, an emoji is drawn with the lines of Noto Emoji.
- The text can be searched and copied, in the order it is read. Headings are the outline of the file and links lead where those of the page do. A font is cut to the glyphs that are used.
- A heading stays with what it is over, a small box or table is not cut, and the head of a table is on each of its pages. Drawings are lines, not pixels. A JPEG goes in as it is, turned as the camera held it.
- A formula shows its source, since no font of Focus has a `MATH` table.
- `print_note` lets the browser of the reader do it when `PdfEngine` says so: it draws formulas, and knows the scripts of the fonts of the system. The browser keeps its sandbox, works in a private folder that is taken away, runs no script, reaches no other machine and does not see the environment of the application. When it does not print, `Auto` writes the pages itself and `PrintedNote.refused` says why.

A note takes 10 to 30 ms, that of 10,000 lines (300 pages) 580.

## The words of an SVG

```blood
let shapes = if focus.md.has_words(source) { focus.md.svg_with_words(source, fonts) } else { source.to_vec() }
```

- The package `svg` draws shapes and no text. `svg_with_words` writes each `<text>` and `<tspan>` another way, as paths of its letters, and leaves the rest of the source as it is, so the colors, the strokes, the opacity and the turns stay those of the drawing. The window and `to_pdf` both use it.
- It reads `x`, `y`, `dx` and `dy` with their lists, `text-anchor`, `font` and its parts, `letter-spacing`, `word-spacing`, `textLength`, the baselines, `direction` and `text-decoration`, as attributes or in `style`. Arabic is joined and set from the right.
- The letters are those of Focus: a font of code becomes JetBrains Mono, Sora stays Sora, and any other is Inter, a serif too.
- Not read: the rules of a `<style>` sheet, which `svg` does not read either, words along a path (`textPath`), and letters that are turned one by one (`rotate`).
- A drawing has at most 40,000 letters and 16 MiB of outlines. The words after that are left out, and the shapes stay.

## What comes from elsewhere

```blood
let arrival = focus.md.Arrival.read(path)?                // .files and .refused say what will come, and nothing is written yet
let given = arrival.write(new_folder, { done => true })?  // a folder that is not there; `false` stops
```

- `Arrival.read` takes a page (`.html`), a text (`.md`, `.txt`), a folder, an archive (`.zip`) or an export of Notion, packed or not, which it knows by the ids in the names of its pages. `write` puts the files in a new folder and answers what to give to `Reader.start_import` of `focus.core`, which brings them into the vault, whole or not at all, and never over a file. Remove the folder after that, and also when `write` stops or fails.
- `pasted_markdown(html)` is the Markdown of what another program copied, or nothing when the page has no more to say than its text, as the colored lines of an editor or of a terminal. It reads what browsers, LibreOffice, Word, Google Docs and spreadsheets give, takes 16 MiB at most, and leaves out what is hidden, the pictures that are not on the web and the addresses that could do more than open.
- `html_to_markdown` is what reads a page. It keeps headings, lists, tasks, quotes, code with its language, tables on their grid, pictures and links. It leaves out scripts, styles and forms, and the address of a link that could do more than open.
- `text_of_file` reads UTF-8, UTF-16 with its mark, and Windows-1252.
- An archive that has all its files in one folder comes as that folder, and not as a folder in another one.
- An archive or a folder has 20,000 files at most, 256 MiB a file and 2 GiB in all, and 64 folders in each other. What leads out of its folder, links, special files and hidden ones do not come. A file whose bytes are not those that were packed does not come, and the others do.

A page of 5 MB takes 0.21 s (Rust 0.51). An export of Notion with 3,000 pages, 20 tables and 300 pictures takes 1 s with the writing (Rust 0.76): each page is read with the reader of notes, so that a link in a piece of code is left as it is.

## What it promises

- HTML in a note keeps the tags and the attributes of a list, and an address the schemes of another. The rest is shown as text. Tests put 83 hostile pieces in all the places of a note, and read the page as a browser does.

- Any text is a note. No text can stop the reader: marks nested deeper than a hundred are left out, and what is looked for in vain is bounded.
- A comment between `%%` leaves the tree and moves nothing.
- What is not closed (a callout, tabs, a folded text, a comment) stays the text it is.

## What differs from the Rust version, on purpose

A tree is better here:

- `- ` and `1. ` with their space start an item right under a paragraph, before anything is written in it. The line above was a heading, or the mark a word of it, until the first letter came. Markdown still reads `-` alone, without a space, as the line of a heading.
- A table needs no empty line after the words of a quote in an item.
- Several pictures in one paragraph stay in it, beside each other. Each was a block of its own.
- Properties are read where the note starts, and nowhere else. A `---`, a line of text and a `---` in the middle of a note hid that text.
- `$$` closes the formula that `$$` opens, whatever its braces are: what is wrong in it is said, where it became words.
- `$$a$$ and more` keeps the formula, which was lost. A formula alone in an item of a list is a block.
- `\^name` at the start of a line is words, as `\#name` is.
- A list under an item whose HTML tag is not closed stays, instead of being lost.
- A list ends before the address of a link that is written after it, instead of covering it.
- The inside of a block of code leaves out the carriage return of a Windows line end, and stays inside the quote that holds it.
- `<pre>` is read as code when a letter with an accent comes soon after the tag.
- A text that a comment cuts in two is one text. The properties are YAML, where `%%` is not a comment.
- A tab sees the links and the footnotes that the note defines, after its own.
- The label of a footnote is found whatever its case, as the label of a link is.

- A `>` that opens a line of a console goes on with the command above it. The patterns of a `case`, the words after a `<<` and what is in `$(…)` have their own tones in a shell.
- The words in the list of a `for` of cmd are not commands. The conditions of `@media`, the anchors and tags of YAML, and names that end in `?` or `!` in Ruby have tones.
- A long HTML page takes 4 ms and not 160.

A page is better here:

- A formula is MathML that a browser draws, and not its source.
- What a note that is shown refers to is looked for from that note, and its headings and footnotes have names of their own: two notes with the same headings no longer mix their links.
- A link to a part of the note goes somewhere only when that part is there. `^names` are places too, in lists and quotes.
- The labels are given in the language of the reader.
- A PDF cuts a row of a table between two lines when it is higher than a page, where the end of that row was lost. A box that goes on over a page has no seams, and a drawing is sharp at any size.
- In a drawing, a shape that the note fills with a color of its own has words that can be read on it, dark or light, unless the note says their color too.
- An export says what it left out and why: a picture that is not found, a note that shows itself, letters that no font has. Nothing said so.
- A picture that a camera took on its side is upright in a PDF. A diagram with a mistake says what the mistake is.
- When the browser does not print, the reader is told why Focus did it. A browser that cannot have its sandbox is not used, where it was started again without it.
- Standard Markdown keeps the source as it is written, instead of writing all of it again from the tree. Comments, `^names` and kept line breaks are taken care of.

An import is better here:

- Pages of Notion exported in HTML come as notes, with their links. They came as files that Focus does not show.
- A database of Notion comes with all its rows, and not only those of one view. The title of a row leads to its page.
- A link to notion.so leads to the page of the import that has the same id. A callout of Notion is a callout.
- A `.csv`, an `.html` or a `.zip` that somebody attached to a page stays what it is, and is not turned into notes.
- Texts and pages in UTF-16 or Windows-1252 are read. A page in one of them was refused.
- A page keeps its tasks, its highlights, the cells that cover others, and the pictures that it loads late. Words that look like Markdown stay words.
- An archive of one folder is that folder.
- A folder that is an export of Notion unpacked is known as one. A picture with a long number in its name does not make an archive one.
- A file that is damaged in an archive is told, where it stopped the import.
- All the names that HTML has for characters are known, in notes too.
- `%%` and `^name` in the words of a page stay words. The first hid all the words up to the next one.
- What is pasted from another program keeps its headings, its lists, its tables and its links. Only the text came.

It does not matter:

- What comes in twice under one name has the number 1 and not 2, as all the imports of `focus.core`.
- An archive that says a name is in UTF-8 when it is not is refused whole, with what to do. A name that says nothing and is not in UTF-8 is read as the archive says: from its Unicode field, or else in CP437, where an archive made by an old system with another code page can give a wrong letter.
- A language guessed from a few words can be another one than in Rust.
- `[[#Part]]` reads "Part" and not " > Part". `[[Note#Part]]` is three texts, two of them places of the source.
- A link in the name of a shape belongs to that shape, and not to all those whose name holds the same words. An address that starts a program opens nothing.
- A figure keeps its caption as words with their marks, and its `alt` as it is written.
- Nothing inside the text of a link is a link or a tag.
- Footnotes stay where they are written. A block of code named `mermaid` is a block of code.
- The tree has places and no line numbers.
- An HTML table that would need more than 262,144 cells to be filled stays HTML.

## Why it does not stand on the packages of Blood

- `md` gives no place to an inline, and has no footnotes, formulas, wiki links or properties. It cannot read a note again after an edit.
- `yaml` keeps the places of its values to itself, and the links of the properties need them.
- `diff` compares two texts. The one that a note holds is already made, and `syntax` reads `>` and `<` at the start of its lines as plain text.
- The shell of `syntax` is not used: it cuts `-sV` in two, gives a command and `$(…)` the tone of a variable, and splits `/dev/null`. Most of the code in the notes of a security team is shell.

## Where it comes from

`commonmark/` follows the two passes of pulldown-cmark, whose license is in `LICENSE-pulldown-cmark`.
