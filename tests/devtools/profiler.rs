//! The render profiler's Ranked and Counts views keep a 20-column name
//! column, so a wide (Hangul) name leaves the next column where an ASCII one
//! does.

use revue::devtools::{DevToolsConfig, Profiler, ProfilerView, RenderEvent};
use revue::layout::Rect;
use revue::render::Buffer;
use std::time::Duration;

/// The area the views draw into, at an offset inside a 70x12 buffer.
const AREA: Rect = Rect {
    x: 5,
    y: 1,
    width: 60,
    height: 10,
};

/// Rows from `AREA.y + 2` on, ordered by both total time and count:
/// - 10 Hangul chars, exactly 20 columns, 3 renders;
/// - 11 Hangul chars, cut to 9 chars + "…" (19 columns), 2 renders;
/// - an ASCII name, 1 render.
const NAMES: [&str; 3] = ["렌더렌더렌더렌더렌더", "렌더렌더렌더렌더렌더렌", "abc"];

fn draw(view: ProfilerView) -> Buffer {
    let mut profiler = Profiler::new();
    for (i, name) in NAMES.iter().enumerate() {
        for _ in 0..(3 - i) {
            profiler.record_render(RenderEvent::new(*name, Duration::from_millis(1)));
        }
    }
    profiler.set_view(view);
    let mut buffer = Buffer::new(70, 12);
    profiler.render_content(&mut buffer, AREA, &DevToolsConfig::default());
    buffer
}

/// The symbols of `row` from `AREA.x + from` to `AREA.x + to` (exclusive).
fn symbols(buffer: &Buffer, row: u16, from: u16, to: u16) -> String {
    (from..to)
        .map(|x| buffer.get(AREA.x + x, AREA.y + 2 + row).unwrap().symbol)
        .collect()
}

/// The name cells: the Hangul rows fill their cells in pairs; the cut row
/// ends in "…", a padding space and the separator; the ASCII row is padded
/// with spaces.
fn assert_names(buffer: &Buffer) {
    for (row, chars) in [(0u16, 10u16), (1, 9)] {
        for i in 0..chars {
            let cell = buffer.get(AREA.x + i * 2, AREA.y + 2 + row).unwrap();
            assert_eq!(
                cell.symbol,
                if i % 2 == 0 { '렌' } else { '더' },
                "row {row}"
            );
        }
    }
    assert_eq!(symbols(buffer, 1, 18, 21), "…  ");
    assert_eq!(symbols(buffer, 2, 0, 21), format!("{:<21}", "abc"));
}

#[test]
fn counts_view_draws_the_count_at_the_same_column_for_wide_names() {
    let buffer = draw(ProfilerView::Counts);
    assert_names(&buffer);
    let accent = DevToolsConfig::default().accent_color;
    for (row, count) in [(0u16, '3'), (1, '2'), (2, '1')] {
        // " {:>6}" after the 20-column name: columns 20..=26, the count last
        assert_eq!(symbols(&buffer, row, 20, 26), "      ", "row {row}");
        assert_eq!(
            symbols(&buffer, row, 26, 27),
            count.to_string(),
            "row {row}"
        );
        // The bar starts at column 28, after one plain cell
        let gap = buffer.get(AREA.x + 27, AREA.y + 2 + row).unwrap();
        assert_eq!((gap.symbol, gap.bg), (' ', None), "row {row}");
        let bar = buffer.get(AREA.x + 28, AREA.y + 2 + row).unwrap();
        assert_eq!((bar.symbol, bar.bg), (' ', Some(accent)), "row {row}");
    }
}

#[test]
fn ranked_view_starts_the_stats_at_the_same_column_for_wide_names() {
    let buffer = draw(ProfilerView::Ranked);
    assert_names(&buffer);
    for (row, total) in [(0u16, "3.00"), (1, "2.00"), (2, "1.00")] {
        // " {:>6.2}ms total" after the 20-column name
        let expected = format!("   {total}ms total");
        assert_eq!(symbols(&buffer, row, 20, 35), expected, "row {row}");
    }
}

/// The counts column is as wide as the largest count, at least 6, and the
/// bar starts one plain column after it, so a 7-digit count keeps its last
/// digit and its gap (#1668)
#[test]
fn counts_view_widens_the_count_column_for_the_largest_count() {
    let mut profiler = Profiler::new();
    for _ in 0..1_234_567 {
        profiler.record_render(RenderEvent::new("big", Duration::ZERO));
    }
    profiler.record_render(RenderEvent::new("small", Duration::ZERO));
    profiler.set_view(ProfilerView::Counts);
    let accent = DevToolsConfig::default().accent_color;
    let mut buffer = Buffer::new(70, 12);
    profiler.render_content(&mut buffer, AREA, &DevToolsConfig::default());
    // " {:>7}" after the 20-column name: columns 20..=27
    assert_eq!(symbols(&buffer, 0, 20, 28), " 1234567");
    assert_eq!(symbols(&buffer, 1, 20, 28), "       1");
    for row in 0..2 {
        let gap = buffer.get(AREA.x + 28, AREA.y + 2 + row).unwrap();
        assert_eq!((gap.symbol, gap.bg), (' ', None), "row {row}");
        let bar = buffer.get(AREA.x + 29, AREA.y + 2 + row).unwrap();
        assert_eq!((bar.symbol, bar.bg), (' ', Some(accent)), "row {row}");
    }

    // An area too narrow for the column: the count is a lone `…`, never
    // its leading digits
    let narrow = Rect { width: 25, ..AREA };
    let mut buffer = Buffer::new(70, 12);
    profiler.render_content(&mut buffer, narrow, &DevToolsConfig::default());
    assert_eq!(symbols(&buffer, 0, 20, 26), "    … ");
    assert_eq!(symbols(&buffer, 1, 20, 26), "    1 ");
}

/// The Ranked view of `profiler` in an area `width` wide at `AREA`'s offset,
/// and the symbols of each row from the area's left edge to its right edge
fn ranked_rows(profiler: &mut Profiler, width: u16, rows: u16) -> (Buffer, Vec<String>) {
    profiler.set_view(ProfilerView::Ranked);
    let area = Rect { width, ..AREA };
    let mut buffer = Buffer::new(AREA.x + width + 5, 12);
    profiler.render_content(&mut buffer, area, &DevToolsConfig::default());
    let rows = (0..rows)
        .map(|row| {
            (0..width)
                .map(|x| buffer.get(AREA.x + x, AREA.y + 2 + row).unwrap().symbol)
                .collect()
        })
        .collect();
    (buffer, rows)
}

/// In an area too narrow for every field the Ranked view drops whole fields,
/// renders first, then avg, then total, before the 2 indicator columns;
/// no number loses a digit (#1713)
#[test]
fn ranked_view_drops_whole_fields_in_a_narrow_area() {
    let mut profiler = Profiler::new();
    for _ in 0..3 {
        profiler.record_render(RenderEvent::new("a", Duration::from_millis(1)));
    }
    let name = format!("{:<20}", "a");
    let total = "   3.00ms total";
    let avg = "    1.00ms avg";
    let renders = "     3 renders";
    // (area width, the fields shown): the line is 63 columns with every
    // field, then 49, 35 and 20; the last 2 columns are the indicator's
    for (width, fields) in [
        (65, [total, avg, renders].concat()),
        (64, [total, avg].concat()),
        (51, [total, avg].concat()),
        (50, total.to_string()),
        (37, total.to_string()),
        (36, String::new()),
        (22, String::new()),
    ] {
        let (buffer, rows) = ranked_rows(&mut profiler, width, 1);
        let line = format!("{name}{fields}");
        let expected = format!("{line:<w$}", w = usize::from(width));
        assert_eq!(rows[0], expected, "width {width}");
        // The indicator: a colored plain cell, 2 columns from the edge
        let indicator = buffer.get(AREA.x + width - 2, AREA.y + 2).unwrap();
        assert_eq!(indicator.symbol, ' ', "width {width}");
        assert!(indicator.bg.is_some(), "width {width}");
        // Nothing past the area
        let past = buffer.get(AREA.x + width, AREA.y + 2).unwrap();
        assert_eq!(past.symbol, ' ', "width {width}");
    }
}

/// Each number column is as wide as its widest value, so a 5-digit count
/// or a 7-character time keeps every row's columns in place (#1713)
#[test]
fn ranked_view_sizes_the_columns_from_the_widest_values() {
    let mut profiler = Profiler::new();
    for _ in 0..12_345 {
        profiler.record_render(RenderEvent::new("many", Duration::from_micros(100)));
    }
    profiler.record_render(RenderEvent::new("slow", Duration::from_millis(2_000)));
    let (_, rows) = ranked_rows(&mut profiler, 72, 2);
    let name = |n: &str| format!("{n:<20}");
    assert_eq!(
        rows[0],
        format!(
            "{}{:<52}",
            name("slow"),
            " 2000.00ms total  2000.00ms avg      1 renders"
        )
    );
    assert_eq!(
        rows[1],
        format!(
            "{}{:<52}",
            name("many"),
            " 1234.50ms total     0.10ms avg  12345 renders"
        )
    );
}
