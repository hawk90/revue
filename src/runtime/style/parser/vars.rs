//! CSS custom property (`var()`) substitution

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// How deep a variable may refer to other variables before it is treated as
/// a cycle.
const MAX_VAR_DEPTH: usize = 16;

/// How much work one value's substitution may do: every `var()` resolved costs
/// its raw value's length plus one, and every substituted byte costs one.
///
/// The depth limit alone does not bound it. A variable that refers to another
/// several times - `--a: var(--b) var(--b) var(--b) var(--b)`, sixteen levels
/// down - expands to 4^16 copies, which never finishes. A value that runs out
/// is left as written, like a cycle.
const MAX_VAR_WORK: usize = 1 << 20;

/// The substitution ran out of [`MAX_VAR_WORK`].
struct Exhausted;

/// One value's substitution: the variables, what each has resolved to so
/// far, and the ones being resolved now, outermost first. A variable is
/// resolved once and reused, as CSS computes a custom property's value once
/// with its `var()`s substituted. Without this, every reference expanded its
/// variable again, and a cycle with two references per step did 2^16
/// resolutions before the depth limit stopped it, in every declaration
/// (found by fuzzing, #1158).
///
/// A variable is invalid - its `var()`s take their fallbacks - when it is
/// part of a cycle (fallbacks count: they are references too), or when its
/// value uses an invalid variable with no fallback (CSS Variables 1,
/// sections 2.3 and 3; #1985).
struct Resolver<'v> {
    vars: &'v HashMap<String, String>,
    resolved: HashMap<&'v str, Option<String>>,
    resolving: Vec<&'v str>,
    in_cycle: HashSet<&'v str>,
    budget: usize,
}

/// Replace every `var(--name)` / `var(--name, fallback)` in `value`.
///
/// Wherever it appears, not only as the whole value, so `border: rounded
/// var(--accent)` and `margin: var(--y) var(--x)` reach their shorthand
/// parsers as plain tokens. A variable's own value and a fallback may use
/// `var()` in turn. A value with a reference that resolves to nothing - an
/// invalid variable with no fallback, or no valid fallback - is left as
/// written, so it fails to parse and the declaration does nothing, as it
/// always has. So is a whole value whose expansion grows past
/// [`MAX_VAR_WORK`].
pub(super) fn substitute_vars<'v>(value: &'v str, vars: &HashMap<String, String>) -> Cow<'v, str> {
    if find_var(value).is_some() {
        let mut resolver = Resolver {
            vars,
            resolved: HashMap::new(),
            resolving: Vec::new(),
            in_cycle: HashSet::new(),
            budget: MAX_VAR_WORK,
        };
        match resolver.substitute(value, 0) {
            Ok(Some(substituted)) => Cow::Owned(substituted),
            Ok(None) | Err(Exhausted) => Cow::Borrowed(value),
        }
    } else {
        Cow::Borrowed(value)
    }
}

/// Take `cost` from `budget`, or fail if it is not there.
fn spend(budget: &mut usize, cost: usize) -> Result<(), Exhausted> {
    *budget = budget.checked_sub(cost).ok_or(Exhausted)?;
    Ok(())
}

impl<'v> Resolver<'v> {
    /// `value` with every `var()` substituted; `None` when one of them
    /// resolves to nothing
    fn substitute(&mut self, value: &str, depth: usize) -> Result<Option<String>, Exhausted> {
        let mut out = String::with_capacity(value.len());
        let mut rest = value;
        while let Some(start) = find_var(rest) {
            out.push_str(&rest[..start]);
            let args = &rest[start + "var(".len()..];
            let Some(close) = top_level(args, ')') else {
                // Unbalanced: nothing to substitute.
                out.push_str(&rest[start..]);
                return Ok(Some(out));
            };
            let Some(resolved) = self.resolve_var(&args[..close], depth)? else {
                return Ok(None);
            };
            spend(&mut self.budget, resolved.len())?;
            out.push_str(&resolved);
            rest = &args[close + 1..];
        }
        out.push_str(rest);
        Ok(Some(out))
    }

    /// The value of one `var()` reference, given what is inside its
    /// parentheses: the variable's resolved value, else the fallback's
    fn resolve_var(&mut self, args: &str, depth: usize) -> Result<Option<String>, Exhausted> {
        if depth >= MAX_VAR_DEPTH {
            return Ok(None);
        }
        let (name, fallback) = match top_level(args, ',') {
            Some(comma) => (&args[..comma], Some(args[comma + 1..].trim())),
            None => (args, None),
        };
        if let Some(resolved) = self.variable(name.trim(), depth)? {
            return Ok(Some(resolved));
        }
        match fallback {
            Some(fallback) => {
                spend(&mut self.budget, fallback.len() + 1)?;
                self.substitute(fallback, depth + 1)
            }
            None => Ok(None),
        }
    }

    /// Variable `name` with its own `var()`s substituted, worked out once:
    /// `None` when it is not defined or is invalid
    fn variable(&mut self, name: &str, depth: usize) -> Result<Option<String>, Exhausted> {
        let Some((key, raw)) = self.vars.get_key_value(name) else {
            return Ok(None);
        };
        let key = key.as_str();
        if let Some(resolved) = self.resolved.get(key) {
            return Ok(resolved.clone());
        }
        if let Some(at) = self.resolving.iter().position(|&open| open == key) {
            // It refers back to itself: every variable from it down to here
            // is part of the cycle
            self.in_cycle.extend(&self.resolving[at..]);
            return Ok(None);
        }
        self.resolving.push(key);
        spend(&mut self.budget, raw.len() + 1)?;
        let resolved = self.substitute(raw, depth + 1)?;
        self.resolving.pop();
        let resolved = resolved.filter(|_| !self.in_cycle.contains(key));
        self.resolved.insert(key, resolved.clone());
        Ok(resolved)
    }
}

/// Byte index of the first `var(` in `s`, in any ASCII case: function
/// names are case-insensitive, as in CSS (#1990)
fn find_var(s: &str) -> Option<usize> {
    s.as_bytes()
        .windows("var(".len())
        .position(|window| window.eq_ignore_ascii_case(b"var("))
}

/// Byte index of the first `target` in `s` outside any parentheses `s`
/// opens itself.
fn top_level(s: &str, target: char) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            _ if c == target && depth == 0 => return Some(i),
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn substitutes_nested_references() {
        let vars = vars(&[("--a", "var(--b) 2"), ("--b", "1")]);
        assert_eq!(substitute_vars("var(--a) 3", &vars), "1 2 3");
    }

    /// Four references per level, sixteen levels deep: 4^16 copies. The
    /// expansion must give up - leaving the value as written - not run forever.
    #[test]
    fn an_exponential_expansion_is_left_as_written() {
        let mut pairs: Vec<(String, String)> = (0..16)
            .map(|i| {
                let next = format!("var(--v{})", i + 1);
                (format!("--v{i}"), [next.as_str(); 4].join(" "))
            })
            .collect();
        pairs.push(("--v16".into(), "x".into()));
        let vars: HashMap<String, String> = pairs.into_iter().collect();

        let start = std::time::Instant::now();
        assert_eq!(substitute_vars("var(--v0)", &vars), "var(--v0)");
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
    }

    /// A cycle with two references at each step went 16 levels down every
    /// path, 2^16 resolutions for each declaration that used it (found by
    /// fuzzing): each variable is now resolved once, and the cycle is seen
    /// at once and left as written
    #[test]
    fn a_cycle_with_repeated_references_is_resolved_once() {
        let vars = vars(&[("--a", "var(--b) var(--b)"), ("--b", "var(--a) var(--a)")]);
        let start = std::time::Instant::now();
        for _ in 0..200 {
            assert!(substitute_vars("var(--a)", &vars).contains("var(--a)"));
        }
        assert!(start.elapsed() < std::time::Duration::from_millis(200));
        // A variable used twice resolves to the same text both times
        let vars = self::vars(&[("--x", "var(--y) var(--y)"), ("--y", "1")]);
        assert_eq!(substitute_vars("var(--x)", &vars), "1 1");
    }

    /// The same, with every leaf empty: no bytes are produced, so only
    /// counting the references themselves bounds it.
    #[test]
    fn an_exponential_expansion_to_nothing_is_bounded_too() {
        let mut pairs: Vec<(String, String)> = (0..16)
            .map(|i| {
                let next = format!("var(--v{})", i + 1);
                (format!("--v{i}"), [next.as_str(); 4].concat())
            })
            .collect();
        pairs.push(("--v16".into(), String::new()));
        let vars: HashMap<String, String> = pairs.into_iter().collect();

        let start = std::time::Instant::now();
        assert_eq!(substitute_vars("var(--v0)", &vars), "var(--v0)");
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
    }
}
