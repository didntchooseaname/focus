# focus.pdf

Reads PDF documents: their pages as pictures and as words, their outline and their links. It has no window, no file and no
network: bytes come in.

```blood
let d = Document.open(move bytes, password)?
d.lend_fonts(fonts)                              // for the fonts that a document names and does not have
let size = d.page_size(0)                        // in points
let sheet = d.paint(0, Region { scale: 2.0, x: 0, y: 0, w: 1190, h: 1684 })
let words = d.words(0)
let parts = words.find("a phrase")               // `words.frames(part)` says where it is
let titles = d.outline()
let links = d.links(0)
```

## Files

- `document.blood`: the document, and its values by their keys. `pages.blood`: the tree of pages, and their sizes.
  `places.blood`: the outline, the links, and where they lead. `paint.blood`: a part of a page as pixels. `words.blood`: the
  text of a page in rows.
- `file/`: the format. `objects.blood` and `reading.blood` read values, `places.blood` where they are, `rebuild.blood` finds
  them in a damaged file, `streams.blood` and `inflate.blood` unpack them, `scans.blood` those of scanners and fax
  machines with `focus.scans`, `lock.blood` and `aes.blood` open a locked file.
- `run/`: what a page says to do. `content.blood` follows it, `state.blood` is what it has set, `texts.blood` writes,
  `things.blood` shows forms, masks and the parts that may be shut, `marks.blood` what was laid over a page.
  `pictures.blood`, `patterns.blood` and `shadings.blood` paint what is no plain color. `photos.blood` reads the JPEG that
  the package `image` does not give as they are stored: in CMYK, in other spaces, with `Decode`, or cut before their end.
- `look/`: `canvas.blood` puts shapes on each other with `svg`, `blending.blood` mixes their colors, `colors.blood`,
  `functions.blood` and `program.blood` say what a color is.
- `letters/`: the fonts. TrueType and OpenType (`truetype`, `compact`), Type 1 (`type1`), what a code stands for (`codes`,
  `names`, `alphabets`), `face.blood` puts them together, `stand.blood` lends a font of the app where a document has none.

## What it promises

- A document is hostile. What is damaged reads as nothing, what goes in circles stops, and a page has a limit on the bytes
  that it unpacks, on the words that it says and on the pixels that it covers.
- No program, no form and no address of a document is ever followed: `links` says where they lead, and leaves out those that
  start something.

## What is not there

- Pictures whose data are damaged from the start, or in the fast coder of JPEG 2000. A grey place stands for them, and
  `Painted.lacks_pictures` says so.
- The colors that a picture in JPEG 2000 hides by their numbers (`/Mask` as a list), and `/Matte`.
- Letters of Chinese, Japanese and Korean fonts that the document does not have: their words are read, and not painted.
- Groups that let through what is under them (`/I false`) mix their colors as if nothing was there, and `/K` is not followed.
- Marks without a picture of their own that are notes, stamps, polygons or texts, and the arrows of lines.
- Streams in Brotli, and passwords with letters beyond ASCII in a lock of AES with 256 bits (SASLprep).
