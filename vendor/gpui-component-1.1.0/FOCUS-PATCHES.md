# Focus patches to gpui-component 1.1.0

Changes made on top of the vendored release, one line each. They were made on gpui-component 0.13.0 and carried over to each release since.

- `src/input/state.rs`, `src/input/input.rs`, `src/input/mod.rs`: `RightClickMenu`, a global the host sets to replace the built-in menu of a right click in an `Input`, `Textarea` or `Editor` that has no `context_menu` of its own; it is called with the field as an `AnyInputState`, the pointer position and whether the text can change. `AnyInputState::selected_value` and `AnyInputState::hold_for_menu` give the host's menu what it needs from the field.
- `src/input/input.rs`: the `Input` element projects the theme's `accent`, `muted_foreground`, `primary` and `primary_foreground` into `InputEditorStyle::search_match` (gpui-base patch), the colours of the search matches.
- `src/input/input.rs`: an absolute padding set on a multi-line `Input`, `Textarea` or `Editor` element becomes the padding of its text in place of the one the size gives, and is not applied to the frame as well, so `.px_0().py_0()` lays the text flush with its container as it did in 0.5.1, where the note, the Live block and Focus's text areas rely on it.
- `Cargo.toml`, `src/theme/color.rs`: `pastey` 0.2 instead of `paste`, which is unmaintained (same `paste!` macro), and `gpui-macros` 0.3.0 instead of `gpui-pre-macros` 0.3.16.
- `Cargo.toml`, `src/native_menu/windows.rs`: resvg 0.51 instead of 0.49 for the icons of the native Windows menus, the version the rest of Focus uses; usvg 0.51 takes its resolvers apart from the options, and the defaults still draw no text.
