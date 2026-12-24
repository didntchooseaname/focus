# focus.scans

Reads the pictures of scanners and of fax machines that a PDF document can hold, and that no other package of the app reads:
the three forms of fax (ITU-T T.4 and T.6), JBIG2 (T.88) and JPEG 2000 (T.800). Bytes come in, points come out: it has no window, no file and no network.

```blood
let sheet = fax(bytes, FaxFacts { form: .Chained, columns: 4_960 })?
let page = jbig2(bytes, globals)?
let own = jpeg2000(bytes, PictureWish { step: 3 })?
sheet.has_ink(x, y)                      // or `sheet.bits`: rows of whole bytes, where 1 is ink
```

- `sheet.blood`: a picture in two colors, eight points in a byte.
- `fax.blood`: the rows of a fax, `fax_codes.blood`: its codes. `LineByLine` is group 3 in one dimension, `Mixed` is group 3 in
  two, `Chained` is group 4. In a PDF document they are a `K` of zero, more, and less.
- `arithmetic.blood`: the adaptive binary coder that JBIG2 and JPEG 2000 share, `bits.blood`: plain bits.
- `jbig2/`: one page of JBIG2, as a PDF document has it, or as a file. `jbig2.blood` goes through the segments, `regions.blood`
  reads what each says of itself, `symbols.blood`, `texts.blood`, `halftones.blood`, `generic.blood` and `refined.blood` draw,
  `values.blood` hides whether numbers come from the coder or from the tables of `huffman.blood`.
- `jpeg2000/`: a JP2 file or a bare stream. `boxes.blood` reads what is around the stream, `headers.blood` its marks,
  `tiles.blood` lays out a tile, `packets.blood` finds the bytes of each block, `blocks.blood` reads the blocks, `waves.blood`
  puts the sizes together, `jpeg2000.blood` and `pictures.blood` make points of them.

`jpeg2000` gives one byte for each ink. `PictureWish.step` says how many points of the picture are one of the screen: the picture
then comes back two, four or more times smaller, which is most of the work saved. `PaletteUse.Skipped` gives the numbers of a
table of colors, for a document that has its own table.

## What it promises

- The bytes are hostile. Every size is held against a limit before there is memory for it, every loop ends with the data, and
  what cannot be read is a `Refusal`: nothing stops the app.
- A side has 1 000 000 points at the most, and a picture in two colors 128 MiB. A page of JBIG2 has the work of one such picture to
  spend on all of its parts.
- A fax gives the rows that come before the damage. When it marks the ends of its rows, a row that is damaged does not take those
  after it.
- A page of JBIG2 gives the parts that come before the damage.
- A picture in JPEG 2000 has 64 million samples at the most, all inks counted. A larger one comes back smaller when it has sizes to
  give, and is refused when it has not. A tile that is damaged stays black, and the others are shown.

The code is written for Focus from the recommendations of the ITU. The numbers of `jbig2/huffman_tables.blood`, those of annex B of
T.88, were taken from blood-pdf: see `NOTICE`.

JBIG2 is read whole but for what its amendments added: symbols in color, and the template of twelve points.

JPEG 2000 is read without its extensions: the fast coder of part 15 (`UnknownForm`), and what part 2 adds. A picture has 64
components at the most. Samples of more than eight bits are cut to eight, and an ICC profile only says how many inks there are.
