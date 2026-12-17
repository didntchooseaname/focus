use super::draw::{Item, Rgb};
use super::flow::{Row, column_widths};
use super::fonts::{Face, Fonts};
use super::page::paginate;
use super::text::{Align, Rich, Style, layout};

fn row(height: f32) -> Row {
    Row {
        height,
        ..Row::default()
    }
}

fn spacer(height: f32) -> Row {
    Row {
        height,
        spacer: true,
        ..Row::default()
    }
}

fn rich(text: &str) -> Rich {
    let style = Style::new(Face::TEXT, 11.0, 17.0, Rgb(0, 0, 0));
    let mut rich = Rich::new(style.clone());
    rich.push(text, &style);
    rich
}

#[test]
fn rows_flow_onto_a_new_page_and_space_at_the_top_of_a_page_is_dropped() {
    let rows = vec![row(50.0), spacer(30.0), row(50.0), spacer(30.0), row(50.0)];
    let placed = paginate(rows, 130.0);
    let tops: Vec<Vec<f32>> = placed
        .pages
        .iter()
        .map(|p| p.iter().map(|(y, _)| *y).collect())
        .collect();
    assert_eq!(tops, vec![vec![0.0, 80.0], vec![0.0]]);
}

#[test]
fn a_heading_glued_to_its_paragraph_moves_with_it() {
    let heading = Row {
        glue: true,
        outline: Some((2, "Part".into())),
        anchors: vec!["part".into()],
        ..row(20.0)
    };
    let rows = vec![row(80.0), heading, row(40.0)];
    let placed = paginate(rows, 120.0);
    assert_eq!(placed.pages.len(), 2);
    assert_eq!(placed.pages[0].len(), 1);
    assert_eq!(placed.anchors.get("part"), Some(&(1, 0.0)));
    assert_eq!(placed.outline, vec![(2, "Part".into(), 1, 0.0)]);
}

#[test]
fn a_table_header_is_repeated_at_the_top_of_each_page_it_spans() {
    let header = Row {
        table: Some((7, true)),
        ..row(20.0)
    };
    let body = |h| Row {
        table: Some((7, false)),
        ..row(h)
    };
    let rows = vec![header, body(40.0), body(40.0), body(40.0), body(40.0)];
    let placed = paginate(rows, 100.0);
    assert_eq!(placed.pages.len(), 2);
    for page in &placed.pages {
        assert_eq!(page[0].1.table, Some((7, true)), "page starts with header");
    }
    let heights: Vec<f32> = placed
        .pages
        .iter()
        .map(|p| p.iter().map(|(_, r)| r.height).sum())
        .collect();
    assert!(heights.iter().all(|h| *h <= 100.0), "{heights:?}");
}

#[test]
fn a_row_taller_than_a_page_still_gets_placed() {
    let placed = paginate(vec![row(10.0), row(500.0), row(10.0)], 100.0);
    let count: usize = placed.pages.iter().map(Vec::len).sum();
    assert_eq!(count, 3);
}

#[test]
fn columns_share_the_room_and_keep_their_minimum_when_they_can() {
    let widths = column_widths(&[20.0, 30.0], &[50.0, 300.0], 200.0);
    assert!(
        (widths.iter().sum::<f32>() - 200.0).abs() < 0.01,
        "{widths:?}"
    );
    assert!(widths[0] >= 20.0 && widths[1] >= 30.0, "{widths:?}");
    let narrow = column_widths(&[20.0, 30.0], &[50.0, 60.0], 400.0);
    assert!((narrow.iter().sum::<f32>() - 400.0).abs() < 0.01);
    let crowded = column_widths(&[200.0, 200.0, 10.0], &[200.0, 200.0, 10.0], 150.0);
    assert!(crowded.iter().sum::<f32>() <= 150.01, "{crowded:?}");
    assert!((crowded[2] - 10.0).abs() < 0.01, "{crowded:?}");
}

#[test]
fn lines_never_overflow_and_a_long_word_is_split() {
    let fonts = Fonts::new(&[]).unwrap();
    let text = "Words that wrap across several lines in a narrow box, then averyveryverylongwordthatcannotfitonasingleline at the end.";
    let lines = layout(&fonts, &rich(text), 120.0, Align::Start, false);
    assert!(lines.len() > 3, "{}", lines.len());
    for line in &lines {
        assert!(line.width <= 120.5, "{}", line.width);
    }
}

#[test]
fn arabic_lines_start_at_the_right_edge() {
    let fonts = Fonts::new(&[]).unwrap();
    let lines = layout(&fonts, &rich("مرحبا بالعالم"), 300.0, Align::Start, false);
    assert_eq!(lines.len(), 1);
    let left = lines[0]
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Glyphs(run) => Some(run.x),
            _ => None,
        })
        .fold(f32::MAX, f32::min);
    assert!(
        (left + lines[0].width - 300.0).abs() < 1.0,
        "{left} {}",
        lines[0].width
    );
    assert!(fonts.missing().is_empty(), "{:?}", fonts.missing());
}

#[test]
fn characters_without_a_bundled_glyph_are_noted_and_do_not_fail() {
    let fonts = Fonts::new(&[]).unwrap();
    let lines = layout(&fonts, &rich("Latin, é, 中文"), 300.0, Align::Start, false);
    assert_eq!(lines.len(), 1);
    let missing = fonts.missing();
    assert!(
        missing.contains(&'中') && missing.contains(&'文'),
        "{missing:?}"
    );
    assert!(!missing.contains(&'é'));
}
