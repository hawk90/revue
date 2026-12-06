//! Markdown Presentation widget
//!
//! A combined widget that renders markdown with slide support,
//! supporting both preview mode (scrollable) and presentation mode (one slide at a time).
//!
//! # Features
//!
//! - **Slide parsing**: Uses `---` (horizontal rule) as slide delimiter
//! - **Header sizing**: Uses Kitty Text Sizing Protocol (OSC 66) when available
//! - **Two viewing modes**: Preview (full scroll) and Slides (one at a time)
//! - **Navigation**: Arrow keys, vim keys, or programmatic control
//!
//! # Example
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let markdown = r#"
//! # Title Slide
//!
//! Welcome to my presentation!
//!
//! ---
//!
//! ## Slide 2
//!
//! - Point 1
//! - Point 2
//!
//! ---
//!
//! ## Conclusion
//!
//! Thank you!
//! "#;
//!
//! let mut pres = MarkdownPresentation::new(markdown);
//! assert_eq!(pres.slide_count(), 3);
//! pres.next_slide();
//! assert_eq!(pres.current_index(), 1);
//! pres.toggle_mode();
//! assert_eq!(pres.current_mode(), ViewMode::Slides);
//! ```

use super::bigtext::BigText;
use super::markdown::{draw_lines, Markdown};
use crate::render::{Cell, Modifier};
use crate::style::Color;
use crate::utils::figlet::FigletFont;
use crate::utils::text_sizing::is_supported as text_sizing_supported;
use crate::utils::ScrollState;
use crate::widget::slides::{SlideContent, SlideNav};
use crate::widget::theme::{DARK_GRAY, DISABLED_FG, SEPARATOR_COLOR};
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};

/// Viewing mode for markdown presentation
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    /// Full scrollable preview of all content
    #[default]
    Preview,
    /// One slide at a time (presentation mode)
    Slides,
}

/// A widget for rendering markdown as a slideshow
///
/// Combines markdown rendering with slide navigation, supporting both
/// preview mode and presentation mode.
#[derive(Debug, Clone)]
pub struct MarkdownPresentation {
    /// Original markdown source
    source: String,
    /// Parsed slides
    nav: SlideNav,
    /// Current viewing mode
    mode: ViewMode,
    /// Where the preview's rows are scrolled to
    scroll: ScrollState,
    /// Where the shown slide's content rows are scrolled to; a slide shown
    /// anew starts at its top (#1256)
    slide_scroll: ScrollState,
    /// The widths the preview and the slide content were last drawn at:
    /// markdown wraps to its width, so these give the rows to scroll
    /// through. `None` until drawn.
    drawn_widths: std::cell::Cell<(Option<u16>, Option<u16>)>,
    /// Use text sizing protocol for headers
    use_text_sizing: bool,
    /// Figlet font for header fallback
    figlet_font: FigletFont,
    /// Background color
    /// The color the builder named, if it named one - see #656.
    bg: Option<Color>,
    /// Accent color (for headers, links, etc.)
    accent: Color,
    /// Show slide numbers in presentation mode
    show_numbers: bool,
    /// Show progress bar
    show_progress: bool,
    /// Heading color
    /// The color the builder named, if it named one - see #656.
    heading_fg: Option<Color>,
    /// Link color
    link_fg: Color,
    /// Code color
    code_fg: Color,
    /// Widget properties
    props: WidgetProps,
}

/// The slide fill and heading color a presentation uses when nothing says
/// otherwise. Named so `background_or` / `color_or` can tell "the builder set
/// this" from "the builder said nothing".
const SLIDE_BG: Color = Color::rgb(20, 20, 30);
const HEADING_FG: Color = Color::WHITE;

impl MarkdownPresentation {
    /// Create a new markdown presentation
    pub fn new(source: impl Into<String>) -> Self {
        let source = source.into();
        let nav = SlideNav::new(&source);

        Self {
            source,
            nav,
            mode: ViewMode::Preview,
            scroll: ScrollState::new(),
            slide_scroll: ScrollState::new(),
            drawn_widths: std::cell::Cell::new((None, None)),
            use_text_sizing: text_sizing_supported(),
            figlet_font: FigletFont::Block,
            bg: None,
            accent: Color::CYAN,
            show_numbers: true,
            show_progress: true,
            heading_fg: None,
            link_fg: Color::CYAN,
            code_fg: Color::YELLOW,
            props: WidgetProps::new(),
        }
    }

    /// Create from pre-parsed slides
    pub fn from_slides(slides: Vec<SlideContent>) -> Self {
        let source = slides
            .iter()
            .map(|s| s.markdown().to_string())
            .collect::<Vec<_>>()
            .join("\n---\n");
        let nav = SlideNav::from_slides(slides);

        Self {
            source,
            nav,
            mode: ViewMode::Preview,
            scroll: ScrollState::new(),
            slide_scroll: ScrollState::new(),
            drawn_widths: std::cell::Cell::new((None, None)),
            use_text_sizing: text_sizing_supported(),
            figlet_font: FigletFont::Block,
            bg: None,
            accent: Color::CYAN,
            show_numbers: true,
            show_progress: true,
            heading_fg: None,
            link_fg: Color::CYAN,
            code_fg: Color::YELLOW,
            props: WidgetProps::new(),
        }
    }

    /// Enable or disable text sizing protocol
    ///
    /// When enabled, uses Kitty's OSC 66 protocol for header rendering.
    /// When disabled (or unsupported), falls back to Figlet ASCII art.
    pub fn text_sizing(mut self, enable: bool) -> Self {
        self.use_text_sizing = enable && text_sizing_supported();
        self
    }

    /// Set the Figlet font for header fallback
    pub fn figlet_font(mut self, font: FigletFont) -> Self {
        self.figlet_font = font;
        self
    }

    /// Set background color
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Set accent color
    pub fn accent(mut self, color: Color) -> Self {
        self.accent = color;
        self
    }

    /// Set heading color
    pub fn heading_fg(mut self, color: Color) -> Self {
        self.heading_fg = Some(color);
        self
    }

    /// Set link color
    pub fn link_fg(mut self, color: Color) -> Self {
        self.link_fg = color;
        self
    }

    /// Set code color
    pub fn code_fg(mut self, color: Color) -> Self {
        self.code_fg = color;
        self
    }

    /// Show/hide slide numbers
    pub fn numbers(mut self, show: bool) -> Self {
        self.show_numbers = show;
        self
    }

    /// Show/hide progress bar
    pub fn progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    /// Set the viewing mode
    pub fn mode(mut self, mode: ViewMode) -> Self {
        self.mode = mode;
        self
    }

    /// Get the current viewing mode
    pub fn current_mode(&self) -> ViewMode {
        self.mode
    }

    /// Toggle between preview and slide mode
    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            ViewMode::Preview => ViewMode::Slides,
            ViewMode::Slides => ViewMode::Preview,
        };
    }

    /// Go to the next slide
    ///
    /// Returns `true` if navigation succeeded.
    pub fn next_slide(&mut self) -> bool {
        let moved = self.nav.advance();
        if moved {
            self.slide_scroll.scroll_to_top();
        }
        moved
    }

    /// Go to the previous slide
    ///
    /// Returns `true` if navigation succeeded.
    pub fn prev_slide(&mut self) -> bool {
        let moved = self.nav.prev();
        if moved {
            self.slide_scroll.scroll_to_top();
        }
        moved
    }

    /// Go to a specific slide by index
    pub fn goto(&mut self, index: usize) {
        self.nav.goto(index);
        self.slide_scroll.scroll_to_top();
    }

    /// Go to the first slide
    pub fn first(&mut self) {
        self.nav.first();
        self.slide_scroll.scroll_to_top();
    }

    /// Go to the last slide
    pub fn last(&mut self) {
        self.nav.last();
        self.slide_scroll.scroll_to_top();
    }

    /// Get the current slide index (0-based)
    pub fn current_index(&self) -> usize {
        self.nav.current_index()
    }

    /// Get the total number of slides
    pub fn slide_count(&self) -> usize {
        self.nav.slide_count()
    }

    /// Get the current slide
    pub fn current_slide(&self) -> Option<&SlideContent> {
        self.nav.current_slide()
    }

    /// Get the current slide's speaker notes
    pub fn current_notes(&self) -> Option<&str> {
        self.nav.current_slide().and_then(|s| s.notes())
    }

    /// Get the slide indicator string (e.g., "3/10")
    pub fn indicator(&self) -> String {
        self.nav.indicator()
    }

    /// Get the slide indicator with brackets (e.g., "[3/10]")
    pub fn indicator_bracketed(&self) -> String {
        self.nav.indicator_bracketed()
    }

    /// Get progress as a fraction (0.0 to 1.0)
    pub fn progress_value(&self) -> f32 {
        self.nav.progress()
    }

    /// Check if at the first slide
    pub fn is_first(&self) -> bool {
        self.nav.is_first()
    }

    /// Check if at the last slide
    pub fn is_last(&self) -> bool {
        self.nav.is_last()
    }

    /// Get all slides
    pub fn slides(&self) -> &[SlideContent] {
        self.nav.slides()
    }

    /// Get the original markdown source
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Scroll up: the whole document in preview mode, the shown slide's
    /// content in slides mode
    pub fn scroll_up(&mut self, lines: usize) {
        self.scroll_by(-(lines.min(isize::MAX as usize) as isize));
    }

    /// Scroll down: the whole document in preview mode, the shown slide's
    /// content in slides mode (within its rows, #1256)
    pub fn scroll_down(&mut self, lines: usize) {
        self.scroll_by(lines.min(isize::MAX as usize) as isize);
    }

    /// Scroll the current mode's rows by `rows`: the rows the markdown
    /// takes at the width it was last drawn at, or with no width limit
    /// before it is drawn
    fn scroll_by(&mut self, rows: isize) {
        let row_count = |md: Markdown, width: Option<u16>| match width {
            Some(width) => md.line_count_at(width),
            None => md.line_count(),
        };
        let (preview_width, slide_width) = self.drawn_widths.get();
        match self.mode {
            ViewMode::Preview => {
                self.scroll
                    .set_content(row_count(Markdown::new(&self.source), preview_width));
                self.scroll.scroll_by(rows);
            }
            ViewMode::Slides => {
                let rows_in_slide = self
                    .slide_content()
                    .map_or(0, |content| row_count(Markdown::new(content), slide_width));
                self.slide_scroll.set_content(rows_in_slide);
                self.slide_scroll.scroll_by(rows);
            }
        }
    }

    /// The shown slide's markdown without its title
    fn slide_content(&self) -> Option<String> {
        self.nav
            .current_slide()
            .map(|slide| self.strip_title(slide.markdown()))
    }

    /// Reset scroll position, in both modes
    pub fn scroll_to_top(&mut self) {
        self.scroll.scroll_to_top();
        self.slide_scroll.scroll_to_top();
    }

    /// Reload from new source
    pub fn reload(&mut self, source: impl Into<String>) {
        self.source = source.into();
        self.nav = SlideNav::new(&self.source);
        self.scroll.scroll_to_top();
        self.slide_scroll.scroll_to_top();
    }

    /// Render preview mode (full scrollable content)
    fn render_preview(&self, ctx: &mut RenderContext) {
        // Fill background
        self.fill_background(ctx);

        // Render full markdown using Markdown widget
        let md = Markdown::new(&self.source)
            .link_fg(self.link_fg)
            .code_fg(self.code_fg)
            .heading_fg(self.heading_fg.unwrap_or_else(|| ctx.css_color(HEADING_FG)));

        // The rows at this width, from the scrolled-to row, kept so the
        // last page is full (#973)
        let width = ctx.area.width;
        let (_, slide_width) = self.drawn_widths.get();
        self.drawn_widths.set((Some(width), slide_width));
        let lines = md.lines_at(width);
        self.scroll.set_content(lines.len());
        self.scroll.set_viewport(usize::from(ctx.area.height));
        draw_lines(lines.get(self.scroll.offset()..).unwrap_or(&[]), ctx);

        // Mode indicator in bottom right
        self.render_mode_indicator(ctx, "PREVIEW");
    }

    /// Render slide mode (one slide at a time)
    fn render_slide(&self, ctx: &mut RenderContext) {
        let area = ctx.area;

        // Fill background
        self.fill_background(ctx);

        if let Some(slide) = self.nav.current_slide() {
            // Render title with BigText if present
            let mut content_start_y = 0u16;

            if let Some(title) = slide.title() {
                let bt = BigText::new(title, 1)
                    .fg(self.heading_fg.unwrap_or_else(|| ctx.css_color(HEADING_FG)))
                    .figlet_font(self.figlet_font)
                    .force_figlet(!self.use_text_sizing);

                let title_height = bt.height();

                // Create sub-area for title
                let title_area = ctx.sub_area(
                    0,
                    1,
                    area.width,
                    title_height.min(area.height.saturating_sub(1)),
                );

                let mut title_ctx = ctx.sub_ctx(title_area);
                bt.render(&mut title_ctx);

                content_start_y = title_height + 2;

                // Separator line
                if content_start_y < area.height {
                    let sep_len = (crate::utils::display_width(title) * 2)
                        .max(20)
                        .min(area.width as usize);
                    let sep_start = (area.width as usize - sep_len) / 2;
                    for i in 0..sep_len {
                        let mut cell = Cell::new('─');
                        cell.fg = Some(self.accent);
                        ctx.set(sep_start as u16 + i as u16, content_start_y, cell);
                    }
                    content_start_y += 2;
                }
            }

            // Render content (markdown without the title)
            let content = self.strip_title(slide.markdown());
            if !content.trim().is_empty() {
                let content_area = ctx.sub_area(
                    2,
                    content_start_y,
                    area.width.saturating_sub(4),
                    area.height.saturating_sub(content_start_y + 2),
                );

                let heading_fg = self.heading_fg.unwrap_or_else(|| ctx.css_color(HEADING_FG));
                let md = Markdown::new(&content)
                    .link_fg(self.link_fg)
                    .code_fg(self.code_fg)
                    .heading_fg(heading_fg);

                // The rows at the content's width, from the scrolled-to row,
                // as the preview scrolls the document (#1256)
                let width = content_area.width;
                let (preview_width, _) = self.drawn_widths.get();
                self.drawn_widths.set((preview_width, Some(width)));
                let lines = md.lines_at(width);
                self.slide_scroll.set_content(lines.len());
                self.slide_scroll
                    .set_viewport(usize::from(content_area.height));

                let mut content_ctx = ctx.sub_ctx(content_area);
                draw_lines(
                    lines.get(self.slide_scroll.offset()..).unwrap_or(&[]),
                    &mut content_ctx,
                );

                // ▲ / ▼ at the content's right edge while rows are above
                // or below the view
                let marker_x = content_area.x + content_area.width.saturating_sub(1);
                let marker = |ctx: &mut RenderContext, y: u16, ch: char| {
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(self.accent);
                    ctx.set(marker_x - ctx.area.x, y - ctx.area.y, cell);
                };
                if content_area.height > 0 {
                    if self.slide_scroll.has_above() {
                        marker(ctx, content_area.y, '▲');
                    }
                    if self.slide_scroll.has_below() {
                        marker(ctx, content_area.y + content_area.height - 1, '▼');
                    }
                }
            }
        }

        // Footer
        self.render_footer(ctx);
    }

    /// Strip the first heading from markdown content
    fn strip_title(&self, markdown: &str) -> String {
        let mut lines = markdown.lines().peekable();
        let mut result = String::new();
        let mut skipped_title = false;

        while let Some(line) = lines.next() {
            // Skip first H1/H2 heading
            if !skipped_title
                && (line.trim_start().starts_with("# ") || line.trim_start().starts_with("## "))
            {
                skipped_title = true;
                // Skip any immediately following blank lines
                while lines.peek().is_some_and(|l| l.trim().is_empty()) {
                    lines.next();
                }
                continue;
            }
            result.push_str(line);
            result.push('\n');
        }

        result
    }

    /// Fill the background with the background color
    fn fill_background(&self, ctx: &mut RenderContext) {
        // The accent, the link color and the code color each say something one
        // rule cannot; the slide fill and its heading are the base.
        let bg = self.bg.unwrap_or_else(|| ctx.css_background(SLIDE_BG));
        ctx.fill_box_background(bg);
    }

    /// Render mode indicator
    fn render_mode_indicator(&self, ctx: &mut RenderContext, mode_text: &str) {
        let area = ctx.area;
        let text = format!(" {} ", mode_text);
        let start_x = area.width.saturating_sub(text.len() as u16 + 1);
        let y: u16 = 1;

        for (i, ch) in text.chars().enumerate() {
            let mut cell = Cell::new(ch);
            cell.fg = Some(Color::BLACK);
            cell.bg = Some(self.accent);
            cell.modifier = Modifier::BOLD;
            ctx.set(start_x + i as u16, y, cell);
        }
    }

    /// Render footer with slide numbers and progress
    fn render_footer(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let footer_y = area.height - 1;

        // Slide numbers
        if self.show_numbers && self.nav.slide_count() > 0 {
            let num_str = self.nav.indicator();
            let start_x = area.width.saturating_sub(num_str.len() as u16 + 1);
            for (i, ch) in num_str.chars().enumerate() {
                let mut cell = Cell::new(ch);
                cell.fg = Some(DISABLED_FG);
                ctx.set(start_x + i as u16, footer_y, cell);
            }
        }

        // Progress bar
        if self.show_progress && self.nav.slide_count() > 0 {
            let bar_width = (area.width / 3).max(10);
            let progress = self.nav.progress();
            let filled = (bar_width as f32 * progress) as u16;

            for i in 0..bar_width {
                let ch = if i < filled { '━' } else { '─' };
                let mut cell = Cell::new(ch);
                cell.fg = Some(if i < filled {
                    self.accent
                } else {
                    SEPARATOR_COLOR
                });
                ctx.set(1 + i, footer_y, cell);
            }
        }

        // Mode indicator
        let mode_str = match self.mode {
            ViewMode::Preview => "[P]",
            ViewMode::Slides => "[S]",
        };
        let mode_x = (area.width / 2).saturating_sub(1);
        for (i, ch) in mode_str.chars().enumerate() {
            let mut cell = Cell::new(ch);
            cell.fg = Some(DARK_GRAY);
            ctx.set(mode_x + i as u16, footer_y, cell);
        }
    }
}

impl Default for MarkdownPresentation {
    fn default() -> Self {
        Self::new("")
    }
}

impl View for MarkdownPresentation {
    crate::impl_view_meta!("MarkdownPresentation");

    fn render(&self, ctx: &mut RenderContext) {
        if ctx.area.width == 0 || ctx.area.height == 0 {
            return;
        }

        match self.mode {
            ViewMode::Preview => self.render_preview(ctx),
            ViewMode::Slides => self.render_slide(ctx),
        }
    }
}

impl_styled_view!(MarkdownPresentation);
impl_props_builders!(MarkdownPresentation);

/// Create a new markdown presentation
pub fn markdown_presentation(source: impl Into<String>) -> MarkdownPresentation {
    MarkdownPresentation::new(source)
}
