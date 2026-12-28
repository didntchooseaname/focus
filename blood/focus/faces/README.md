# `focus.faces`

The fonts of Focus as `focus.md.Fonts`, read from the folder that the application has them in. It is the one place that knows the names of their files.

- `page_fonts(folder)` for a page, which the browser of the reader completes: it leans and thickens what is not there.
- `paper_fonts(folder)` for a PDF, which has no other letters than those. The emoji are there twice: in color, and as lines for what can only draw lines.

A file that is not there or cannot be read is left out. Without any, `focus.md.export_pdf` fails with `NoFont`.
