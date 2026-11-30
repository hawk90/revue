//! Glyph size, the glyph rows, `measure` and `render`

use super::{patterns, DigitStyle, Digits};
use crate::utils::number_fit::fit_first;
use crate::widget::{RenderContext, View};

impl Digits {
    /// Get the height of digits in this style
    pub fn height(&self) -> usize {
        match self.style {
            DigitStyle::Braille => 4,
            _ => 5,
        }
    }

    /// Get the width of a single digit in this style
    pub fn digit_width(&self) -> usize {
        match self.style {
            DigitStyle::Braille => 2,
            _ => 3,
        }
    }

    /// Render to lines
    pub fn render_lines(&self) -> Vec<String> {
        let value = self.format_value();
        let height = self.height();
        let mut lines: Vec<String> = vec![String::new(); height];

        // Add prefix (at bottom line, small text)
        // For now, we'll skip prefix/suffix in the large display

        // Render each character
        for c in value.chars() {
            let pattern = patterns::char_pattern(self.style, c);
            for (i, row) in pattern.iter().enumerate() {
                if i < height {
                    lines[i].push_str(row);
                    lines[i].push(' '); // spacing between digits
                }
            }
        }

        lines
    }
}

impl Digits {
    /// The row below the digits: the prefix, the value as the digits show
    /// it, and the suffix
    fn label(&self) -> String {
        format!(
            "{}{}{}",
            self.prefix.as_deref().unwrap_or(""),
            self.format_value(),
            self.suffix.as_deref().unwrap_or("")
        )
    }
}

impl Digits {
    /// `text` in the digits' colors; `css` lets a rule color it when the
    /// builder set no color, as it colors the glyph rows
    fn plain(&self, ctx: &RenderContext, text: String, css: bool) -> crate::widget::Text {
        let mut text = crate::widget::Text::new(text);
        let fg = if css {
            self.fg.or_else(|| ctx.css_color_if_set())
        } else {
            self.fg
        };
        if let Some(fg) = fg {
            text = text.fg(fg);
        }
        if let Some(bg) = self.bg {
            text = text.bg(bg);
        }
        text
    }
}

impl View for Digits {
    crate::impl_view_meta!("Digits");

    /// The glyph rows ([`height`](Digits::height)), plus a row for the
    /// prefix/suffix label if there is one; as wide as the widest of them.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let glyphs = self
            .render_lines()
            .iter()
            .map(|line| crate::utils::unicode::display_width(line.trim_end()))
            .max()
            .unwrap_or(0);
        let (label, label_rows) = if self.prefix.is_some() || self.suffix.is_some() {
            let label = crate::utils::unicode::display_width(&self.label());
            (label, 1)
        } else {
            (0, 0)
        };
        let width = glyphs.max(label).min(u16::MAX as usize) as u16;
        let height = (self.height() + label_rows).min(u16::MAX as usize) as u16;
        Some((width.min(max_width), height.min(max_height)))
    }

    fn render(&self, ctx: &mut RenderContext) {
        use crate::widget::stack::vstack;
        use crate::widget::Text;

        let lines = self.render_lines();
        let mut stack = vstack();
        let width = usize::from(ctx.area.width);
        let has_label = self.prefix.is_some() || self.suffix.is_some();

        // Glyphs wider than the area would show only the leading digits:
        // the value is drawn as plain text instead, with its prefix and
        // suffix when they fit, or a lone `…` (#1669)
        let glyph_width = lines
            .iter()
            .map(|line| crate::utils::unicode::display_width(line.trim_end()))
            .max()
            .unwrap_or(0);
        if glyph_width > width {
            let forms = has_label.then(|| self.label()).into_iter();
            let text = fit_first(forms.chain([self.format_value()]), width);
            stack = stack.child_sized(self.plain(ctx, text, true), 1);
            stack.render(ctx);
            return;
        }

        for line in lines {
            let mut text = Text::new(line);
            // Builder first; a rule can colour digits that named none.
            if let Some(fg) = self.fg.or_else(|| ctx.css_color_if_set()) {
                text = text.fg(fg);
            }
            if let Some(bg) = self.bg {
                text = text.bg(bg);
            }
            // One row per pattern line: an auto-sized child would get an
            // equal share of a taller area and pull the glyph rows apart.
            stack = stack.child_sized(text, 1);
        }

        // Add prefix/suffix as regular text below; a lone `…` when the
        // label, which holds the number, does not fit (#1669)
        if has_label {
            let label = fit_first([self.label()], width);
            stack = stack.child_sized(self.plain(ctx, label, false), 1);
        }

        stack.render(ctx);
    }
}
