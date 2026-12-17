# Focus patches to gpui_platform_linux 0.3.0

Vendored from the crates.io package (Apache-2.0). The patches were made on gpui-pre-linux 0.3.16 and carried over by a three-way merge.

- `src/linux/wayland/window.rs`: `activate` presents the XDG activation token kept by `gpui::set_activation_token` when there is one, instead of asking the compositor for a token of its own, which it refuses without recent input; a second launch of Focus brings the running window forward this way.
- `src/linux/wayland/client.rs`: the cursor takes its initial size from `XCURSOR_SIZE` (8 to 256, else 24); it was fixed at 24, and a compositor without the settings portal never corrects it.
- `src/linux/x11/client.rs`: the refresh period comes from the RandR mode of the CRTC under the window's centre, else of the first CRTC with a mode; it came from the first CRTC listed, the wrong one on a machine with two screens at different rates.
- `src/linux/wayland/client.rs`: a drag of files out of a window offers the Copy action only; upstream also offered Move, and a file manager that takes it moves a note out of the vault when the user drags it out of the file tree.
- `Cargo.toml`, `src/linux/platform.rs`, `src/linux/power.rs`: ashpd 0.14 instead of 0.13, on zbus 6 rather than zbus 5, whose `zvariant` and `zbus_names` are unmaintained. Its inhibit flags are bitflags (`InhibitFlags::SUSPEND`) and the zbus 6 proxy builder sets the destination and path without a `Result`.
- `Cargo.toml`: accesskit 0.25.2 and accesskit_unix 0.24.2 instead of 0.24 and 0.22.
