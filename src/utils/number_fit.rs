//! Fitting numbers into slots of a fixed width (the number-fit rule, #1659)
//!
//! A number is never partly shown: cutting digits or cutting with `…`
//! makes it read as another number (`155123` → `15512`, `-12` → `-1`).
//! Each kind of number has its own ladder, and the first step that fits wins:
//!
//! - A measured value (axis ticks, data values, sizes) is shown in full,
//!   then in lossless short notation (`150000` → `150k`), then in lossy short
//!   notation (fewer decimals, rounded `k`/`M`), then as a lone `…`. A
//!   precision the caller set is never rounded away: the lossy step is
//!   skipped. [`fit_number`] fits one value, [`format_set`] one axis or column.
//! - An exact number (line, page and row numbers, IDs, `n/m` counters) is
//!   never shortened: [`fit_exact`] shows it or a lone `…`.
//! - A time drops its seconds, then its date, then becomes a lone `…`; it is
//!   never rounded ([`fit_time`]).
//! - A percentage reads 100% only at exactly 1 and 0% only at exactly 0
//!   ([`fit_percent`]).
//!
//! The sign is always kept and counted, and `-0` prints as `0`. Widening the
//! slot, thinning axis labels (`chart_render::label_ticks`) and dropping
//! whole fields by priority are the widget's steps before these.
//!
//! Short notation uses one scale for a whole set: `k`, `M`, `G`, `T` for
//! 10^3 to 10^12 and an engineering exponent (`e15`, `e-6`) past them.

// The widgets move onto these functions one issue at a time (#1659).
#![allow(dead_code)]

use crate::utils::unicode::display_width;

/// The mark for a number that does not fit its slot
pub(crate) const ELLIPSIS: &str = "…";

/// Significant digits kept from an `f64`: the 17th digit is binary noise
/// (`0.1 + 0.2` reads `0.3`)
const SIGNIFICANT: i32 = 15;

/// A finite number as decimal digits: |value| = `d0.d1d2… × 10^lead`
///
/// `digits` has no trailing zeros, and is empty for zero (which has no sign).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dec {
    neg: bool,
    digits: Vec<u8>,
    /// The decimal place of `digits[0]` (0 = ones, -1 = tenths)
    lead: i32,
}

impl Dec {
    const ZERO: Dec = Dec {
        neg: false,
        digits: Vec::new(),
        lead: 0,
    };

    /// `value` to [`SIGNIFICANT`] digits, or None when it is NaN or infinite
    pub(crate) fn from_f64(value: f64) -> Option<Dec> {
        if !value.is_finite() {
            return None;
        }
        if value == 0.0 {
            return Some(Dec::ZERO);
        }
        let s = format!("{:.*e}", (SIGNIFICANT - 1) as usize, value.abs());
        let (mantissa, exp) = s.split_once('e')?;
        let lead: i32 = exp.parse().ok()?;
        let digits = mantissa
            .bytes()
            .filter(u8::is_ascii_digit)
            .map(|b| b - b'0')
            .collect();
        Some(Dec::new(value < 0.0, digits, lead))
    }

    /// `n` exactly
    pub(crate) fn from_u64(n: u64) -> Dec {
        let s = n.to_string();
        let digits = s.bytes().map(|b| b - b'0').collect();
        Dec::new(false, digits, s.len() as i32 - 1)
    }

    fn new(neg: bool, mut digits: Vec<u8>, mut lead: i32) -> Dec {
        let first = digits.iter().position(|&d| d != 0);
        let Some(first) = first else {
            return Dec::ZERO;
        };
        digits.drain(..first);
        lead -= first as i32;
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Dec { neg, digits, lead }
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// The place of the last nonzero digit, or None for zero
    fn low(&self) -> Option<i32> {
        (!self.is_zero()).then(|| self.lead - self.digits.len() as i32 + 1)
    }

    /// The digit at decimal `place`
    fn digit(&self, place: i32) -> u8 {
        let i = self.lead - place;
        if i < 0 {
            return 0;
        }
        self.digits.get(i as usize).copied().unwrap_or(0)
    }

    /// Rounded to decimal `place`, half away from zero
    pub(crate) fn round_to(&self, place: i32) -> Dec {
        if self.is_zero() {
            return Dec::ZERO;
        }
        let keep = self.lead - place + 1;
        if keep >= self.digits.len() as i32 {
            return self.clone();
        }
        if keep <= 0 {
            // Below the place: 0.6 rounds to 1, 0.4 and 0.06 to 0
            return if keep == 0 && self.digits[0] >= 5 {
                Dec::new(self.neg, vec![1], place)
            } else {
                Dec::ZERO
            };
        }
        let keep = keep as usize;
        let mut digits = self.digits[..keep].to_vec();
        let mut lead = self.lead;
        if self.digits[keep] >= 5 {
            let mut i = keep;
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    lead += 1;
                    break;
                }
                i -= 1;
                if digits[i] == 9 {
                    digits[i] = 0;
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
        Dec::new(self.neg, digits, lead)
    }

    /// The digits of |value| / 10^`scale` with `decimals` decimals, after
    /// rounding (call [`Dec::round_to`] first, or digits are dropped)
    fn plain(&self, scale: i32, decimals: usize) -> String {
        let low = scale - decimals as i32;
        let high = if self.is_zero() {
            scale
        } else {
            self.lead.max(scale)
        };
        let mut out = String::new();
        let mut place = high;
        while place >= low {
            if place == scale - 1 {
                out.push('.');
            }
            out.push(char::from(b'0' + self.digit(place)));
            place -= 1;
        }
        out
    }

    /// The label of this number at `scale` with `decimals` decimals,
    /// rounded half away from zero; the sign is kept unless it rounds to 0
    pub(crate) fn label(&self, scale: i32, decimals: usize) -> String {
        format!("{}{}", self.mantissa(scale, decimals), scale_suffix(scale))
    }

    /// [`Dec::label`] without the scale's suffix
    pub(crate) fn mantissa(&self, scale: i32, decimals: usize) -> String {
        let rounded = self.round_to(scale - decimals as i32);
        let sign = if rounded.neg && !rounded.is_zero() {
            "-"
        } else {
            ""
        };
        format!("{sign}{}", rounded.plain(scale, decimals))
    }

    /// The place of the first digit, or None for zero
    pub(crate) fn lead(&self) -> Option<i32> {
        (!self.is_zero()).then_some(self.lead)
    }

    /// Whether the number is a whole multiple of 10^`place`
    pub(crate) fn is_multiple_of(&self, place: i32) -> bool {
        self.low().is_none_or(|low| low >= place)
    }
}

/// The suffix of a power-of-1000 scale: `k` to `T`, then an exponent
fn scale_suffix(scale: i32) -> String {
    match scale {
        0 => String::new(),
        3 => "k".into(),
        6 => "M".into(),
        9 => "G".into(),
        12 => "T".into(),
        s => format!("e{s}"),
    }
}

/// `text` when it fits `width` columns, else a lone `…` (nothing at width 0)
fn fit_or_ellipsis(text: String, width: usize) -> String {
    if display_width(&text) <= width {
        text
    } else if width == 0 {
        String::new()
    } else {
        ELLIPSIS.to_string()
    }
}

/// The first of `forms` that fits `width` columns, else a lone `…`
/// (nothing at width 0)
pub(crate) fn fit_first<I>(forms: I, width: usize) -> String
where
    I: IntoIterator<Item = String>,
{
    forms
        .into_iter()
        .find(|form| display_width(form) <= width)
        .unwrap_or_else(|| fit_or_ellipsis(ELLIPSIS.to_string(), width))
}

/// The label of a NaN or infinite value
fn non_finite(value: f64) -> String {
    if value.is_nan() {
        "NaN".into()
    } else if value > 0.0 {
        "inf".into()
    } else {
        "-inf".into()
    }
}

/// The number of decimal digits of `n` (1 for 0), the width of a gutter
/// that holds numbers up to `n`
pub(crate) fn digits(n: u64) -> usize {
    n.checked_ilog10().map_or(1, |log| log as usize + 1)
}

/// An exact number (line, page or row number, ID, `n/m` counter) in
/// `width` columns: never shortened, a lone `…` when it does not fit
pub(crate) fn fit_exact(number: impl std::fmt::Display, width: usize) -> String {
    fit_or_ellipsis(number.to_string(), width)
}

/// One measured value in `width` columns
///
/// In full, then in lossless short notation (`150000` → `150k`), then, when
/// `precision` is None, in lossy short notation (`1234567` → `1.23M`),
/// then a lone `…`. With a `precision` the full form has exactly that many
/// decimals. The sign is kept, `-0` prints as `0`, and NaN and infinities
/// print as `NaN`, `inf` and `-inf`.
pub(crate) fn fit_number(value: f64, width: usize, precision: Option<usize>) -> String {
    format_set(&[value], width, precision)
        .pop()
        .unwrap_or_default()
}

/// A scale and decimal count shared by every value of a set
#[derive(Clone, Copy, Debug)]
struct Notation {
    scale: i32,
    decimals: usize,
}

/// The values of one axis or column formatted together in `width` columns
///
/// All values share one scale (`k`, `M`, … or an exponent) and one decimal
/// count, so `500` never sits next to `1.0e3`. Trailing zeros are dropped
/// only when every value can drop them (`0.5`, `1.25` → `0.50`, `1.25`).
/// Zero prints `0`, without the unit or decimals (`0 2k 4k`, `0 0.5 1.0`),
/// except that the full form keeps a `precision`'s decimals (`0.00`).
/// The ladder is the one of [`fit_number`]; a lossy notation must keep each
/// value's leading digit and keep distinct values distinct. When no
/// notation fits every value, the one that fits the most is used and the
/// others become a lone `…` (thinning the labels is the caller's step).
pub(crate) fn format_set(values: &[f64], width: usize, precision: Option<usize>) -> Vec<String> {
    format_set_with(values, width, precision, true)
}

/// [`format_set`], with the lossy notations only when `lossy` (and no
/// `precision`): an axis tries the lossless notations, then thins its
/// labels, and only then rounds them (#1659)
pub(crate) fn format_set_with(
    values: &[f64],
    width: usize,
    precision: Option<usize>,
    lossy: bool,
) -> Vec<String> {
    format_set_in(values, |_| width, precision, lossy)
}

/// [`format_set`] with a slot of its own for each value: value `i` is
/// fitted into `width_of(i)` columns. The values still share one notation;
/// it is the first that fits every value its own slot.
pub(crate) fn format_set_slots(
    values: &[f64],
    widths: &[usize],
    precision: Option<usize>,
) -> Vec<String> {
    format_set_in(
        values,
        |i| widths.get(i).copied().unwrap_or(0),
        precision,
        true,
    )
}

/// The ladder of [`format_set_with`], value `i` in `width_of(i)` columns
fn format_set_in(
    values: &[f64],
    width_of: impl Fn(usize) -> usize,
    precision: Option<usize>,
    lossy: bool,
) -> Vec<String> {
    let lossy_allowed = lossy && precision.is_none();
    let decs: Vec<Option<Dec>> = values.iter().map(|&v| Dec::from_f64(v)).collect();
    // The leading place of the largest value, after rounding off the noise
    // below its significant digits
    let lead_of = |decs: &[Option<Dec>]| {
        decs.iter()
            .flatten()
            .filter(|d| !d.is_zero())
            .map(|d| d.lead)
            .max()
    };
    let noise = lead_of(&decs).map(|lead| lead - SIGNIFICANT + 1);
    let floor = match (precision, noise) {
        (Some(p), Some(n)) => Some((-(p as i32)).max(n)),
        (Some(p), None) => Some(-(p as i32)),
        (None, n) => n,
    };
    let decs: Vec<Option<Dec>> = decs
        .into_iter()
        .map(|d| match (d, floor) {
            (Some(d), Some(f)) => Some(d.round_to(f)),
            (d, _) => d,
        })
        .collect();
    let top = lead_of(&decs);
    let low = decs.iter().flatten().filter_map(Dec::low).min();
    let lossless = |scale: i32| low.map_or(0, |low| (scale - low).max(0) as usize);

    let natural = top.map_or(0, |top| top.div_euclid(3) * 3);
    let mut notations = vec![Notation {
        scale: 0,
        decimals: precision.unwrap_or_else(|| lossless(0)),
    }];
    // Lossless short notations, the natural scale of the largest value first
    let mut scale = natural;
    while scale != 0 {
        notations.push(Notation {
            scale,
            decimals: lossless(scale),
        });
        scale -= 3 * scale.signum();
    }
    if lossy_allowed {
        if let Some(top) = top {
            // Lossy notations, the finest resolution first, then the larger
            // scale. The largest values keep their leading digit: rounding
            // them at the resolution gives what rounding at their leading
            // digit gives (`950` → `1k`, but not `0.5` → `1`). The scale
            // past the natural one takes a carry (`999950` → `1M`).
            let largest: Vec<&Dec> = decs
                .iter()
                .flatten()
                .filter(|d| !d.is_zero() && d.lead == top)
                .collect();
            let keeps_lead = |place: i32| {
                largest
                    .iter()
                    .all(|d| d.round_to(place) == d.round_to(place.min(top)))
            };
            let mut lossy = Vec::new();
            let (from, to) = (natural.min(0), (natural + 3).max(0));
            let mut scale = from;
            while scale <= to {
                // A resolution above the leading digit's next place rounds
                // the largest values to 0 or one unit: never kept
                let coarsest = (scale - top - 1).max(0) as usize;
                for decimals in coarsest..lossless(scale) {
                    if keeps_lead(scale - decimals as i32) {
                        lossy.push(Notation { scale, decimals });
                    }
                }
                scale += 3;
            }
            lossy.sort_by_key(|n| (n.scale - n.decimals as i32, -n.scale));
            notations.extend(lossy);
        }
    }

    let distinct = |labels: &[String]| {
        let mut pairs: Vec<(&Option<Dec>, &String)> = decs.iter().zip(labels).collect();
        pairs.sort_by(|a, b| a.1.cmp(b.1));
        pairs
            .windows(2)
            .all(|w| w[0].1 != w[1].1 || w[0].0 == w[1].0)
    };
    let render = |n: Notation| -> Vec<String> {
        values
            .iter()
            .zip(&decs)
            .map(|(&v, d)| match d {
                // Zero has no unit, and no decimals unless the full form
                // has the caller's precision: `0 2k 4k`, `0 0.5 1.0` (#1703)
                Some(d) if d.is_zero() => {
                    let decimals = if n.scale == 0 { precision } else { None };
                    d.label(0, decimals.unwrap_or(0))
                }
                Some(d) => d.label(n.scale, n.decimals),
                None => non_finite(v),
            })
            .collect()
    };
    let fitting = |labels: &[String]| {
        labels
            .iter()
            .enumerate()
            .filter(|(i, l)| display_width(l) <= width_of(*i))
            .count()
    };

    let mut best: Option<(usize, Vec<String>)> = None;
    for (i, n) in notations.into_iter().enumerate() {
        let labels = render(n);
        // Lossless notations come before the lossy ones, which must keep
        // distinct values apart
        let lossy = precision.is_none() && i > 0 && n.decimals < lossless(n.scale);
        if lossy && !distinct(&labels) {
            continue;
        }
        let count = fitting(&labels);
        if count == labels.len() {
            return labels;
        }
        if best.as_ref().is_none_or(|(c, _)| count > *c) {
            best = Some((count, labels));
        }
    }
    best.map(|(_, labels)| labels)
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, l)| fit_or_ellipsis(l, width_of(i)))
        .collect()
}

/// `value` rounded to `decimals` decimals, half away from zero, without
/// trailing zeros; `-0` prints as `0`. NaN and infinities print as `NaN`,
/// `inf` and `-inf`.
pub(crate) fn round_trimmed(value: f64, decimals: usize) -> String {
    let Some(dec) = Dec::from_f64(value) else {
        return non_finite(value);
    };
    let rounded = dec.round_to(-(decimals as i32));
    let shown = rounded.low().map_or(0, |low| (-low).max(0) as usize);
    rounded.label(0, shown)
}

/// `value` in full to [`SIGNIFICANT`] digits, without the binary noise past
/// them (`0.1 + 0.2` → `0.3`) or trailing zeros; `-0` prints as `0`
pub(crate) fn without_noise(value: f64) -> String {
    fit_number(value, usize::MAX, None)
}

/// A percentage of `ratio` (1.0 = 100%) in `width` columns
///
/// It reads `100%` only when `ratio` is exactly 1 and `0%` only when it is
/// exactly 0: a value that rounds to either is shown one step (one unit of
/// the last decimal) toward its real value (`0.999` → `99%`, `0.001` →
/// `1%`). Without a `precision`, decimals are dropped until it fits; with
/// one, it has exactly that many decimals or is a lone `…`.
pub(crate) fn fit_percent(ratio: f64, width: usize, precision: Option<usize>) -> String {
    let Some(pct) = Dec::from_f64(ratio * 100.0) else {
        return fit_or_ellipsis(non_finite(ratio), width);
    };
    let needed = pct.low().map_or(0, |low| (-low).max(0) as usize);
    let candidates: Vec<usize> = match precision {
        Some(p) => vec![p],
        None => (0..=needed).rev().collect(),
    };
    let hundred = Dec::from_u64(100);
    let forms = candidates.into_iter().map(|decimals| {
        let place = -(decimals as i32);
        let mut rounded = pct.round_to(place);
        let step = Dec::new(false, vec![1], place);
        if ratio != 0.0 && rounded.is_zero() {
            rounded = Dec {
                neg: ratio < 0.0,
                ..step
            };
        } else if ratio != 1.0 && rounded == hundred {
            // One step below or above 100 at this decimal count
            rounded = if ratio < 1.0 {
                Dec::new(false, vec![9; decimals + 2], 1)
            } else {
                let mut digits = vec![1];
                digits.extend(std::iter::repeat_n(0, decimals + 1));
                digits.push(1);
                Dec::new(false, digits, 2)
            };
        }
        format!("{}%", rounded.label(0, decimals))
    });
    fit_first(forms, width)
}

/// `total` whole units shared out by `weights` (largest remainder)
///
/// Each weight gets the whole part of its exact share, and the units left
/// over go to the largest fractional parts (the earlier weight on a tie), so
/// the parts always sum to `total` when any weight is above 0. A weight above
/// 0 never gets 0 units while there are enough units to give each one at
/// least 1: the unit is taken from the part that rounding favored most. A
/// weight that is 0, negative or not finite gets 0, and so does every weight
/// when none is above 0.
pub(crate) fn largest_remainder(weights: &[f64], total: u64) -> Vec<u64> {
    let weight = |w: f64| if w.is_finite() && w > 0.0 { w } else { 0.0 };
    let sum: f64 = weights.iter().map(|&w| weight(w)).sum();
    if sum <= 0.0 || !sum.is_finite() {
        return vec![0; weights.len()];
    }
    let quotas: Vec<f64> = weights
        .iter()
        .map(|&w| weight(w) / sum * total as f64)
        .collect();
    let mut parts: Vec<u64> = quotas.iter().map(|q| q.floor() as u64).collect();
    let given: u64 = parts.iter().sum();
    let mut order: Vec<usize> = (0..quotas.len()).collect();
    // Largest fractional part first; the sort is stable, so ties keep order
    order.sort_by(|&a, &b| {
        let frac = |i: usize| quotas[i] - quotas[i].floor();
        frac(b).total_cmp(&frac(a))
    });
    for &i in order.iter().take(total.saturating_sub(given) as usize) {
        parts[i] += 1;
    }
    let positive = quotas.iter().filter(|&&q| q > 0.0).count() as u64;
    if positive <= total {
        while let Some(empty) = (0..parts.len()).find(|&i| parts[i] == 0 && quotas[i] > 0.0) {
            // The part with the most units above its exact share that can
            // spare one
            let Some(donor) = (0..parts.len()).filter(|&i| parts[i] > 1).max_by(|&a, &b| {
                let over = |i: usize| parts[i] as f64 - quotas[i];
                over(a).total_cmp(&over(b))
            }) else {
                break;
            };
            parts[donor] -= 1;
            parts[empty] = 1;
        }
    }
    parts
}

/// A time (Unix seconds, UTC) in `width` columns, never rounded
///
/// `MM/DD HH:MM:SS` drops its seconds first, then its date (shown once
/// elsewhere, e.g. in the axis title), then becomes a lone `…`. `date` and
/// `seconds` choose the full form; a time past the calendar's range has no
/// date part.
pub(crate) fn fit_time(timestamp: u64, width: usize, date: bool, seconds: bool) -> String {
    let secs = timestamp % 60;
    let mins = (timestamp / 60) % 60;
    let hours = (timestamp / 3600) % 24;
    let day = date
        .then(|| {
            let ts = jiff::Timestamp::from_second(i64::try_from(timestamp).ok()?).ok()?;
            let d = jiff::tz::Offset::UTC.to_datetime(ts).date();
            Some(format!("{:02}/{:02} ", d.month(), d.day()))
        })
        .flatten();
    let hms = format!("{hours:02}:{mins:02}:{secs:02}");
    let hm = format!("{hours:02}:{mins:02}");
    let mut forms = Vec::new();
    if let Some(day) = &day {
        if seconds {
            forms.push(format!("{day}{hms}"));
        }
        forms.push(format!("{day}{hm}"));
    } else if seconds {
        forms.push(hms);
    }
    forms.push(hm);
    fit_first(forms, width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn set(values: &[f64], width: usize) -> Vec<String> {
        format_set(values, width, None)
    }

    // --- largest remainder ---

    #[test]
    fn largest_remainder_sums_to_the_total() {
        assert_eq!(largest_remainder(&[1.0, 1.0, 1.0], 100), vec![34, 33, 33]);
        assert_eq!(largest_remainder(&[2.0, 1.0], 100), vec![67, 33]);
        assert_eq!(largest_remainder(&[1.0], 100), vec![100]);
        assert_eq!(largest_remainder(&[], 100), Vec::<u64>::new());
    }

    #[test]
    fn largest_remainder_gives_every_positive_weight_a_unit() {
        assert_eq!(largest_remainder(&[999.0, 1.0], 100), vec![99, 1]);
        assert_eq!(largest_remainder(&[9999.0, 1.0, 1.0], 100), vec![98, 1, 1]);
        // Not enough units for each: the plain shares
        assert_eq!(largest_remainder(&[100.0, 1.0, 1.0], 1), vec![1, 0, 0]);
    }

    #[test]
    fn largest_remainder_skips_weights_without_a_size() {
        let parts = largest_remainder(&[f64::NAN, 1.0, f64::INFINITY, -2.0, 0.0, 1.0], 100);
        assert_eq!(parts, vec![0, 50, 0, 0, 0, 50]);
        assert_eq!(
            largest_remainder(&[0.0, -1.0, f64::NAN], 100),
            vec![0, 0, 0]
        );
    }

    // --- a set with a slot for each value ---

    #[test]
    fn format_set_slots_fits_each_value_its_own_slot() {
        // Each fits its own slot in full, though not the other's
        assert_eq!(
            format_set_slots(&[12345.0, -12.0], &[5, 3], None),
            ["12345", "-12"]
        );
        // One notation for all: the one the narrowest slot takes
        assert_eq!(
            format_set_slots(&[12345.0, -12.0], &[3, 9], None),
            ["12k", "0k"]
        );
        // A value with no room is nothing at 0 and a lone `…` at 1
        assert_eq!(
            format_set_slots(&[150.0, 150.0, 150.0], &[3, 1, 0], None),
            ["150", "…", ""]
        );
        // A missing slot is no room
        assert_eq!(format_set_slots(&[1.0, 2.0], &[1], None), ["1", ""]);
    }

    // --- one value: the ladder ---

    #[test]
    fn full_form_when_it_fits() {
        assert_eq!(fit_number(155123.0, 6, None), "155123");
        assert_eq!(fit_number(-12.0, 3, None), "-12");
        assert_eq!(fit_number(0.25, 4, None), "0.25");
        // Binary noise is not a digit
        assert_eq!(fit_number(0.1 + 0.2, 10, None), "0.3");
    }

    #[test]
    fn lossless_short_before_lossy() {
        assert_eq!(fit_number(150000.0, 4, None), "150k");
        assert_eq!(fit_number(1_500_000.0, 4, None), "1.5M");
        assert_eq!(fit_number(2e9, 2, None), "2G");
        assert_eq!(fit_number(-3e12, 3, None), "-3T");
        assert_eq!(fit_number(0.00015, 6, None), "150e-6");
    }

    #[test]
    fn lossy_keeps_the_most_precision_that_fits() {
        // `1234.6` keeps a finer digit than `1.235k`
        assert_eq!(fit_number(1234.5678, 6, None), "1234.6");
        assert_eq!(fit_number(1234.5678, 5, None), "1235");
        assert_eq!(fit_number(1_234_567.0, 5, None), "1235k");
        assert_eq!(fit_number(1_234_567.0, 4, None), "1.2M");
        assert_eq!(fit_number(1_234_567.0, 2, None), "1M");
        assert_eq!(fit_number(-1_234_567.0, 3, None), "-1M");
    }

    #[test]
    fn never_partial_digits() {
        // No notation keeps the leading digit in the width: a lone `…`
        assert_eq!(fit_number(155123.0, 3, None), "…");
        assert_eq!(fit_number(-12.0, 2, None), "…");
        assert_eq!(fit_number(0.5, 2, None), "…");
        assert_eq!(fit_number(0.6, 1, None), "…");
        // Rounding at the leading digit is not a cut: 950 to one digit is 1k
        assert_eq!(fit_number(950.0, 2, None), "1k");
        assert_eq!(fit_number(-1_234_567.0, 2, None), "…");
    }

    #[test]
    fn rounding_carries_into_the_next_unit() {
        assert_eq!(fit_number(999_950.0, 4, None), "1.0M");
        assert_eq!(fit_number(999_950.0, 3, None), "1M");
        assert_eq!(fit_number(999.96, 4, None), "1000");
        assert_eq!(fit_number(-999_999.0, 3, None), "-1M");
    }

    #[test]
    fn widths_zero_one_two() {
        assert_eq!(fit_number(5.0, 0, None), "");
        assert_eq!(fit_number(5.0, 1, None), "5");
        assert_eq!(fit_number(55.0, 1, None), "…");
        assert_eq!(fit_number(55.0, 2, None), "55");
        assert_eq!(fit_number(-5.0, 1, None), "…");
        assert_eq!(fit_number(-5.0, 2, None), "-5");
    }

    #[test]
    fn exact_fit_and_one_short() {
        assert_eq!(fit_number(12345.0, 5, None), "12345");
        assert_eq!(fit_number(12345.0, 4, None), "12k");
        assert_eq!(fit_number(12000.0, 3, None), "12k");
    }

    #[test]
    fn negative_zero_prints_as_zero() {
        assert_eq!(fit_number(-0.0, 1, None), "0");
        assert_eq!(fit_number(-0.0, 4, Some(2)), "0.00");
        // A negative that rounds to zero loses its sign, not its digits
        assert_eq!(fit_number(-0.004, 4, Some(2)), "0.00");
    }

    #[test]
    fn non_finite_values() {
        assert_eq!(fit_number(f64::NAN, 3, None), "NaN");
        assert_eq!(fit_number(f64::INFINITY, 3, None), "inf");
        assert_eq!(fit_number(f64::NEG_INFINITY, 4, None), "-inf");
        assert_eq!(fit_number(f64::NEG_INFINITY, 3, None), "…");
        assert_eq!(fit_number(f64::NAN, 0, None), "");
    }

    #[test]
    fn huge_and_tiny_values() {
        assert_eq!(fit_number(1e300, 5, None), "1e300");
        assert_eq!(fit_number(-2.5e20, 8, None), "-250e18");
        assert_eq!(fit_number(f64::MAX, 7, None), "180e306");
        assert_eq!(fit_number(1e-300, 6, None), "1e-300");
        assert_eq!(fit_number(5e-324, 6, None), "5e-324");
        assert_eq!(fit_number(1e-300, 5, None), "…");
    }

    #[test]
    fn precision_disables_the_lossy_step() {
        assert_eq!(fit_number(1.23456, 4, Some(2)), "1.23");
        assert_eq!(fit_number(3.1, 4, Some(2)), "3.10");
        assert_eq!(fit_number(1.23456, 3, Some(2)), "…");
        // Lossless short notation of the rounded value is still allowed
        assert_eq!(fit_number(150000.0, 4, Some(2)), "150k");
        assert_eq!(fit_number(150000.004, 4, Some(2)), "150k");
        assert_eq!(fit_number(150000.01, 9, Some(2)), "150000.01");
        assert_eq!(fit_number(150000.01, 8, Some(2)), "…");
        assert_eq!(fit_number(2.5, 1, Some(0)), "3");
    }

    // --- sets: one notation for an axis or column ---

    #[test]
    fn set_shares_decimals_and_drops_zeros_only_together() {
        assert_eq!(set(&[0.5, 1.25], 8), ["0.50", "1.25"]);
        assert_eq!(set(&[0.0, 0.5, 1.0], 8), ["0", "0.5", "1.0"]);
        assert_eq!(set(&[0.0, 1.0, 2.0], 8), ["0", "1", "2"]);
    }

    #[test]
    fn set_shares_one_unit() {
        assert_eq!(
            set(&[0.0, 500.0, 1000.0, 1500.0], 4),
            ["0", "500", "1000", "1500"]
        );
        assert_eq!(
            set(&[0.0, 250_000.0, 1_000_000.0], 5),
            ["0", "0.25M", "1.00M"]
        );
        assert_eq!(
            set(&[0.0, 250_000.0, 1_000_000.0], 4),
            ["0", "0.3M", "1.0M"]
        );
    }

    #[test]
    fn set_zero_has_no_unit_or_decimals() {
        let axis: Vec<f64> = (0..=6).map(|i| 2000.0 * i as f64).collect();
        assert_eq!(set(&axis, 3), ["0", "2k", "4k", "6k", "8k", "10k", "12k"]);
        assert_eq!(set(&[-2000.0, 0.0, 2000.0], 3), ["-2k", "0", "2k"]);
        assert_eq!(set(&[0.0, 1500.0], 4), ["0", "1500"]);
        assert_eq!(set(&[0.0, 1500.0], 3), ["0", "2k"]);
        assert_eq!(set(&[0.0, 0.25], 4), ["0", "0.25"]);
        assert_eq!(set(&[0.0], 1), ["0"]);
        assert_eq!(set(&[-0.0, 1e6], 2), ["0", "1M"]);
        // The full form keeps the caller's precision, a short one does not
        assert_eq!(format_set(&[0.0, 1.5], 4, Some(2)), ["0.00", "1.50"]);
        assert_eq!(format_set(&[0.0, 12000.0], 3, Some(2)), ["0", "12k"]);
    }

    #[test]
    fn set_ticks_lose_their_noise() {
        // min + step * i
        let ticks: Vec<f64> = (0..=3).map(|i| -0.3 + 0.1 * i as f64).collect();
        assert_eq!(set(&ticks, 8), ["-0.3", "-0.2", "-0.1", "0"]);
    }

    #[test]
    fn set_mixed_signs() {
        assert_eq!(set(&[-1500.0, 0.0, 1500.0], 5), ["-1500", "0", "1500"]);
        assert_eq!(set(&[-1500.0, 0.0, 1500.0], 4), ["-2k", "0", "2k"]);
        assert_eq!(set(&[-0.5, 0.25], 5), ["-0.50", "0.25"]);
        assert_eq!(set(&[-0.5, 0.25], 4), ["-0.5", "0.3"]);
    }

    #[test]
    fn set_lossy_keeps_values_apart() {
        assert_eq!(set(&[1000.0, 1400.0], 4), ["1000", "1400"]);
        // `1k` for both 1000 and 1400 would read as one value
        assert_eq!(set(&[1000.0, 1400.0], 3), ["…", "…"]);
        assert_eq!(set(&[1000.0, 1600.0], 2), ["1k", "2k"]);
    }

    #[test]
    fn set_with_non_finite_and_empty() {
        assert_eq!(set(&[], 5), Vec::<String>::new());
        assert_eq!(set(&[f64::NAN, 1500.0], 4), ["NaN", "1500"]);
        assert_eq!(set(&[f64::NAN, 1500.0], 2), ["…", "2k"]);
        assert_eq!(set(&[0.0, 0.0], 3), ["0", "0"]);
        assert_eq!(format_set(&[0.0], 4, Some(2)), ["0.00"]);
    }

    #[test]
    fn set_with_precision() {
        assert_eq!(format_set(&[0.5, 1.0], 4, Some(2)), ["0.50", "1.00"]);
        assert_eq!(format_set(&[0.5, 1.0], 3, Some(2)), ["…", "…"]);
        assert_eq!(format_set(&[1000.0, 2500.0], 4, Some(1)), ["1.0k", "2.5k"]);
    }

    #[test]
    fn set_without_lossy_keeps_every_digit() {
        // An axis tries the lossless notations before thinning its labels
        assert_eq!(format_set_with(&[150_000.0], 4, None, false), ["150k"]);
        assert_eq!(format_set_with(&[1234.5678], 5, None, false), ["…"]);
        assert_eq!(format_set_with(&[1234.5678], 5, None, true), ["1235"]);
        // A precision is never lossy
        assert_eq!(format_set_with(&[1.25], 3, Some(2), true), ["…"]);
    }

    #[test]
    fn set_falls_back_to_the_notation_that_fits_most() {
        assert_eq!(set(&[1.0, 123_456_789.0], 3), ["1", "…"]);
        assert_eq!(
            set(&[0.0, 500.0, 1000.0, 1500.0], 3),
            ["0", "500", "…", "…"]
        );
    }

    // --- other kinds ---

    #[test]
    fn digits_of_gutters() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(9), 1);
        assert_eq!(digits(10), 2);
        assert_eq!(digits(999), 3);
        assert_eq!(digits(1000), 4);
        assert_eq!(digits(u64::MAX), 20);
    }

    #[test]
    fn exact_numbers_are_never_shortened() {
        assert_eq!(fit_exact(12345, 5), "12345");
        assert_eq!(fit_exact(12345, 4), "…");
        assert_eq!(fit_exact("12/30", 5), "12/30");
        assert_eq!(fit_exact(-7, 1), "…");
        assert_eq!(fit_exact(7, 0), "");
    }

    #[test]
    fn percent_is_exact_only_at_the_ends() {
        assert_eq!(fit_percent(1.0, 4, None), "100%");
        assert_eq!(fit_percent(0.0, 4, None), "0%");
        assert_eq!(fit_percent(0.999, 3, None), "99%");
        assert_eq!(fit_percent(0.999, 5, None), "99.9%");
        assert_eq!(fit_percent(0.99999, 5, None), "99.9%");
        assert_eq!(fit_percent(0.00001, 3, None), "1%");
        assert_eq!(fit_percent(0.00001, 4, Some(1)), "0.1%");
        assert_eq!(fit_percent(-0.00001, 3, None), "-1%");
        assert_eq!(fit_percent(1.000001, 4, None), "101%");
        assert_eq!(fit_percent(0.9999, 6, Some(2)), "99.99%");
        assert_eq!(fit_percent(0.99999, 6, Some(2)), "99.99%");
        assert_eq!(fit_percent(0.99999, 7, Some(3)), "99.999%");
        assert_eq!(fit_percent(0.5, 3, None), "50%");
        assert_eq!(fit_percent(0.07, 2, None), "7%");
        assert_eq!(fit_percent(0.333, 3, None), "33%");
        assert_eq!(fit_percent(0.333, 2, None), "…");
        assert_eq!(fit_percent(0.333, 0, None), "");
        assert_eq!(fit_percent(f64::NAN, 3, None), "NaN");
        assert_eq!(fit_percent(-0.0, 2, None), "0%");
    }

    #[test]
    fn time_drops_seconds_then_date() {
        // 2026-11-30 13:45:07 UTC
        let t = 1_796_046_307;
        assert_eq!(fit_time(t, 14, true, true), "11/30 13:45:07");
        assert_eq!(fit_time(t, 13, true, true), "11/30 13:45");
        assert_eq!(fit_time(t, 11, true, true), "11/30 13:45");
        assert_eq!(fit_time(t, 10, true, true), "13:45");
        assert_eq!(fit_time(t, 5, true, true), "13:45");
        assert_eq!(fit_time(t, 4, true, true), "…");
        assert_eq!(fit_time(t, 0, true, true), "");
        assert_eq!(fit_time(t, 8, false, true), "13:45:07");
        assert_eq!(fit_time(t, 7, false, true), "13:45");
        assert_eq!(fit_time(t, 20, true, false), "11/30 13:45");
        assert_eq!(fit_time(t, 20, false, false), "13:45");
        // Never rounded: 13:45:59 is not 13:46
        assert_eq!(fit_time(t + 52, 5, false, true), "13:45");
        // Past the calendar: no date part
        assert_eq!(fit_time(u64::MAX, 20, true, true), "07:00:15");
    }

    #[test]
    fn without_noise_keeps_every_real_digit() {
        assert_eq!(without_noise(0.1 + 0.2), "0.3");
        assert_eq!(without_noise(1.0 - 0.9), "0.1");
        assert_eq!(without_noise(1.05), "1.05");
        assert_eq!(without_noise(-0.05), "-0.05");
        assert_eq!(without_noise(1234.5678), "1234.5678");
        assert_eq!(without_noise(2.0), "2");
        assert_eq!(without_noise(-0.0), "0");
        assert_eq!(without_noise(1e20), "100000000000000000000");
        assert_eq!(without_noise(f64::NAN), "NaN");
    }

    #[test]
    fn round_trimmed_drops_noise_and_zeros() {
        assert_eq!(round_trimmed(0.1 + 0.2, 2), "0.3");
        assert_eq!(round_trimmed(2.0, 1), "2");
        assert_eq!(round_trimmed(2.25, 1), "2.3");
        assert_eq!(round_trimmed(-0.001, 2), "0");
        assert_eq!(round_trimmed(1500.4, 0), "1500");
        assert_eq!(round_trimmed(f64::NAN, 2), "NaN");
    }

    // --- properties ---

    /// The value a label reads as
    fn parse_label(label: &str) -> f64 {
        let (num, scale) = match label.char_indices().find(|(_, c)| "kMGTe".contains(*c)) {
            Some((i, 'e')) => (&label[..i], label[i + 1..].parse::<i32>().unwrap()),
            Some((i, c)) => (&label[..i], 3 * (1 + "kMGT".find(c).unwrap() as i32)),
            None => (label, 0),
        };
        format!("{num}e{scale}").parse::<f64>().unwrap()
    }

    proptest! {
        #[test]
        fn fit_number_fits_and_reads_as_the_value(
            value in prop_oneof![any::<f64>(), -1e7..1e7f64, -1.0..1.0f64],
            width in 0usize..12,
        ) {
            let label = fit_number(value, width, None);
            prop_assert!(display_width(&label) <= width, "{label:?} wider than {width}");
            if !value.is_finite() || label.is_empty() || label == ELLIPSIS {
                return Ok(());
            }
            let read = parse_label(&label);
            // The leading digit is kept: off by at most half of it
            prop_assert!((read - value).abs() <= value.abs() * 0.5 + 1e-300, "{value} as {label}");
            prop_assert!(read == 0.0 || (read < 0.0) == (value < 0.0), "{value} as {label}");
        }

        #[test]
        fn wide_slots_are_lossless(value in prop_oneof![any::<f64>(), -1e7..1e7f64]) {
            prop_assume!(value.is_finite());
            let label = fit_number(value, 40, None);
            let read = parse_label(&label);
            prop_assert!((read - value).abs() <= value.abs() * 1e-13, "{value} as {label}");
        }

        #[test]
        fn sets_fit_and_share_one_notation(
            values in prop::collection::vec(-1e6..1e6f64, 1..6),
            width in 1usize..10,
        ) {
            let labels = format_set(&values, width, None);
            prop_assert_eq!(labels.len(), values.len());
            let shown: Vec<&String> = labels.iter().filter(|l| l.as_str() != ELLIPSIS).collect();
            for l in &shown {
                prop_assert!(display_width(l) <= width);
            }
            let suffix = |l: &str| l.trim_start_matches(|c: char| c == '-' || c == '.' || c.is_ascii_digit()).to_string();
            let decimals = |l: &str| l.split_once('.').map_or(0, |(_, f)| f.chars().take_while(char::is_ascii_digit).count());
            if let Some(first) = shown.first() {
                for l in &shown {
                    prop_assert_eq!(suffix(l), suffix(first));
                    prop_assert_eq!(decimals(l), decimals(first));
                }
            }
        }

        #[test]
        fn percent_ends_are_exact(ratio in 0.0..=1.0f64, width in 2usize..9) {
            let label = fit_percent(ratio, width, None);
            prop_assert!(display_width(&label) <= width);
            if label == "100%" { prop_assert_eq!(ratio, 1.0); }
            if label == "0%" { prop_assert_eq!(ratio, 0.0); }
        }
    }
}
