//! Metamorphic relations over the whole catalog, through the real pipeline
//! (`App::draw` with the stylesheet, the diff and the terminal), #1163.
//!
//! Each relation compares two ways of reaching the same screen, so it needs
//! no expected screen:
//!
//! - resizing to W×H and drawing draws what a fresh app at W×H draws, and the
//!   terminal shows it;
//! - a stylesheet rule that matches nothing changes nothing;
//! - a builder color and the same color as an inline style draw the same
//!   (#1139), for the widgets with a `.fg()` / `.bg()` builder;
//! - the order of two rules of different specificity does not matter;
//! - drawing again without a change draws the same and writes no bytes.
//!
//! The direct path (`View::render` on a bare buffer) has its own "drawing
//! again draws the same" in `text_rules.rs`; the last relation adds the app
//! path and the bytes the terminal diff writes.
//!
//! Each relation lists its known failures, keyed `"<widget> <case>"`. A new
//! failure fails the test, and so does a listed one that no longer fails, so
//! the lists only shrink.

use std::collections::BTreeMap;

use revue::render::{Buffer, Cell};
use revue::style::{Color, Style};
use revue::testing::PipelineHarness;
use revue::widget::traits::{Fill, RenderContext, View};
use revue::widget::*;

use super::catalog::Entry;
use super::sentinel::catch;
use super::text_rules::entries;
use super::Content;
use crate::emulator::{difference, emulate, nz};

const AREA: (u16, u16) = (40, 12);

fn build(entry: &Entry) -> Option<Box<dyn View>> {
    catch(|| (entry.build)(&Content::ordinary(), false)).ok()
}

fn harness(css: &str, (w, h): (u16, u16)) -> PipelineHarness {
    if css.is_empty() {
        PipelineHarness::new(w, h)
    } else {
        PipelineHarness::with_css(css, w, h)
    }
}

fn cells(b: &Buffer) -> Vec<Cell> {
    (0..b.height())
        .flat_map(|y| (0..b.width()).map(move |x| (x, y)))
        .map(|(x, y)| *b.get(x, y).unwrap())
        .collect()
}

/// The first cell where two buffers differ
fn first_difference(a: &Buffer, b: &Buffer) -> Option<String> {
    if (a.width(), a.height()) != (b.width(), b.height()) {
        return Some(format!(
            "size {}x{} vs {}x{}",
            a.width(),
            a.height(),
            b.width(),
            b.height()
        ));
    }
    (0..a.height())
        .flat_map(|y| (0..a.width()).map(move |x| (x, y)))
        .find(|&(x, y)| a.get(x, y) != b.get(x, y))
        .map(|(x, y)| {
            format!(
                "({x}, {y}): {:?} vs {:?}",
                a.get(x, y).unwrap(),
                b.get(x, y).unwrap()
            )
        })
}

/// The type a CSS type selector matches: the DOM node's, from `meta()`,
/// which `widget_type()` agrees with (see below).
fn css_type(view: &dyn View) -> String {
    view.meta().widget_type
}

#[test]
fn widget_type_is_the_type_css_matches() {
    // It used to keep the generics (`Dock<'_>`, `String>` for
    // `List<String>`) or the Rust name (`FormFieldWidget`) (#1638)
    let mut names = BTreeMap::new();
    for e in super::catalog::catalog() {
        let Some(view) = build(&e) else {
            continue;
        };
        let (rust, css) = (view.widget_type(), css_type(&*view));
        assert_eq!(rust, css, "{}", e.name);
        names.insert(e.name, css);
    }
    for (entry, css) in [
        ("Dock", "Dock"),
        ("SplitView", "SplitView"),
        ("TabView", "TabView"),
        ("List", "List"),
        ("VirtualList", "VirtualList"),
        ("FormFieldWidget", "FormField"),
    ] {
        assert_eq!(names.get(entry).map(String::as_str), Some(css), "{entry}");
    }
}

/// One frame of `view` through the app with `css`, `None` if it panics
fn app_drawn(view: &dyn View, css: &str, size: (u16, u16)) -> Option<Buffer> {
    catch(|| {
        let mut h = harness(css, size);
        h.draw(&view);
        h.buffer().clone()
    })
    .ok()
}

/// Compare what fails with the known list; `failing` maps a key to a detail
fn ratchet(
    relation: &str,
    cases: usize,
    failing: BTreeMap<String, String>,
    known: &[(&str, &str)],
) {
    let new: Vec<String> = failing
        .iter()
        .filter(|(key, _)| !known.iter().any(|(k, _)| k == key))
        .map(|(key, detail)| format!("  {key}: {detail}"))
        .collect();
    let fixed: Vec<&str> = known
        .iter()
        .filter(|(k, _)| !failing.contains_key(*k))
        .map(|(k, _)| *k)
        .collect();
    eprintln!(
        "metamorphic [{relation}]: {cases} cases, {} failing ({} known)",
        failing.len(),
        failing.len() - new.len()
    );
    assert!(
        new.is_empty() && fixed.is_empty(),
        "{relation}:\nnew failures (fix the widget, or list them):\n{}\nfixed, remove from the known list: {fixed:?}",
        new.join("\n")
    );
}

// ─── Resizing draws what a fresh app draws ──────────────────────────────────

/// Known failures of the resize relation
const RESIZE_BUGS: &[(&str, &str)] = &[];

#[test]
fn resizing_draws_what_a_fresh_app_draws() {
    let steps = [
        ("shrink", AREA, (20, 6)),
        ("grow", (20, 6), AREA),
        ("narrow", AREA, (7, 12)),
        ("short", AREA, (40, 2)),
    ];
    let mut failing = BTreeMap::new();
    let mut cases = 0;
    for e in entries() {
        for (label, from, to) in steps {
            let (Some(mut view), Some(again)) = (build(&e), build(&e)) else {
                continue;
            };
            cases += 1;
            let key = format!("{} {label}", e.name);
            let Some(fresh) = app_drawn(&*again, "", to) else {
                continue;
            };
            let resized = catch(move || {
                let mut h = harness("", from);
                h.draw(&view);
                let before = h.terminal_output().len();
                h.resize(to.0, to.1, &mut view);
                h.draw(&view);
                // The terminal keeps what it showed and cuts or pads it to
                // the new size; the bytes after the resize must make it the
                // new frame.
                let mut parser = emulate(&h.terminal_output()[..before], from.0, from.1);
                parser.set_size(nz(to.1), nz(to.0));
                parser.process(&h.terminal_output()[before..]);
                (
                    h.buffer().clone(),
                    difference(&h.screen_buffer(), parser.screen()),
                )
            });
            let Ok((buffer, shown)) = resized else {
                continue;
            };
            if let Some(d) = first_difference(&buffer, &fresh) {
                failing.insert(key, format!("buffer {d}"));
            } else if let Some(d) = shown {
                failing.insert(key, format!("terminal {d}"));
            }
        }
    }
    ratchet("resize", cases, failing, RESIZE_BUGS);
}

// ─── A rule that matches nothing changes nothing ────────────────────────────

/// Rules for no widget. The selector index only checks the rules filed
/// under the node's type, classes, id, or `*`; the ones for the widget's type
/// (`t`) are checked and must be turned down by the rest of the selector: a
/// class, an ancestor, a parent, a position. The others are not even checked.
fn no_match(t: &str) -> String {
    format!(
        "\
#no-such-widget {{ color: #0000ff; background: #00ff00; display: none; padding: 3; }}
.no-such-class {{ color: #ff00ff; border: solid #ff0000; width: 3; }}
{t}.no-such-class {{ color: #0000ff; background: #00ff00; display: none; padding: 3; }}
NoSuchWidget {t} {{ color: #00ffff; margin: 2; }}
NoSuchWidget > {t} {{ background: #123456; width: 3; }}
{t}:nth-child(7) {{ color: #ff00ff; padding: 2; }}
"
    )
}

/// A stylesheet that does match, so the relation also holds next to rules
/// that apply
const SOME_MATCH: &str = "* { color: #fe0102; }";

/// Known failures of the no-match relation
const NO_MATCH_BUGS: &[(&str, &str)] = &[];

#[test]
fn a_rule_that_matches_nothing_changes_nothing() {
    let mut failing = BTreeMap::new();
    let mut cases = 0;
    for e in entries() {
        let Some(view) = build(&e) else {
            continue;
        };
        let none = no_match(&css_type(&*view));
        let sheets = [
            ("empty", String::new(), none.clone()),
            (
                "after",
                SOME_MATCH.to_string(),
                format!("{SOME_MATCH}\n{none}"),
            ),
            (
                "before",
                SOME_MATCH.to_string(),
                format!("{none}\n{SOME_MATCH}"),
            ),
        ];
        for (label, base, with) in &sheets {
            cases += 1;
            let (Some(a), Some(b)) = (app_drawn(&*view, base, AREA), app_drawn(&*view, with, AREA))
            else {
                continue;
            };
            if let Some(d) = first_difference(&a, &b) {
                failing.insert(format!("{} {label}", e.name), d);
            }
        }
    }
    ratchet("no match", cases, failing, NO_MATCH_BUGS);
}

// ─── Rule order does not beat specificity ───────────────────────────────────

/// Known failures of the specificity relation
const ORDER_BUGS: &[(&str, &str)] = &[];

/// The color of the most specific rule
const WINNER: Color = Color::rgb(10, 11, 12);

#[test]
fn reordering_rules_of_different_specificity_changes_nothing() {
    let mut failing = BTreeMap::new();
    let mut cases = 0;
    let mut applied = 0;
    for e in entries() {
        let Some(view) = build(&e) else {
            continue;
        };
        // 0-0-0, 0-0-1 and 0-1-1: the last one's values win for the widget
        // in any order, and its children only match `*`. The selector index
        // files the last two under the type, in rule order, so only the sort
        // by specificity puts them right.
        let t = css_type(&*view);
        let rules = [
            "* { color: #fe0102; background: #03fd04; padding: 1; }".to_string(),
            format!("{t} {{ color: #a1a2a3; background: #b1b2b3; padding: 2; }}"),
            format!("{t}:enabled {{ color: #0a0b0c; background: #0d0e0f; padding: 0; }}"),
        ];
        cases += 1;
        let forward = app_drawn(&*view, &rules.join("\n"), AREA);
        let reversed: Vec<&str> = rules.iter().rev().map(String::as_str).collect();
        let backward = app_drawn(&*view, &reversed.join("\n"), AREA);
        let (Some(a), Some(b)) = (forward, backward) else {
            continue;
        };
        if cells(&a).iter().any(|c| c.fg == Some(WINNER)) {
            applied += 1;
        }
        if let Some(d) = first_difference(&a, &b) {
            failing.insert(e.name.to_string(), d);
        }
    }
    eprintln!("metamorphic [specificity]: the winning color shows in {applied} widgets");
    ratchet("specificity", cases, failing, ORDER_BUGS);
}

// ─── Drawing again draws the same and writes nothing ────────────────────────

/// Known failures of the redraw relation
const REDRAW_BUGS: &[(&str, &str)] = &[];

#[test]
fn drawing_again_draws_the_same_and_writes_nothing() {
    let mut failing = BTreeMap::new();
    let mut cases = 0;
    for e in entries() {
        let Some(view) = build(&e) else {
            continue;
        };
        cases += 1;
        let Ok((first, second, written)) = catch(|| {
            let mut h = harness("", AREA);
            h.draw(&view);
            let first = h.buffer().clone();
            h.clear_terminal_output();
            h.draw(&view);
            (first, h.buffer().clone(), h.terminal_output().len())
        }) else {
            continue;
        };
        if let Some(d) = first_difference(&first, &second) {
            failing.insert(e.name.to_string(), format!("buffer {d}"));
        } else if written > 0 {
            failing.insert(e.name.to_string(), format!("{written} bytes written"));
        }
    }
    ratchet("redraw", cases, failing, REDRAW_BUGS);
}

// ─── A builder color draws like the same inline style ───────────────────────

/// A widget with an inline style: everything else is the widget's. The
/// crate-internal `measure_styled` is left out; the widget is the root and
/// fills the screen, so nothing measures it.
struct Inline {
    inner: Box<dyn View>,
    style: Style,
}

impl View for Inline {
    fn render(&self, ctx: &mut RenderContext) {
        self.inner.render(ctx);
    }
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        self.inner.measure(max_width, max_height)
    }
    fn fills(&self) -> Fill {
        self.inner.fills()
    }
    fn min_size(&self) -> (u16, u16) {
        self.inner.min_size()
    }
    fn held_size(&self) -> (u16, u16) {
        self.inner.held_size()
    }
    fn widget_type(&self) -> &'static str {
        self.inner.widget_type()
    }
    fn id(&self) -> Option<&str> {
        self.inner.id()
    }
    fn classes(&self) -> &[String] {
        self.inner.classes()
    }
    fn children(&self) -> &[Box<dyn View>] {
        self.inner.children()
    }
    fn needs_render(&self) -> bool {
        self.inner.needs_render()
    }
    fn key(&self) -> Option<revue::dom::WidgetKey> {
        self.inner.key()
    }
    fn inline_style(&self) -> Option<Style> {
        Some(self.style.clone())
    }
    fn meta(&self) -> revue::dom::WidgetMeta {
        self.inner.meta()
    }
}

const FG: Color = Color::rgb(1, 2, 3);
const BG: Color = Color::rgb(4, 5, 6);

/// `(name, widget with the builder color, widget with the inline style)`
type Pair = (&'static str, Box<dyn View>, Box<dyn View>);

macro_rules! pairs {
    ($set:ident = $value:expr, $style:expr; $($name:literal => $view:expr),* $(,)?) => {
        vec![$((
            $name,
            Box::new($view.$set($value)) as Box<dyn View>,
            Box::new(Inline { inner: Box::new($view), style: $style }) as Box<dyn View>,
        )),*]
    };
}

fn color_style(fg: bool) -> Style {
    let mut s = Style::default();
    if fg {
        s.visual.color = FG;
    } else {
        s.visual.background = BG;
    }
    s
}

/// The widgets of `builder_wins.rs`: each has a `.fg()` and a `.bg()`, or one
/// of them, and draws in the color it is given.
fn color_pairs() -> Vec<(&'static str, Pair)> {
    let items = || vec!["one".to_string(), "two".to_string()];
    let fg = pairs![fg = FG, color_style(true);
        "Text" => Text::new("text"),
        "Input" => Input::new().value("text"),
        "Select" => Select::new().options(items()),
        "Combobox" => Combobox::new().options(items()).value("one"),
        "TextArea" => TextArea::new().content("text"),
        "RadioGroup" => RadioGroup::new(items()),
        "SelectionList" => SelectionList::new(items()),
        "MaskedInput" => MaskedInput::password().show_strength(false).value("text"),
        "Badge" => Badge::new("text"),
        "Spinner" => Spinner::new(),
        "BigText" => BigText::new("A", 3),
        "Digits" => Digits::new(12),
        "Avatar" => avatar("John Doe"),
        "Link" => Link::new("u").text("text"),
        "Tree" => Tree::new().node(TreeNode::new("one")).node(TreeNode::new("two")).selected(1),
        "Tabs" => Tabs::new().tab("one").tab("two"),
        "Border" => Border::single(),
        "Sidebar" => Sidebar::new().items(vec![SidebarItem::new("a", "one"), SidebarItem::new("b", "two")]),
        "BarChart" => BarChart::new().bar("a", 1.0),
        "Sparkline" => Sparkline::new(vec![1.0, 2.0]),
        "Tooltip" => Tooltip::new("text").visible(true),
        "StatusBar" => StatusBar::new().left(StatusSection::new("a")),
        "MenuBar" => MenuBar::new().menu(Menu::new("one")).menu(Menu::new("two")),
        "CodeEditor" => CodeEditor::new().content("text"),
    ];
    let bg = pairs![bg = BG, color_style(false);
        "Text" => Text::new("text"),
        "Input" => Input::new().value("text"),
        "Select" => Select::new().options(items()),
        "Combobox" => Combobox::new().options(items()).value("one"),
        "TextArea" => TextArea::new().content("text"),
        "SelectionList" => SelectionList::new(items()),
        "Badge" => Badge::new("text"),
        "BigText" => BigText::new("A", 3),
        "Digits" => Digits::new(12),
        "Avatar" => avatar("John Doe"),
        "Link" => Link::new("u").text("text"),
        "Tree" => Tree::new().node(TreeNode::new("one")).node(TreeNode::new("two")).selected(1),
        "Tabs" => Tabs::new().tab("one").tab("two"),
        "Border" => Border::single(),
        "Sidebar" => Sidebar::new().items(vec![SidebarItem::new("a", "one"), SidebarItem::new("b", "two")]),
        "DropZone" => DropZone::new("text"),
        "Sparkline" => Sparkline::new(vec![1.0, 2.0]),
        "Tooltip" => Tooltip::new("text").visible(true),
        "StatusBar" => StatusBar::new().left(StatusSection::new("a")),
        "MenuBar" => MenuBar::new().menu(Menu::new("one")).menu(Menu::new("two")),
        "CodeEditor" => CodeEditor::new().content("text"),
    ];
    fg.into_iter()
        .map(|p| ("fg", p))
        .chain(bg.into_iter().map(|p| ("bg", p)))
        .collect()
}

const CSS_BG: Color = Color::rgb(3, 253, 4);

/// `inline` with the blank cells the box fill painted in [`BG`] put back as
/// the builder's widget left them (bare, or the stylesheet's background).
///
/// An inline `background` is the node's, and the pipeline fills the node's
/// box with it; a builder `.bg()` colors what the widget draws. A blank cell
/// the widget leaves bare differs by design (see `builder_wins.rs`); a cell
/// the widget draws must not.
fn box_filled(built: &Buffer, inline: &Buffer) -> Buffer {
    let mut out = inline.clone();
    for y in 0..inline.height() {
        for x in 0..inline.width() {
            let (Some(a), Some(b)) = (built.get(x, y), inline.get(x, y)) else {
                continue;
            };
            let bare = a.symbol == ' ' && matches!(a.bg, None | Some(CSS_BG));
            if bare && b.bg == Some(BG) && (Cell { bg: a.bg, ..*b }) == *a {
                out.set(x, y, *a);
            }
        }
    }
    out
}

/// Known failures of the builder/inline relation
const INLINE_BUGS: &[(&str, &str)] = &[];

#[test]
fn a_builder_color_draws_like_the_same_inline_style() {
    // Alone, and over a stylesheet rule for the widget's type that both must
    // beat. A `*` rule would also reach the nodes a widget draws inside
    // itself, which a builder color covers and an inline style, set on the
    // widget's node only, does not.
    let mut failing = BTreeMap::new();
    let mut cases = 0;
    for (which, (name, built, inline)) in color_pairs() {
        let typed = format!(
            "{} {{ color: #fe0102; background: #03fd04; }}",
            css_type(&*built)
        );
        for (label, css) in [("plain", ""), ("css", typed.as_str())] {
            cases += 1;
            let (Some(a), Some(b)) = (
                app_drawn(&*built, css, AREA),
                app_drawn(&*inline, css, AREA),
            ) else {
                continue;
            };
            if let Some(d) = first_difference(&a, &box_filled(&a, &b)) {
                failing.insert(format!("{name} {which} {label}"), d);
            }
        }
    }
    ratchet("builder = inline", cases, failing, INLINE_BUGS);
}
