use std::borrow::Cow;

use gpui::App;

const FILES: [&[u8]; 18] = [
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../../assets/fonts/Inter-SemiBoldItalic.ttf"),
    include_bytes!("../../../assets/fonts/Sora-Regular.ttf"),
    include_bytes!("../../../assets/fonts/Sora-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/Sora-Bold.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Italic.ttf"),
    include_bytes!("../../../assets/fonts/NotoSansArabic-Regular.ttf"),
    include_bytes!("../../../assets/fonts/NotoSansArabic-Medium.ttf"),
    include_bytes!("../../../assets/fonts/NotoSansArabic-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/NotoEmoji-Regular.ttf"),
    include_bytes!("../../../assets/icons/lucide.ttf"),
];

pub fn text_faces() -> [&'static [u8]; 3] {
    [FILES[0], FILES[1], FILES[2]]
}

pub fn install(cx: &mut App) -> anyhow::Result<()> {
    cx.text_system()
        .add_fonts(FILES.iter().map(|bytes| Cow::Borrowed(*bytes)).collect())
}

#[cfg(test)]
#[path = "../../../vendor/gpui_renderer_wgpu-0.3.0/src/font_weight.rs"]
mod font_weight;

#[cfg(test)]
mod fallback_tests {
    use super::font_weight::nearest_weight;

    const CJK: [u16; 7] = [100, 300, 350, 400, 500, 700, 900];
    const ARABIC: [u16; 3] = [400, 500, 600];

    #[test]
    fn a_semibold_title_falls_back_to_the_bold_cjk_face() {
        assert_eq!(nearest_weight(600, &CJK), Some(700));
        assert_eq!(nearest_weight(800, &CJK), Some(900));
        assert_eq!(nearest_weight(400, &CJK), Some(400));
        assert_eq!(nearest_weight(450, &CJK), Some(500));
        assert_eq!(nearest_weight(200, &CJK), Some(100));
    }

    #[test]
    fn arabic_beyond_its_faces_takes_the_nearest() {
        assert_eq!(nearest_weight(700, &ARABIC), Some(600));
        assert_eq!(nearest_weight(900, &ARABIC), Some(600));
        assert_eq!(nearest_weight(300, &ARABIC), Some(400));
        assert_eq!(nearest_weight(100, &ARABIC), Some(400));
        assert_eq!(nearest_weight(600, &[]), None);
    }
}

#[cfg(all(test, unix, not(target_os = "macos")))]
mod right_to_left_tests {
    use super::*;
    use gpui::{FontRun, LineLayout, PlatformTextSystem, px};

    const DECEMBER: &str = "\u{62f}\u{64a}\u{633}\u{645}\u{628}\u{631}";

    fn layout(text: &str) -> LineLayout {
        let system = gpui_wgpu::CosmicTextSystem::new_without_system_fonts("Inter");
        system
            .add_fonts(vec![Cow::Borrowed(FILES[0]), Cow::Borrowed(FILES[13])])
            .unwrap();
        let font_id = system.font_id(&gpui::font("Inter")).unwrap();
        let runs = [FontRun {
            len: text.len(),
            font_id,
        }];
        system.layout_line(text, px(14.), &runs)
    }

    fn indices(layout: &LineLayout) -> Vec<usize> {
        let mut all: Vec<usize> = layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.index))
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    #[test]
    fn a_number_that_starts_a_right_to_left_line_is_drawn() {
        for (text, number) in [
            (format!("17 {DECEMBER} 2026"), "17"),
            (format!("143 {DECEMBER}"), "143"),
        ] {
            let with = layout(&text);
            let without = layout(text.strip_prefix(number).unwrap());
            let shown = indices(&with);
            assert!(
                (0..number.len()).all(|index| shown.contains(&index)),
                "{text:?}: {shown:?}"
            );
            assert!(with.width > without.width + px(10.), "{text:?}");
            let right = with
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter())
                .filter(|glyph| glyph.index < number.len())
                .map(|glyph| glyph.position.x)
                .fold(px(0.), |a, b| if b > a { b } else { a });
            assert!(right < with.width && right > with.width / 2., "{text:?}");
        }
    }
}
