# focus.pictures

Reads the pictures of a note while the window goes on: first how large they are, so that the page can
leave their room, then their pixels at the size they are shown.

```blood
let g = Gallery.new(faces)?              // the folder of the fonts, for the words of an SVG
scope {
    let work = fork { g.serve() }
    g.want(Want { source: .File { root, path }, w: 728, h: 0 })
    for news in move g.news() {              // when `g.descriptor()` is ready
        match move news {
            .Size { source, w, h } => ..     // once, before the pixels
            .Pixels { source, w, h, rgba } => ..
            .Refused { source, why } => ..
        }
    }
    g.keep(sources)                          // what is still on the page
    g.close()
    work.join_ok()
}
g.release()
```

- `gallery.blood`: what the window calls. `desk.blood`: what it waits for.
- `work.blood`: the tasks. One reads the sizes of files and nothing else, two read their pixels, two ask servers.
- `decode.blood`: PNG, JPEG, WebP, GIF, BMP and SVG, from their bytes to a box. `turn.blood`: how the camera was held.
- `tiff.blood`: TIFF of 1 to 16 bits, in strips or tiles, plain, LZW, Deflate or PackBits; grey, RGB, CMYK and palettes. `ico.blood`: the largest image of an icon.
- `films.blood`: the task that plays what moves. `reel.blood`: the images of a GIF or a WebP one after the other. `webp.blood`: the frames of a WebP, laid over each other.
- `files.blood`: the files of a vault. `addresses.blood` and `servers.blood`: what is on the internet.
- `shelf.blood`: the last pictures, for when the window changes its size.

## What it promises

- A size is told before any pixel of that picture, and the sizes of files do not wait for the pictures
  that are decoded. They come from the first 128 KiB of a file.
- A picture that the reader turned is asked for with its `quarter`: a task turns the pixels, and not the window.
- `copy_png` gives a whole picture as a PNG, for the clipboard.
- After `keep`, `news` tells nothing of a picture that is not among those kept. A request for it is stopped.
- Those that show pictures each have a seat: the viewer 0, the pages 1. Two seats can have the same picture in
  two boxes, `keep` speaks for one of them, and the news say for whom they are.
- The last box that a seat asked for a picture is the one that is filled. A photo is never made larger than
  it is, and an SVG is drawn at the size of its box.
- A file is read again when its length, its date or its place on the disk changed.
- A path does not leave the vault, by `..` or by a link. A pipe or a device is not opened.
- Nothing is allocated from what a file says before its limits: 128 MiB for a file, 16 MiB for an SVG,
  32 MiB for an answer, 64 million pixels for a picture, 16 million for a drawing. Two pictures of more than 16
  million pixels are not decoded at once. The shelf has 128 MiB.
- A request goes only where `want` or `measure` gave an address, over https, and only to the internet:
  not to this machine nor to the network around it, whatever a name or another server leads to.

## What moves

- `.Pixels` says `nature: .Moving` for a GIF or a WebP with more than one image. It stays on its first one until `play` names it, with its box and its seat. `play` gives the whole list of what is in sight for a seat: what is not in it stops, and gives its memory back.
- `set_motion(.Still)` holds all films where they are. The window says it when another one has the keyboard, and when the settings or the desktop ask for less motion.
- An image stays as long as the file says, 20 ms at least. One that says 10 ms or less stays 100 ms, as in browsers. A film plays as many times as it says.
- The window hears of one image of a film at a time: the next is not made before the last was taken. Making images takes half of one processor at most.
- A film has 32 MiB and 4 million pixels at most, and all of them share 128 MiB. One that is over that stays on its first image. The rest waits without waking anything.

## How long it takes

On the machine where Focus is written, with other work on it:

| Picture | Its size | Its pixels, 800 wide | For another width |
| --- | --- | --- | --- |
| Capture of a window, PNG, 1600 x 1000 | 0.4 ms | 22 ms | 6 ms |
| WebP, 1600 x 1000 | 0.4 ms | 21 ms | 6 ms |
| Photo, JPEG of 1.8 MB, 4000 x 3000 | 0.4 ms | 200 ms | 9 ms |
| Photo with much noise, JPEG of 18 MB | 0.4 ms | 520 ms | 6 ms |
| PNG, 6000 x 4000 | 0.4 ms | 250 ms | 280 ms |
| SVG of 12 KB | 0.3 ms | 2.4 ms | 2 ms |

The nine sizes of a page with five of these large pictures came within 4 ms, before the first pixels.

## What differs from the Rust version

- The size comes before the picture, so the page does not move when a picture appears.
- A picture is reduced to the box it has on this screen, and not to 1520 pixels: sharp on a dense
  screen, and lighter in a narrow window. A new width does not decode it again.
- A photo stands as the camera was held.
- The words of an SVG are drawn with the fonts of Focus, whatever fonts the machine has: `focus.md.svg_with_words` says how.
- A file that changed is read again without closing the note.
- A picture that is not on the page any more is not decoded, and its request is stopped.
- An address must be one of https, where http was taken. An SVG from a server is shown, because nothing in it can run or load.
- A GIF and a WebP that move play. They showed their first image.
- A refusal is a reason that the page can put in words, and not the words of a library.

Not there:

- AVIF, TGA, QOI, PNM, HDR, EXR and DDS are `UnknownFormat`. All but AVIF were read before. So is a TIFF in JPEG, in a code of fax machines, in YCbCr, in numbers with a fraction or of more than 4 GiB, and only the first page of a TIFF shows.
- A PNG that moves (APNG) shows its first image.
