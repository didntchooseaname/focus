# focus.view.picture

The viewer of a picture of the vault: a tab that shows one file.

```
let (panel, wishes) = Panel.open(root, "pics/map.png")   // wishes the size of the picture
panel.resize(area, scale)                                // when the room or the scale of the screen changes
panel.update(msg, m)                                     // what the reader does
panel.take(news, window, m)                              // what the gallery tells; `window` is its handle
panel.close(window)                                      // gives the textures back
view(mut v, t, m, "viewer", panel)
```

The panel reads nothing and starts nothing: each call gives what it wishes, and its owner does it with `focus.pictures.Gallery` and `ui.desktop`. `Wish.Turn` asks for the next picture of the folder: `beside` finds it in a snapshot, and `Panel.show` shows it. `Panel.facts` is what the foot of the window tells.

| Key | |
|---|---|
| `+` `-` | larger, smaller |
| `0` `1` `2` | the whole picture, its full size, as wide as the window |
| arrows up and down, Page up, Page down, Space, Home, End | go along a picture that is higher than the window |
| Shift with the arrows left and right | go along one that is wider |
| arrows left and right | the picture before, the one after |
| `r`, Shift with `r` | turn to the right, to the left |
| Ctrl with `c` | copy the picture as a PNG |

The wheel moves the picture, and makes it larger with Ctrl. A drag moves it. A double click goes to its full size and back.

## What it does with the pixels

- The gallery makes them as large as they show, on a task. A picture that is made larger asks for more at twice the size, four times and so on, so a step of the zoom costs nothing most of the time. A drawing is drawn again and stays sharp.
- The picture before stays until the next one is there, so going through a folder does not blink.
- A picture higher than a texture can be is several textures, one under the other.

## What differs from the Rust version

- A very long picture, such as the capture of a page, opens at its top and as wide as the window, and not as a thin line.
- The keys move a picture that is larger than the window: only the wheel and the pointer did.
- `2` makes the picture as wide as the window.
- The bar has buttons to turn and to copy.
- The foot of the window tells which picture of the folder this is.
- A picture that cannot be read says which it is: too heavy, no picture that Focus knows, damaged, not there, or refused by the system.
- When the arrows go to a picture that is not read yet, the one before stays.
