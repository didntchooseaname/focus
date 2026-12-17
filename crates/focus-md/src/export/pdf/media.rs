use base64::Engine as _;
use krilla::image::Image;
use resvg::{tiny_skia, usvg};

use super::text::Picture;
use crate::export::Resolver;
use crate::export::render::{is_url, percent_decode};
use crate::mermaid;

const MAX_IMAGE_BYTES: u64 = 64 << 20;
const MAX_RASTER_PIXELS: f32 = 12_000_000.0;
const RASTER_SCALE: f32 = 3.0;

pub(super) struct Loaded {
    pub(super) image: Image,
    pub(super) size: (f32, f32),
}

pub(super) fn load(resolver: &dyn Resolver, src: &str) -> Option<Loaded> {
    let bytes = match src.strip_prefix("data:") {
        Some(data) => data_url(data)?,
        None if is_url(src) => return None,
        None => {
            let decoded = percent_decode(src);
            let path = resolver.image(&decoded).or_else(|| resolver.image(src))?;
            if std::fs::metadata(&path).ok()?.len() > MAX_IMAGE_BYTES {
                return None;
            }
            std::fs::read(&path).ok()?
        }
    };
    decode(bytes)
}

fn data_url(data: &str) -> Option<Vec<u8>> {
    let (head, body) = data.split_once(',')?;
    if !head.to_ascii_lowercase().starts_with("image/") {
        return None;
    }
    if head.ends_with(";base64") {
        base64::engine::general_purpose::STANDARD
            .decode(body.trim())
            .ok()
    } else {
        Some(percent_decode(body).into_bytes())
    }
}

pub(super) fn decode(bytes: Vec<u8>) -> Option<Loaded> {
    let image = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Image::from_png(bytes.into(), true).ok()?
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Image::from_jpeg(bytes.into(), true).ok()?
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Image::from_gif(bytes.into(), true).ok()?
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Image::from_webp(bytes.into(), true).ok()?
    } else if looks_like_svg(&bytes) {
        return svg(&bytes);
    } else {
        return None;
    };
    let (w, h) = image.size();
    (w > 0 && h > 0).then(|| Loaded {
        image,
        size: (w as f32, h as f32),
    })
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]).to_ascii_lowercase();
    head.trim_start().starts_with('<') && head.contains("<svg")
}

fn fonts() -> usvg::FontdbResolver {
    usvg::FontdbResolver::new(mermaid_rs_renderer::font_database)
}

fn resolvers(fonts: &usvg::FontdbResolver) -> usvg::Resolvers<'_> {
    usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: usvg::ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _, _| None),
        },
        font: fonts,
    }
}

fn raster(tree: &usvg::Tree) -> Option<Image> {
    let size = tree.size();
    let area = (size.width() * size.height()).max(1.0);
    let scale = RASTER_SCALE
        .min((MAX_RASTER_PIXELS / area).sqrt())
        .max(0.05);
    let width = (size.width() * scale).ceil() as u32;
    let height = (size.height() * scale).ceil() as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut rgba = Vec::with_capacity(pixmap.pixels().len() * 4);
    for pixel in pixmap.pixels() {
        let c = pixel.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some(Image::from_rgba8(rgba, width, height))
}

fn svg(bytes: &[u8]) -> Option<Loaded> {
    let fonts = fonts();
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default(), &resolvers(&fonts)).ok()?;
    let size = tree.size();
    Some(Loaded {
        image: raster(&tree)?,
        size: (size.width(), size.height()),
    })
}

pub(super) fn diagram(svg: &mermaid::Svg) -> Option<Picture> {
    let fonts = fonts();
    let tree =
        usvg::Tree::from_str(&svg.svg, &usvg::Options::default(), &resolvers(&fonts)).ok()?;
    Some(Picture {
        image: raster(&tree)?,
        width: svg.width * 0.75,
        height: svg.height * 0.75,
    })
}
