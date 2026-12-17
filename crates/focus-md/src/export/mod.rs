mod files;
mod markdown;
mod pdf;
mod render;
mod style;

#[cfg(test)]
mod security_tests;

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeColors {
    #[default]
    Soft,
    Mono,
}

#[derive(Debug, Clone)]
pub struct Labels {
    pub copy: String,
    pub copied: String,
    pub diagram: String,
    pub detected: String,
    pub properties: String,
    pub footnotes: String,
    pub back_to_text: String,
    pub callout_titles: Vec<(String, String)>,
}

impl Default for Labels {
    fn default() -> Self {
        Labels {
            copy: "Copy".into(),
            copied: "Copied".into(),
            diagram: "Diagram".into(),
            detected: "detected".into(),
            properties: "Properties".into(),
            footnotes: "Footnotes".into(),
            back_to_text: "Back to text".into(),
            callout_titles: Vec::new(),
        }
    }
}

impl Labels {
    pub(crate) fn callout_title(&self, kind: &str) -> String {
        let lower = kind.trim().to_lowercase();
        match self.callout_titles.iter().find(|(k, _)| *k == lower) {
            Some((_, label)) => label.clone(),
            None => crate::callout_kind(kind).1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HtmlOptions {
    pub title: String,
    pub dark: bool,
    pub embed_images: bool,
    pub render_mermaid: bool,
    pub embed_fonts: bool,
    pub code_colors: CodeColors,
    pub lang: String,
    pub labels: Labels,
}

impl Default for HtmlOptions {
    fn default() -> Self {
        HtmlOptions {
            title: String::new(),
            dark: true,
            embed_images: true,
            render_mermaid: true,
            embed_fonts: true,
            code_colors: CodeColors::Soft,
            lang: "en".into(),
            labels: Labels::default(),
        }
    }
}

pub trait Resolver {
    fn image(&self, src: &str) -> Option<PathBuf>;
    fn link(&self, target: &str, anchor: Option<&str>) -> Option<String>;
    fn embed(&self, target: &str) -> Option<String>;
    fn include(&self, _path: &str) -> Option<String> {
        None
    }
}

pub fn to_html(source: &str, options: &HtmlOptions, resolver: &dyn Resolver) -> String {
    render::page(source, options, resolver)
}

pub fn to_html_fragment(source: &str, resolver: &dyn Resolver) -> String {
    render::fragment(source, resolver)
}

pub fn to_standard_markdown(source: &str, resolver: &dyn Resolver) -> String {
    markdown::to_standard(source, resolver)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfEngine {
    #[default]
    Auto,
    Browser,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfPrinter {
    Browser,
    Native,
}

pub fn pdf_available() -> bool {
    files::pdf_available()
}

pub fn choose_printer(engine: PdfEngine, browser_found: bool) -> Option<PdfPrinter> {
    match (engine, browser_found) {
        (PdfEngine::Native, _) | (PdfEngine::Auto, false) => Some(PdfPrinter::Native),
        (PdfEngine::Auto | PdfEngine::Browser, true) => Some(PdfPrinter::Browser),
        (PdfEngine::Browser, false) => None,
    }
}

pub fn pdf_printer(engine: PdfEngine) -> Option<PdfPrinter> {
    choose_printer(engine, engine != PdfEngine::Native && pdf_available())
}

pub fn html_to_pdf(html_file: &Path, pdf_file: &Path) -> anyhow::Result<bool> {
    files::html_to_pdf(html_file, pdf_file)
}

pub fn to_pdf(
    source: &str,
    options: &HtmlOptions,
    resolver: &dyn Resolver,
) -> anyhow::Result<Vec<u8>> {
    pdf::render(source, options, resolver)
}

pub fn note_to_pdf(
    source: &str,
    options: &HtmlOptions,
    engine: PdfEngine,
    resolver: &dyn Resolver,
    pdf_file: &Path,
) -> anyhow::Result<Option<PdfPrinter>> {
    let Some(printer) = pdf_printer(engine) else {
        return Ok(None);
    };
    let printed = match printer {
        PdfPrinter::Browser => {
            let html = to_html(
                source,
                &HtmlOptions {
                    embed_images: true,
                    ..options.clone()
                },
                resolver,
            );
            files::print_html(&html, pdf_file)
        }
        PdfPrinter::Native => Ok(false),
    };
    match (printer, printed) {
        (PdfPrinter::Browser, Ok(true)) => Ok(Some(PdfPrinter::Browser)),
        (PdfPrinter::Browser, Err(error)) if engine == PdfEngine::Browser => Err(error),
        (PdfPrinter::Browser, Ok(false)) if engine == PdfEngine::Browser => Ok(None),
        _ => {
            let bytes = to_pdf(source, options, resolver)?;
            files::write_new(pdf_file, &bytes)?;
            Ok(Some(PdfPrinter::Native))
        }
    }
}

pub fn zip(files: &[(PathBuf, PathBuf)], destination: &Path) -> anyhow::Result<u64> {
    files::zip(files, destination)
}
