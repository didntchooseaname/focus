use std::path::{Path, PathBuf};
use std::sync::Arc;

use focus_md::export::{HtmlOptions, PdfEngine, PdfPrinter, Resolver, choose_printer, to_pdf};
use hayro::hayro_interpret::font::GlyphRun;
use hayro::hayro_interpret::hayro_cmap::BfString;
use hayro::hayro_interpret::kurbo::{BezPath, Rect};
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, TransformExt as _, interpret_page,
};
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Array, Dict, Name};
use hayro::hayro_syntax::page::Page;

struct Vault(PathBuf);

impl Resolver for Vault {
    fn image(&self, src: &str) -> Option<PathBuf> {
        let path = self.0.join(src);
        path.is_file().then_some(path)
    }

    fn link(&self, target: &str, _: Option<&str>) -> Option<String> {
        Some(format!("{target}.html"))
    }

    fn embed(&self, _: &str) -> Option<String> {
        None
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf")
}

fn options(title: &str) -> HtmlOptions {
    HtmlOptions {
        title: title.into(),
        lang: "en".into(),
        ..HtmlOptions::default()
    }
}

fn every_element() -> Vec<u8> {
    let source = std::fs::read_to_string(fixtures().join("Every element.md")).unwrap();
    to_pdf(&source, &options("Every element"), &Vault(fixtures())).unwrap()
}

#[derive(Default)]
struct Seen {
    text: String,
    images: usize,
}

impl<'a> Device<'a> for Seen {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {
        self.images += 1;
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {
        for glyph in run.glyphs() {
            match glyph.as_unicode() {
                Some(BfString::Char(c)) => self.text.push(c),
                Some(BfString::String(s)) => self.text.push_str(&s),
                None => {}
            }
        }
        self.text.push(' ');
    }
}

fn seen(page: &Page<'_>) -> Seen {
    let (width, height) = page.render_dimensions();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        page.initial_transform(true).to_kurbo(),
        Rect::new(0.0, 0.0, f64::from(width), f64::from(height)),
        &cache,
        page.xref(),
        InterpreterSettings::default(),
    );
    let mut seen = Seen::default();
    interpret_page(page, &mut context, &mut seen);
    seen
}

fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

struct Link {
    uri: Option<String>,
    internal: bool,
}

fn links(page: &Page<'_>) -> Vec<Link> {
    let Some(annots) = page.raw().get::<Array<'_>>(b"Annots") else {
        return Vec::new();
    };
    annots
        .iter::<Dict<'_>>()
        .filter(|a| {
            a.get::<Name<'_>>(b"Subtype")
                .is_some_and(|n| n.as_str() == "Link")
        })
        .map(|a| {
            let uri = a
                .get::<Dict<'_>>(b"A")
                .and_then(|action| action.get::<hayro::hayro_syntax::object::String<'_>>(b"URI"))
                .map(|s| String::from_utf8_lossy(s.as_bytes()).into_owned());
            Link {
                uri,
                internal: a.contains_key(b"Dest"),
            }
        })
        .collect()
}

#[test]
fn the_native_writer_turns_every_element_into_a_readable_pdf() {
    let bytes = every_element();
    assert!(bytes.starts_with(b"%PDF-"));
    let pdf = Pdf::new(Arc::new(bytes)).expect("hayro reads the PDF back");
    let pages = pdf.pages();
    assert!(pages.len() >= 3, "{} pages", pages.len());
    for page in pages.iter() {
        let (w, h) = page.base_dimensions();
        assert!(
            (w - 595.28).abs() < 0.5 && (h - 841.89).abs() < 0.5,
            "{w}x{h}"
        );
    }
    let seen: Vec<Seen> = pages.iter().map(|p| seen(p)).collect();
    let all = squeeze(&seen.iter().map(|s| s.text.as_str()).collect::<String>());
    for expected in [
        "Everyelement",
        "Overview",
        "boldwords",
        "italicwords",
        "inlinecode",
        "clickablelink",
        "Nestedbullet",
        "Deeperbullet",
        "Anopentask",
        "Afinishedtask",
        "Ablockquote",
        "Mindthegap",
        "fnmain()",
        "println!",
        "plaintextblockwithoutalanguage",
        "élève,garçon,où,déjà,Noël,cœur",
        "OpenSSH",
        "10.0.0.40",
        "Webmin",
        "Thelastparagraphofthenote.",
        "Thefootnotetext",
        "draft",
    ] {
        assert!(all.contains(expected), "missing {expected:?} in {all}");
    }
    let last = squeeze(&seen.last().unwrap().text);
    let count = pages.len();
    assert!(last.contains(&format!("{count}/{count}")), "{last}");
    let images: usize = seen.iter().map(|s| s.images).sum();
    assert_eq!(images, 3, "chart.png, photo.jpg and the inline dot.png");
    let links: Vec<Link> = pages.iter().flat_map(|p| links(p)).collect();
    let uris: Vec<&str> = links.iter().filter_map(|l| l.uri.as_deref()).collect();
    assert!(uris.contains(&"https://example.org/focus-pdf"), "{uris:?}");
    assert!(uris.contains(&"https://example.com/auto"), "{uris:?}");
    assert!(
        links.iter().filter(|l| l.internal).count() >= 2,
        "the heading jump and the footnote reference link inside the document"
    );
}

#[test]
fn a_long_table_repeats_its_header_on_the_next_page() {
    let pdf = Pdf::new(Arc::new(every_element())).unwrap();
    let texts: Vec<String> = pdf.pages().iter().map(|p| squeeze(&seen(p).text)).collect();
    let with_rows: Vec<&String> = texts.iter().filter(|t| t.contains("10.0.0.")).collect();
    assert!(with_rows.len() >= 2, "the table spans two pages");
    for page in with_rows {
        assert!(
            page.contains("HostPortServiceNotes"),
            "every page of the table carries its header: {page}"
        );
    }
}

#[test]
fn arabic_text_is_shaped_and_searchable_and_chinese_does_not_break_the_page() {
    let source = "# عنوان\n\nمرحبا بالعالم، هذا نص عربي.\n\nMixed English عربي text.\n\n这是中文文本。\n\nEmoji 🙂 end.\n";
    let bytes = to_pdf(source, &options("عنوان"), &Vault(fixtures())).unwrap();
    let pdf = Pdf::new(Arc::new(bytes)).unwrap();
    assert_eq!(pdf.pages().len(), 1);
    let text = squeeze(&seen(&pdf.pages()[0]).text);
    let visual: String = text.chars().rev().collect();
    for word in ["Mixed", "English", "end."] {
        assert!(text.contains(word), "missing {word:?} in {text}");
    }
    for word in ["مرحبا", "بالعالم", "عربي"] {
        assert!(visual.contains(word), "missing {word:?} in {text}");
    }
}

#[test]
fn images_that_do_not_decode_are_left_out_instead_of_failing_the_export() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pdf_broken_image");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("broken.png"), b"\x89PNG\r\n\x1a\nnot really a png").unwrap();
    std::fs::write(dir.join("broken.jpg"), b"\xff\xd8\xff\xe0 truncated").unwrap();
    let bytes = to_pdf(
        "Before\n\n![[broken.png]]\n\n![x](broken.jpg)\n\nAfter\n",
        &options("Broken"),
        &Vault(dir),
    )
    .unwrap();
    let pdf = Pdf::new(Arc::new(bytes)).unwrap();
    let text = squeeze(&seen(&pdf.pages()[0]).text);
    assert!(text.contains("Before") && text.contains("After"), "{text}");
}

#[test]
fn an_empty_note_still_gives_one_page() {
    let bytes = to_pdf("", &options(""), &Vault(fixtures())).unwrap();
    let pdf = Pdf::new(Arc::new(bytes)).unwrap();
    assert_eq!(pdf.pages().len(), 1);
}

#[test]
fn the_browser_is_used_when_found_and_focus_writes_the_pdf_otherwise() {
    assert_eq!(
        choose_printer(PdfEngine::Auto, true),
        Some(PdfPrinter::Browser)
    );
    assert_eq!(
        choose_printer(PdfEngine::Auto, false),
        Some(PdfPrinter::Native)
    );
    assert_eq!(
        choose_printer(PdfEngine::Native, true),
        Some(PdfPrinter::Native)
    );
    assert_eq!(
        choose_printer(PdfEngine::Native, false),
        Some(PdfPrinter::Native)
    );
    assert_eq!(
        choose_printer(PdfEngine::Browser, true),
        Some(PdfPrinter::Browser)
    );
    assert_eq!(choose_printer(PdfEngine::Browser, false), None);
}

#[test]
fn note_to_pdf_with_the_native_engine_writes_a_new_file_and_never_overwrites() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pdf_native_write");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("out.pdf");
    let printer = focus_md::export::note_to_pdf(
        "# Hello\n\nBody\n",
        &options("Hello"),
        PdfEngine::Native,
        &Vault(fixtures()),
        &target,
    )
    .unwrap();
    assert_eq!(printer, Some(PdfPrinter::Native));
    let first = std::fs::read(&target).unwrap();
    assert!(first.starts_with(b"%PDF-"));
    assert!(
        focus_md::export::note_to_pdf(
            "other",
            &options("Hello"),
            PdfEngine::Native,
            &Vault(fixtures()),
            &target,
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&target).unwrap(), first);
    #[cfg(unix)]
    {
        let link = dir.join("link.pdf");
        std::os::unix::fs::symlink(dir.join("elsewhere.pdf"), &link).unwrap();
        assert!(
            focus_md::export::note_to_pdf(
                "x",
                &options("x"),
                PdfEngine::Native,
                &Vault(fixtures()),
                &link,
            )
            .is_err()
        );
        assert!(!dir.join("elsewhere.pdf").exists());
    }
}
