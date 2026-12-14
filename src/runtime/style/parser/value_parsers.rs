//! Value parsing functions for CSS property values

use crate::style::{CalcExpr, Color, GridPlacement, GridTemplate, GridTrack, Size, Spacing};

/// Parse a length value (e.g., "100", "100px")
pub fn parse_length(value: &str) -> Option<u16> {
    parse_cells(value)
}

/// Parse a signed length value (e.g., "-10", "10px")
pub fn parse_signed_length(value: &str) -> Option<i16> {
    parse_cells(value)
}

/// A number of cells, with or without `px`
fn parse_cells<T: std::str::FromStr>(value: &str) -> Option<T> {
    let value = value.trim();
    match value.strip_suffix("px") {
        Some(number) => number.trim().parse().ok(),
        None => value.parse().ok(),
    }
}

/// A finite number: Rust's `f32` parsing also takes `NaN`, `inf` and
/// `1e400` (infinite), which CSS has no value for (#1988)
pub(super) fn parse_number(value: &str) -> Option<f32> {
    value.parse::<f32>().ok().filter(|n| n.is_finite())
}

/// Parse a size value (e.g., "auto", "100", "100px", "50%"); `None` when it
/// is not one, a negative percentage included
pub fn parse_size(value: &str) -> Option<Size> {
    let value = value.trim();
    if value == "auto" {
        Some(Size::Auto)
    } else if let Some(stripped) = value.strip_suffix('%') {
        parse_number(stripped.trim())
            .filter(|&percent| percent >= 0.0)
            .map(Size::Percent)
    } else {
        parse_length(value).map(Size::Fixed)
    }
}

/// Parse a color value (hex, rgb(), hsl(), or named color)
pub fn parse_color(value: &str) -> Option<Color> {
    let value = value.trim();

    // transparent keyword
    if value.eq_ignore_ascii_case("transparent") {
        return Some(Color::TRANSPARENT);
    }

    // Named colors (CSS Color Level 4 subset - most commonly used)
    if let Some(c) = parse_named_color(value) {
        return Some(c);
    }

    // Hex color: hex digits only (from_str_radix would take a '+', and a
    // non-ASCII char makes byte length and char count differ)
    if let Some(hex) = value
        .strip_prefix('#')
        .filter(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        if hex.len() == 6 {
            if let Ok(v) = u32::from_str_radix(hex, 16) {
                return Some(Color::hex(v));
            }
        } else if hex.len() == 3 {
            // Short hex (#RGB -> #RRGGBB)
            let chars: Vec<char> = hex.chars().collect();
            let r = u8::from_str_radix(&format!("{}{}", chars[0], chars[0]), 16).ok()?;
            let g = u8::from_str_radix(&format!("{}{}", chars[1], chars[1]), 16).ok()?;
            let b = u8::from_str_radix(&format!("{}{}", chars[2], chars[2]), 16).ok()?;
            return Some(Color::rgb(r, g, b));
        }
    }

    // rgb(r, g, b) and rgba(r, g, b, a); either takes the optional alpha
    if let Some(inner) = function_args(value, &["rgb", "rgba"]) {
        let parts: Vec<&str> = inner.split(',').collect();
        if let [r, g, b, alpha @ ..] = parts.as_slice() {
            let r: u8 = r.trim().parse().ok()?;
            let g: u8 = g.trim().parse().ok()?;
            let b: u8 = b.trim().parse().ok()?;
            return Some(Color::rgba(r, g, b, parse_alpha(alpha)?));
        }
    }

    // hsl(h, s%, l%) and hsla(h, s%, l%, a); either takes the optional alpha
    if let Some(inner) = function_args(value, &["hsl", "hsla"]) {
        let parts: Vec<&str> = inner.split(',').collect();
        if let [h, s, l, alpha @ ..] = parts.as_slice() {
            // The hue goes round the circle; saturation and lightness are
            // clamped to 0..=100%, as in CSS
            let h = parse_number(h.trim())?.rem_euclid(360.0);
            let s = parse_number(s.trim().trim_end_matches('%'))?.clamp(0.0, 100.0);
            let l = parse_number(l.trim().trim_end_matches('%'))?.clamp(0.0, 100.0);
            let (r, g, b) = hsl_to_rgb(h, s / 100.0, l / 100.0);
            return Some(Color::rgba(r, g, b, parse_alpha(alpha)?));
        }
    }

    None
}

/// The arguments of `name(...)` for one of `names`, in any ASCII case
fn function_args<'a>(value: &'a str, names: &[&str]) -> Option<&'a str> {
    let (name, rest) = value.split_once('(')?;
    let inner = rest.strip_suffix(')')?;
    names
        .iter()
        .any(|known| known.eq_ignore_ascii_case(name))
        .then_some(inner)
}

/// The alpha after the color channels: none is opaque, one is a number from
/// 0 to 1 or a percentage (clamped, as CSS does), more is not a color
fn parse_alpha(rest: &[&str]) -> Option<u8> {
    let alpha = match rest {
        [] => return Some(255),
        [alpha] => alpha.trim(),
        _ => return None,
    };
    let fraction = match alpha.strip_suffix('%') {
        Some(percent) => parse_number(percent.trim())? / 100.0,
        None => parse_number(alpha)?,
    };
    Some((fraction.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Convert HSL to RGB
fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    if s == 0.0 {
        let v = (l * 255.0).round() as u8;
        return (v, v, v);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let h = h / 360.0;

    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);

    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

/// Parse CSS named colors, in any ASCII case (only ASCII: the Kelvin sign
/// is no `k`)
fn parse_named_color(value: &str) -> Option<Color> {
    match value.to_ascii_lowercase().as_str() {
        // Basic colors
        "white" => Some(Color::WHITE),
        "black" => Some(Color::BLACK),
        "red" => Some(Color::RED),
        "green" => Some(Color::GREEN),
        "blue" => Some(Color::BLUE),
        "cyan" | "aqua" => Some(Color::CYAN),
        "yellow" => Some(Color::YELLOW),
        "magenta" | "fuchsia" => Some(Color::MAGENTA),
        // Extended CSS named colors
        "orange" => Some(Color::rgb(255, 165, 0)),
        "orangered" => Some(Color::rgb(255, 69, 0)),
        "tomato" => Some(Color::rgb(255, 99, 71)),
        "coral" => Some(Color::rgb(255, 127, 80)),
        "salmon" => Some(Color::rgb(250, 128, 114)),
        "pink" => Some(Color::rgb(255, 192, 203)),
        "hotpink" => Some(Color::rgb(255, 105, 180)),
        "deeppink" => Some(Color::rgb(255, 20, 147)),
        "purple" => Some(Color::rgb(128, 0, 128)),
        "rebeccapurple" => Some(Color::rgb(102, 51, 153)),
        "indigo" => Some(Color::rgb(75, 0, 130)),
        "violet" => Some(Color::rgb(238, 130, 238)),
        "orchid" => Some(Color::rgb(218, 112, 214)),
        "plum" => Some(Color::rgb(221, 160, 221)),
        "gold" => Some(Color::rgb(255, 215, 0)),
        "khaki" => Some(Color::rgb(240, 230, 140)),
        "lime" => Some(Color::rgb(0, 255, 0)),
        "limegreen" => Some(Color::rgb(50, 205, 50)),
        "forestgreen" => Some(Color::rgb(34, 139, 34)),
        "darkgreen" => Some(Color::rgb(0, 100, 0)),
        "olive" => Some(Color::rgb(128, 128, 0)),
        "teal" => Some(Color::rgb(0, 128, 128)),
        "navy" => Some(Color::rgb(0, 0, 128)),
        "royalblue" => Some(Color::rgb(65, 105, 225)),
        "dodgerblue" => Some(Color::rgb(30, 144, 255)),
        "skyblue" => Some(Color::rgb(135, 206, 235)),
        "steelblue" => Some(Color::rgb(70, 130, 180)),
        "slateblue" => Some(Color::rgb(106, 90, 205)),
        "darkblue" => Some(Color::rgb(0, 0, 139)),
        "brown" => Some(Color::rgb(165, 42, 42)),
        "maroon" => Some(Color::rgb(128, 0, 0)),
        "sienna" => Some(Color::rgb(160, 82, 45)),
        "chocolate" => Some(Color::rgb(210, 105, 30)),
        "tan" => Some(Color::rgb(210, 180, 140)),
        "beige" => Some(Color::rgb(245, 245, 220)),
        "ivory" => Some(Color::rgb(255, 255, 240)),
        "linen" => Some(Color::rgb(250, 240, 230)),
        "gray" | "grey" => Some(Color::rgb(128, 128, 128)),
        "darkgray" | "darkgrey" => Some(Color::rgb(169, 169, 169)),
        "lightgray" | "lightgrey" => Some(Color::rgb(211, 211, 211)),
        "dimgray" | "dimgrey" => Some(Color::rgb(105, 105, 105)),
        "silver" => Some(Color::rgb(192, 192, 192)),
        "whitesmoke" => Some(Color::rgb(245, 245, 245)),
        "snow" => Some(Color::rgb(255, 250, 250)),
        "crimson" => Some(Color::rgb(220, 20, 60)),
        "firebrick" => Some(Color::rgb(178, 34, 34)),
        "darkred" => Some(Color::rgb(139, 0, 0)),
        "springgreen" => Some(Color::rgb(0, 255, 127)),
        "turquoise" => Some(Color::rgb(64, 224, 208)),
        "slategray" | "slategrey" => Some(Color::rgb(112, 128, 144)),
        _ => None,
    }
}

/// How many tracks one `grid-template-*` value can define, however it spells them
const MAX_GRID_TRACKS: usize = 10_000;

/// Parse a grid template like "1fr 2fr 1fr", "repeat(3, 1fr)", or "minmax(100px, 1fr)"
///
/// `none` is the empty template. `None` when any part is not a track, so an
/// invalid value is dropped as a whole, as CSS does.
///
/// `minmax(min, max)` becomes its `max` track: [`GridTrack`] has no form that
/// keeps both. The minimum must still be a valid track, or the whole template
/// is invalid. (#1942 plans `minmax` for 4.0.)
pub fn parse_grid_template(value: &str) -> Option<GridTemplate> {
    let value = value.trim();
    if value == "none" {
        return Some(GridTemplate::new(Vec::new()));
    }
    if value.is_empty() {
        return None;
    }
    let mut tracks: Vec<GridTrack> = Vec::new();
    let bytes = value.as_bytes();
    let mut pos = 0;

    while pos < bytes.len() {
        // Skip whitespace (CSS grid values are ASCII-only)
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }

        // Check for repeat() function
        if value[pos..].starts_with("repeat(") {
            let (repeat_tracks, new_pos) = parse_repeat_function(&value[pos..])?;
            let room = MAX_GRID_TRACKS.saturating_sub(tracks.len());
            tracks.extend(repeat_tracks.into_iter().take(room));
            pos += new_pos;
            continue;
        }

        // Check for minmax() function
        if value[pos..].starts_with("minmax(") {
            let (track, new_pos) = parse_minmax_function(&value[pos..])?;
            if tracks.len() < MAX_GRID_TRACKS {
                tracks.push(track);
            }
            pos += new_pos;
            continue;
        }

        // Parse regular token (no spaces) - use byte slicing directly
        let start = pos;
        while pos < bytes.len() && !bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }

        if pos > start {
            // Direct slice - no allocation needed
            let track = parse_grid_track(&value[start..pos])?;
            if tracks.len() < MAX_GRID_TRACKS {
                tracks.push(track);
            }
        }
    }

    Some(GridTemplate::new(tracks))
}

/// Parse repeat(count, track) function
/// Returns (expanded tracks, bytes consumed)
fn parse_repeat_function(value: &str) -> Option<(Vec<GridTrack>, usize)> {
    let (inner, used) = function_call(value, "repeat")?;
    let (first, second) = inner.split_once(',')?;

    let count: usize = first
        .trim()
        .parse()
        .ok()
        .filter(|&c| c > 0 && c <= MAX_GRID_TRACKS)?;
    let track_def = second.trim();

    // Parse the track definition (could be a single track or minmax)
    let track = if track_def.starts_with("minmax(") {
        parse_minmax_function(track_def).map(|(t, _)| t)?
    } else {
        parse_grid_track(track_def)?
    };

    // Expand the repeat
    let tracks = vec![track; count];
    Some((tracks, used))
}

/// Parse minmax(min, max) function
/// Returns (GridTrack, bytes consumed)
fn parse_minmax_function(value: &str) -> Option<(GridTrack, usize)> {
    let (inner, used) = function_call(value, "minmax")?;
    let (first, second) = inner.split_once(',')?;

    let _min_track = parse_grid_track(first.trim())?;
    let max_track = parse_grid_track(second.trim())?;

    // GridTrack cannot hold both, and adding a variant would break exhaustive
    // matches in 3.x: keep the maximum (#1926, 4.0: #1942)
    Some((max_track, used))
}

/// The inside of a `name(..)` call at the start of `value`, and the bytes up
/// to and including its closing parenthesis; `None` when it never closes
fn function_call<'a>(value: &'a str, name: &str) -> Option<(&'a str, usize)> {
    let args = value.strip_prefix(name)?.strip_prefix('(')?;
    let mut depth = 1_usize;
    for (i, b) in args.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&args[..i], name.len() + 1 + i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

/// Parse a single grid track value
fn parse_grid_track(value: &str) -> Option<GridTrack> {
    let value = value.trim();

    if value == "auto" {
        return Some(GridTrack::Auto);
    }
    if value == "min-content" {
        return Some(GridTrack::MinContent);
    }
    if value == "max-content" {
        return Some(GridTrack::MaxContent);
    }

    // Check for fr unit (e.g., "1fr", "2.5fr")
    if let Some(stripped) = value.strip_suffix("fr") {
        if let Some(fr_val) = parse_number(stripped.trim()) {
            if fr_val > 0.0 {
                return Some(GridTrack::Fr(fr_val));
            }
        }
    }

    // Check for px unit
    if let Some(stripped) = value.strip_suffix("px") {
        if let Ok(px) = stripped.trim().parse::<u16>() {
            return Some(GridTrack::Fixed(px));
        }
    }

    // Try plain number
    if let Ok(n) = value.parse::<u16>() {
        return Some(GridTrack::Fixed(n));
    }

    None
}

/// Parse grid placement like "1", "1 / 3", "span 2" or "auto"; `None` when it is not one
///
/// A line is a positive number and a span a positive count, as in CSS. A
/// negative line, which CSS counts from the end, is rejected too: the
/// placement cannot hold one, since a negative end means a span (#1986).
pub fn parse_grid_placement(value: &str) -> Option<GridPlacement> {
    let value = value.trim();

    // "start / end": each side a line or auto, the end may be "span N"
    if let Some((start, end)) = value.split_once('/') {
        let start = parse_grid_line(start)?;
        let end = end.trim();
        if let Some(span) = end.strip_prefix("span") {
            return Some(GridPlacement {
                start,
                end: -parse_grid_span(span)?,
            });
        }
        return Some(GridPlacement::from_to(start, parse_grid_line(end)?));
    }

    if let Some(span) = value.strip_prefix("span") {
        return parse_grid_span(span).map(GridPlacement::span);
    }

    match parse_grid_line(value)? {
        0 => Some(GridPlacement::auto()),
        n => Some(GridPlacement::line(n)),
    }
}

/// One side of a grid placement: a line number from 1, or `auto` as 0
fn parse_grid_line(value: &str) -> Option<i16> {
    match value.trim() {
        "auto" => Some(0),
        line => line.parse().ok().filter(|&line: &i16| line > 0),
    }
}

/// The count after `span`: at least 1
fn parse_grid_span(value: &str) -> Option<i16> {
    value.trim().parse().ok().filter(|&count: &i16| count > 0)
}

/// Parse spacing values with shorthand support
///
/// Supports CSS shorthand syntax for padding and margin:
/// - 1 value: all sides (e.g., `padding: 10px`)
/// - 2 values: vertical | horizontal (e.g., `padding: 10px 20px`)
/// - 3 values: top | horizontal | bottom (e.g., `padding: 10px 20px 5px`)
/// - 4 values: top | right | bottom | left (e.g., `padding: 10px 20px 15px 25px`)
///
/// # Examples
///
/// The parser is internal; the same shorthand reaches a style through
/// `padding` / `margin` in CSS:
///
/// ```rust
/// use revue::style::{apply_declaration, Style};
/// use std::collections::HashMap;
///
/// let padding = |value: &str| {
///     let mut style = Style::default();
///     apply_declaration(&mut style, "padding", value, &HashMap::new());
///     let p = style.spacing.padding;
///     (p.top, p.right, p.bottom, p.left)
/// };
///
/// // 1 value: all sides
/// assert_eq!(padding("10px"), (10, 10, 10, 10));
///
/// // 2 values: vertical | horizontal
/// assert_eq!(padding("10px 20px"), (10, 20, 10, 20));
///
/// // 3 values: top | horizontal | bottom
/// assert_eq!(padding("10px 20px 5px"), (10, 20, 5, 20));
///
/// // 4 values: top | right | bottom | left
/// assert_eq!(padding("10px 20px 15px 25px"), (10, 20, 15, 25));
/// ```
pub fn parse_spacing(value: &str) -> Option<Spacing> {
    let values: Vec<&str> = value.split_whitespace().collect();

    match values.len() {
        0 => None,
        1 => {
            // padding: 10px -> all sides
            let v = parse_length(values[0])?;
            Some(Spacing::all(v))
        }
        2 => {
            // padding: 10px 20px -> top/bottom: 10, left/right: 20
            let v = parse_length(values[0])?;
            let h = parse_length(values[1])?;
            Some(Spacing {
                top: v,
                right: h,
                bottom: v,
                left: h,
            })
        }
        3 => {
            // padding: 10px 20px 5px -> top: 10, left/right: 20, bottom: 5
            let top = parse_length(values[0])?;
            let h = parse_length(values[1])?;
            let bottom = parse_length(values[2])?;
            Some(Spacing {
                top,
                right: h,
                bottom,
                left: h,
            })
        }
        4 => {
            // padding: 10px 20px 15px 25px -> top: 10, right: 20, bottom: 15, left: 25
            let top = parse_length(values[0])?;
            let right = parse_length(values[1])?;
            let bottom = parse_length(values[2])?;
            let left = parse_length(values[3])?;
            Some(Spacing {
                top,
                right,
                bottom,
                left,
            })
        }
        _ => None,
    }
}

/// Parse a CSS calc() expression
///
/// Supports simplified two-operand expressions:
/// - `calc(100% - 20)` or `calc(100% - 20px)`
/// - `calc(50% + 10)`
/// - `calc(80 - 20)`
/// - `calc(100% * 0.5)`
/// - `calc(200 / 2)`
///
/// Returns `None` if parsing fails.
pub fn parse_calc(value: &str) -> Option<CalcExpr> {
    let value = value.trim();
    let inner = value.strip_prefix("calc(")?.strip_suffix(')')?.trim();

    // Find the operator by scanning for ` + `, ` - `, ` * `, ` / ` (with spaces)
    let (left_str, op, right_str) = find_operator(inner)?;

    let left = parse_calc_operand(left_str.trim())?;
    let right_trimmed = right_str.trim();

    match op {
        '+' => {
            let right = parse_calc_operand(right_trimmed)?;
            Some(CalcExpr::Add(Box::new(left), Box::new(right)))
        }
        '-' => {
            let right = parse_calc_operand(right_trimmed)?;
            Some(CalcExpr::Sub(Box::new(left), Box::new(right)))
        }
        '*' => {
            let scalar = parse_number(right_trimmed)?;
            Some(CalcExpr::Mul(Box::new(left), scalar))
        }
        '/' => {
            let scalar = parse_number(right_trimmed)?;
            Some(CalcExpr::Div(Box::new(left), scalar))
        }
        _ => None,
    }
}

/// Find the binary operator in a calc expression, returning (left, op, right)
fn find_operator(expr: &str) -> Option<(&str, char, &str)> {
    for op in ['+', '-', '*', '/'] {
        let pattern = format!(" {} ", op);
        if let Some(pos) = expr.find(&pattern) {
            let left = &expr[..pos];
            let right = &expr[pos + pattern.len()..];
            return Some((left, op, right));
        }
    }
    None
}

/// Parse a single operand in a calc expression (percentage or fixed value)
fn parse_calc_operand(value: &str) -> Option<CalcExpr> {
    let value = value.trim();
    if let Some(pct) = value.strip_suffix('%') {
        Some(CalcExpr::Percent(parse_number(pct.trim())?))
    } else if let Some(px) = value.strip_suffix("px") {
        let v: u16 = px.trim().parse().ok()?;
        Some(CalcExpr::Fixed(v))
    } else if let Ok(v) = value.parse::<u16>() {
        Some(CalcExpr::Fixed(v))
    } else {
        None
    }
}

#[cfg(test)]
mod hex_tests {
    use super::parse_color;

    #[test]
    fn a_hex_with_non_ascii_characters_or_a_sign_is_no_color() {
        // "€" is 3 bytes but 1 char; from_str_radix takes a leading '+' (#863)
        assert_eq!(parse_color("#€"), None);
        assert_eq!(parse_color("#é1"), None);
        assert_eq!(parse_color("#+fffff"), None);
    }
}

#[cfg(test)]
mod case_tests {
    use super::parse_color;
    use crate::style::Color;

    /// parse_color is also called outside the stylesheet (rich text markup),
    /// on values nothing has lowercased (#1990)
    #[test]
    fn color_functions_match_in_any_ascii_case() {
        assert_eq!(parse_color("RGB(1, 2, 3)"), Some(Color::rgb(1, 2, 3)));
        assert_eq!(
            parse_color("Rgba(1, 2, 3, 0)"),
            Some(Color::rgba(1, 2, 3, 0))
        );
        assert_eq!(
            parse_color("HSL(0, 100%, 50%)"),
            Some(Color::rgb(255, 0, 0))
        );
        assert_eq!(
            parse_color("hSlA(0, 100%, 50%, 1)"),
            Some(Color::rgb(255, 0, 0))
        );
        assert_eq!(parse_color("RED"), Some(Color::RED));
        assert_eq!(parse_color("\u{212A}haki"), None);
    }
}
