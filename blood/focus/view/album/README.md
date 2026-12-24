# focus.view.album

The pictures of the notes that show. `focus.page` says which pictures it has near the window and how large; the
album finds them in the vault, asks `focus.pictures` for them, gives the window their pixels, and takes them back.
It has the font of the formulas and the colors of the drawings too, and the words for one that is wrong. It finds the notes
that a note embeds, and has their texts read. There is one album for the window, whatever the number of notes that show.

```blood
let album = Album.new(1)                         // its seat in the gallery; the viewer has 0
album.set_colors(tokens)                         // again when the theme changes: the drawings follow at the next `tend`

for news in hands.pictures.news() { let _ = album.take(news, window) }
let _ = album.take_text(note, text)              // the vault read the text of a note, or could not

let settled = page.settle(window)                // for each page that shows
let tended = album.tend(tab, mut page, Place { root, note, remote, scale, window }, reader, texts)
for wish in tended.wishes { wish.grant(hands.pictures, album) }
for note in tended.texts { hands.desk.read(reader, note) }
if tended.page == .Something { page.settle(window) }

if album.wants_font() && album.read_font(file) == .Something { /* tend each page again */ }

album.rest(tab, mut page, window)                // the page does not show for now, or is about to close
album.leave(tab)                                 // it is closed
album.close(window)                              // the vault is closed
```

`tab` is a number of the owner that no other page has. `remote` is what the settings say of the pictures of servers.

- `album.blood`: what the window calls. `stand.blood`: what a page is told. `wishes.blood`: what the gallery is
  asked, and what the window gives back. `letters.blood`: the formulas. `drawings.blood`: the drawings.
  `guests.blood`: the notes that show in others.
- `read_font` reads a file of 1.5 MB, the first time that a note has a formula, and never again. It takes 1 to 11 ms.
- `films` gives the GIF and the WebP that move and that a page has in sight, for `Gallery.play`. Ask it after `tend` and `rest`.
- `tend` lays out the formulas and the drawings near the window, and eight of the others. Tend an idle page again while the answer is
  `.Something`: the bar of the window then says how long the note is.

## What it promises

- The sizes of all the pictures of a note are asked for at once, those near the window first, and their pixels only
  near the window. A page moves once for each size, and not when the pixels come.
- A server is asked only as the settings say: never, once the reader pressed on a picture of the note, or when the
  picture is about to show. One press counts for the note as long as its page is open, and for no other note.
- A picture has the pixels that it needs on this screen, for the largest of the places where it shows.
- What is far goes back to the window beyond 32 MiB, the oldest first; all of it when its page closes. What is near
  takes 192 MiB at most, and a picture 48 MiB: beyond that they are less sharp.
- A file that was written again is read again, and the picture of before shows until then. One that comes into the
  vault shows where its name was missing.
- What a note names out of the vault is not read.
- A note that is embedded is read once for all the pages that show it, however often they are tended. It is read again when its
  file changed, or when its name leads to another note, and what it said shows until then. A name that leads nowhere, out of the
  vault, to a canvas, to a file that is no note or to a note of more than 1 MiB says so in its place, and shows the note as
  soon as there is one.
- A page without an embedded note pays one question for all this.

## What differs from the Rust version

- The textures of a page are given back when they are far, and not when the note closes.
- A picture that a server did not give is asked for again by a press. A note had to be opened again.
- The words say what to do: press to load, press to ask again.
- An address has to start with https.
- A drawing that is wrong says in words what is wrong and in which line. The code showed without a word.
- A picture whose bytes are in the note (`data:`) is refused in words, as before.
