mod draw;
mod flow;
mod fonts;
mod media;
mod page;
mod text;

#[cfg(test)]
mod tests;

use super::{HtmlOptions, Resolver};

pub(super) fn render(
    source: &str,
    options: &HtmlOptions,
    resolver: &dyn Resolver,
) -> anyhow::Result<Vec<u8>> {
    let system = fonts::system_fallbacks(&format!("{}\n{source}", options.title));
    let fonts = fonts::Fonts::new(&system)?;
    write(source, options, resolver, &fonts, true)
        .or_else(|_| write(source, options, resolver, &fonts, false))
        .or_else(|_| write(source, options, resolver, &fonts::Fonts::new(&[])?, false))
}

fn write(
    source: &str,
    options: &HtmlOptions,
    resolver: &dyn Resolver,
    fonts: &fonts::Fonts,
    images: bool,
) -> anyhow::Result<Vec<u8>> {
    let sheet = page::Sheet::A4;
    let mut writer = flow::Writer::new(fonts, resolver, options, sheet.content_height(), images);
    let rows = writer.document(source, sheet.content_width());
    let placed = page::paginate(rows, sheet.content_height());
    page::Emit {
        fonts,
        sheet,
        title: options.title.trim(),
        lang: &options.lang,
    }
    .document(&placed)
}
