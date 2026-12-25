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

/// The `view` of `profiler` in an area `width` wide and 10 high at
/// `AREA`'s offset, in a buffer 5 columns wider; the symbols of each buffer
/// row from the area's left edge to the buffer's right edge (`_` for the
/// second cell of a wide glyph)
fn view_rows(profiler: &mut Profiler, view: ProfilerView, width: u16) -> Vec<String> {
    profiler.set_view(view);
    let area = Rect { width, ..AREA };
    let mut buffer = Buffer::new(AREA.x + width + 5, 12);
    profiler.render_content(&mut buffer, area, &DevToolsConfig::default());
    (AREA.y..AREA.y + AREA.height)
        .map(|y| {
            (AREA.x..AREA.x + width + 5)
                .map(|x| match buffer.get(x, y).unwrap().symbol {
                    '\0' => '_',
                    ch => ch,
                })
                .collect()
        })
        .collect()
}

/// `text` padded to the area's width and the 5 columns past it
fn padded(text: &str, width: u16) -> String {
    let len = text.chars().count();
    format!("{text}{}", " ".repeat(usize::from(width) + 5 - len))
}

/// One recorded frame with one event of 1ms per name
fn recorded(names: &[&str]) -> Profiler {
    let mut profiler = Profiler::new();
    profiler.start_recording();
    for name in names {
        profiler.record_render(RenderEvent::new(*name, Duration::from_millis(1)));
    }
    profiler.stop_recording();
    profiler
}

/// A flamegraph label cuts the name with `…` before its time; when no
/// character of the name fits before the time the time is dropped whole
/// and the name is cut alone. The header drops the average, then the frame
/// count. No number loses a digit (#1722)
#[test]
fn flamegraph_drops_the_time_before_cutting_it_in_a_narrow_area() {
    for (name, width, label) in [
        ("render", 16, "render (1.00ms)"),
        ("render", 15, "render (1.00ms)"),
        ("render", 14, "rend… (1.00ms)"),
        ("render", 11, "r… (1.00ms)"),
        ("render", 10, "render"),
        ("render", 5, "rend…"),
        ("render", 1, "…"),
        ("렌더링", 15, "렌_더_링_ (1.00ms)"),
        ("렌더링", 14, "렌_더_… (1.00ms)"),
        ("렌더링", 12, "렌_… (1.00ms)"),
        ("렌더링", 11, "렌_더_링_"),
        ("렌더링", 5, "렌_더_…"),
    ] {
        let mut profiler = recorded(&[name]);
        let rows = view_rows(&mut profiler, ProfilerView::Flamegraph, width);
        assert_eq!(rows[2], padded(label, width), "{name} width {width}");
    }
    // The header; the average is a wall-clock time, at least 39 columns
    // with it
    let mut profiler = recorded(&["a"]);
    for (width, header) in [
        (38, "Flamegraph - 1 frames"),
        (21, "Flamegraph - 1 frames"),
        (20, "Flamegraph"),
        (10, "Flamegraph"),
        (9, "Flamegra…"),
        (1, "…"),
    ] {
        let rows = view_rows(&mut profiler, ProfilerView::Flamegraph, width);
        assert_eq!(rows[0], padded(header, width), "width {width}");
    }
}

/// The selected frame's line drops the render count, then the time, then
/// is a lone `…`; the header drops the frame count. No number loses a
/// digit (#1722)
#[test]
fn timeline_drops_whole_fields_in_a_narrow_area() {
    let mut profiler = recorded(&["a"]);
    profiler.select_frame(Some(0));
    // The full line, with its wall-clock time
    let rows = view_rows(&mut profiler, ProfilerView::Timeline, 60);
    let full = rows[9].trim_end().to_string();
    assert!(full.starts_with("Frame 1: "), "{full}");
    assert!(full.ends_with("ms, 1 renders"), "{full}");
    let time = &full[..full.len() - ", 1 renders".len()];
    let (full_len, time_len) = (full.len() as u16, time.len() as u16);
    for (width, line) in [
        (full_len, full.as_str()),
        (full_len - 1, time),
        (time_len, time),
        (time_len - 1, "Frame 1"),
        (7, "Frame 1"),
        (6, "…"),
        (1, "…"),
    ] {
        let rows = view_rows(&mut profiler, ProfilerView::Timeline, width);
        assert_eq!(rows[9], padded(line, width), "width {width}");
    }
    for (width, header) in [
        (19, "Timeline - 1 frames"),
        (18, "Timeline"),
        (8, "Timeline"),
        (7, "Timeli…"),
    ] {
        let rows = view_rows(&mut profiler, ProfilerView::Timeline, width);
        assert_eq!(rows[0], padded(header, width), "width {width}");
    }
}

/// In an area narrower than the 20-column name, the Ranked name takes the
/// room before the 2 indicator columns and the Counts name the area's
/// width, cut with `…` (#1722)
#[test]
fn ranked_and_counts_names_take_the_room_left_in_a_narrow_area() {
    let mut profiler = Profiler::new();
    // The ASCII name first by both total time and count
    for name in [
        "abcdefghijklmnopqrstuvwxyz",
        "abcdefghijklmnopqrstuvwxyz",
        "가나다라마바사아자차카",
    ] {
        profiler.record_render(RenderEvent::new(name, Duration::from_millis(1)));
    }
    // Ranked: (area width, the name rows)
    for (width, names) in [
        (
            22,
            ["abcdefghijklmnopqrs…", "가_나_다_라_마_바_사_아_자_… "],
        ),
        (21, ["abcdefghijklmnopqr…", "가_나_다_라_마_바_사_아_자_…"]),
        (12, ["abcdefghi…", "가_나_다_라_… "]),
        (3, ["…", "…"]),
        (2, ["", ""]),
    ] {
        let rows = view_rows(&mut profiler, ProfilerView::Ranked, width);
        for (row, name) in names.iter().enumerate() {
            // The name, then the indicator's plain cell 2 columns from the
            // edge, then blank cells
            let line = &rows[2 + row];
            assert_eq!(line, &padded(name, width), "row {row} width {width}");
        }
    }
    // Counts: the name, the separator, then the count where it fits
    for (width, names) in [
        (
            22,
            ["abcdefghijklmnopqrs… 2", "가_나_다_라_마_바_사_아_자_…  1"],
        ),
        (
            21,
            ["abcdefghijklmnopqrs…", "가_나_다_라_마_바_사_아_자_… "],
        ),
        (
            20,
            ["abcdefghijklmnopqrs…", "가_나_다_라_마_바_사_아_자_… "],
        ),
        (10, ["abcdefghi…", "가_나_다_라_… "]),
        (1, ["…", "…"]),
    ] {
        let rows = view_rows(&mut profiler, ProfilerView::Counts, width);
        for (row, name) in names.iter().enumerate() {
            let line = &rows[2 + row];
            assert_eq!(line, &padded(name, width), "row {row} width {width}");
        }
    }
}

/// In an area too narrow for the 6-column count, the count's padding gives
/// way first and the bar starts right after the name and count columns, so
/// a bar cell is drawn while the digits fit; the gap before the bar stays
/// plain and nothing is drawn past the area (#1731)
#[test]
fn counts_view_starts_the_bar_after_the_actual_columns_in_a_narrow_area() {
    let mut profiler = Profiler::new();
    for _ in 0..3 {
        profiler.record_render(RenderEvent::new("abc", Duration::ZERO));
    }
    profiler.set_view(ProfilerView::Counts);
    let accent = DevToolsConfig::default().accent_color;
    // (area width, the count column's cells after the name and its space,
    // the first bar column; None when no bar cell fits)
    for (width, count, bar) in [
        (29, "     3", Some(28u16)),
        (28, "    3", Some(27)),
        (24, "3", Some(23)),
        (23, "3", None),
        (22, "3", None),
        (21, "", None),
    ] {
        let area = Rect { width, ..AREA };
        let mut buffer = Buffer::new(AREA.x + width + 5, 12);
        profiler.render_content(&mut buffer, area, &DevToolsConfig::default());
        let y = AREA.y + 2;
        let cells: Vec<_> = (AREA.x..AREA.x + width + 5)
            .map(|x| buffer.get(x, y).unwrap())
            .collect();
        let case = format!("width {width}");
        let text: String = cells.iter().map(|cell| cell.symbol).collect();
        let line = format!("{:<20} {count}", "abc");
        assert_eq!(&text[..line.len()], line, "{case}");
        for (x, cell) in (0u16..).zip(&cells) {
            let in_bar = bar.is_some_and(|start| x >= start && x < width);
            let bg = in_bar.then_some(accent);
            assert_eq!(cell.bg, bg, "{case} x {x}");
            if x as usize >= line.len() {
                assert_eq!(cell.symbol, ' ', "{case} x {x}");
            }
        }
    }
}

/// The name in the flamegraph's first row for frame `index`
fn flamegraph_name(profiler: &mut Profiler, index: usize) -> String {
    profiler.select_frame(Some(index));
    let rows = view_rows(profiler, ProfilerView::Flamegraph, 30);
    rows[2].split(" (").next().unwrap().to_string()
}

/// `start_frame` ends the frame still open, so the events recorded before it
/// stay in a frame of their own (#1750)
#[test]
fn start_frame_ends_the_open_frame_with_its_events() {
    // Events straight after start_recording go to the frame it opened
    let mut profiler = Profiler::new();
    profiler.start_recording();
    profiler.record_render(RenderEvent::new("a", Duration::from_millis(1)));
    profiler.start_frame();
    profiler.record_render(RenderEvent::new("b", Duration::from_millis(1)));
    profiler.end_frame();
    profiler.stop_recording();
    assert_eq!(profiler.frame_count(), 2);
    assert_eq!(flamegraph_name(&mut profiler, 0), "a");
    assert_eq!(flamegraph_name(&mut profiler, 1), "b");

    // Two start_frame calls without end_frame in between
    let mut profiler = Profiler::new();
    profiler.start_recording();
    for name in ["a", "b", "c"] {
        profiler.start_frame();
        profiler.record_render(RenderEvent::new(name, Duration::from_millis(1)));
    }
    profiler.stop_recording();
    assert_eq!(profiler.frame_count(), 3);
    for (i, name) in ["a", "b", "c"].into_iter().enumerate() {
        assert_eq!(flamegraph_name(&mut profiler, i), name);
    }
}

/// The empty frame `start_recording` opens starts over at the first
/// `start_frame`: a start/end loop records one frame per pass, none empty
#[test]
fn start_frame_after_start_recording_adds_no_empty_frame() {
    for passes in [0, 1, 3] {
        let mut profiler = Profiler::new();
        profiler.start_recording();
        for i in 0..passes {
            profiler.start_frame();
            profiler.record_render(RenderEvent::new(format!("n{i}"), Duration::from_millis(1)));
            profiler.end_frame();
        }
        profiler.stop_recording();
        // No pass: the frame start_recording opened, ended by stop_recording
        assert_eq!(profiler.frame_count(), passes.max(1), "{passes} passes");
        for i in 0..passes {
            assert_eq!(flamegraph_name(&mut profiler, i), format!("n{i}"));
        }
    }

    // A frame with no events is kept when it is ended
    let mut profiler = Profiler::new();
    profiler.start_recording();
    profiler.end_frame();
    profiler.start_frame();
    profiler.end_frame();
    profiler.stop_recording();
    assert_eq!(profiler.frame_count(), 2);

    // Not recording: start_frame opens nothing
    let mut profiler = Profiler::new();
    profiler.start_frame();
    profiler.record_render(RenderEvent::new("a", Duration::from_millis(1)));
    profiler.end_frame();
    assert_eq!(profiler.frame_count(), 0);
}

/// The empty-state hint in every view names the call that starts recording;
/// no key starts it, so the hint must not tell the user to press R
#[test]
fn empty_profiler_hint_names_start_recording() {
    for view in [
        ProfilerView::Flamegraph,
        ProfilerView::Timeline,
        ProfilerView::Ranked,
        ProfilerView::Counts,
    ] {
        let mut profiler = Profiler::new();
        profiler.set_view(view);
        let mut buffer = Buffer::new(70, 12);
        profiler.render_content(&mut buffer, AREA, &DevToolsConfig::default());
        let text: String = (AREA.y..AREA.y + AREA.height)
            .flat_map(|y| (AREA.x..AREA.x + AREA.width).map(move |x| (x, y)))
            .map(|(x, y)| buffer.get(x, y).unwrap().symbol)
            .collect();
        assert!(text.contains("start_recording()"), "{view:?}: {text}");
        assert!(!text.contains("Press R"), "{view:?}: {text}");
    }
}
