# Focus patches to gpui_renderer_wgpu 0.3.0

Vendored from the crates.io package (Apache-2.0). The patches were made on gpui-pre-wgpu 0.3.16 and carried over by a three-way merge.

- `src/cosmic_text_system.rs`: the system face "Noto Color Emoji" is removed from the font database at start (about 38 MiB of heap once an emoji is shaped); after `add_fonts`, the embedded "Noto Emoji" face is registered under that name at every weight from 100 to 900, since cosmic-text falls back to emoji by that name and only at the exact requested weight.
- `src/cosmic_text_system.rs`, `src/font_weight.rs` (new): cosmic-text takes a script fallback family only at the exact requested weight, so a Sora 600 title in Chinese skipped Noto Sans CJK SC (no 600 face) and fell on a serif CJK face. `offer_fallbacks_at_every_weight` gives Noto Sans CJK SC and Noto Sans Arabic a face at every weight from 100 to 900, the face CSS font matching picks for it (`nearest_weight`), at start and after `add_fonts`; Source Han Sans SC answers under the name Noto Sans CJK SC when the latter is missing.
- `Cargo.toml`, `src/cosmic_text_system.rs`: `has_color_glyphs` looks for the COLR, CBLC and CBDT, or sbix tables with skrifa 0.50 instead of ttf-parser, which is unmaintained; on the 1179 faces of a Linux system both give the same answer.
