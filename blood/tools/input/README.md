# `tools.input`

Prints what a window receives, to compare it with what was pressed. The scripts run it in a private compositor without a screen: nothing reaches the desktop.

- `check.sh PROBE POINTER`: keys, dead keys, clicks, wheel notches and the fingers on a touchpad.
- `layouts.sh PROBE KEYBOARD`: the same keys on a US, a French and a Russian keyboard, with Shift, AltGr and Caps Lock.
- `methods.sh PROBE KEYBOARD METHOD`: a field on X11 with an input method that is made up, one that is slow, one that says nothing and one that ends. The probe is then started with `field`: a text is written at (10, 20), Tab makes it a secret, and Tab again ends it. Sway and Xwayland are needed, and no daemon and no bus of who runs it is asked anything.
- `pointer.c`: a virtual mouse. It is built with `wlr-virtual-pointer-unstable-v1.xml`.
- `keyboard.c`: a virtual keyboard that has a real layout and is given the codes of its keys. `wtype` makes a layout of its own, where a key has one symbol. It is built with `virtual-keyboard-unstable-v1.xml`:

      wayland-scanner client-header virtual-keyboard-unstable-v1.xml virtual-keyboard.h
      wayland-scanner private-code virtual-keyboard-unstable-v1.xml virtual-keyboard.c
      cc keyboard.c virtual-keyboard.c -o keyboard $(pkg-config --cflags --libs xkbcommon wayland-client)
- `method.c`: an input method for these checks, `method SOCKET`, which speaks as much of IBus as a window does and prints what the window tells it. Letters wait and show, Space writes 你好 for them, Backspace takes one back, and any other key writes them as they are. `1` has its answer 800 ms later, `2` after 100 ms, and `3` gives the key `z` in its place:

      cc method.c -o method $(pkg-config --cflags --libs dbus-1)
