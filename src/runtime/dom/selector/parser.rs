//! CSS selector parser

use super::types::{
    AttributeOp, AttributeSelector, Combinator, NthExpr, PseudoClass, Selector, SelectorParseError,
    SelectorPart,
};

/// Maximum allowed length for CSS identifiers to prevent DoS attacks
pub(super) const MAX_IDENTIFIER_LENGTH: usize = 256;

/// A character a type, class, id or attribute name (or an unquoted attribute
/// value) can hold
pub(super) fn is_name_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '-' || ch == '_'
}

/// Parse a single selector. A selector list (`A, B`) is an error: parse
/// it with [`parse_selectors`].
pub fn parse_selector(input: &str) -> Result<Selector, SelectorParseError> {
    let mut parser = SelectorParser::new(input);
    let selector = parser.parse_selector()?;
    parser.skip_whitespace();
    if parser.peek() == Some(',') {
        return Err(parser.error("A selector list; parse it with parse_selectors"));
    }
    Ok(selector)
}

/// Parse comma-separated selectors
pub fn parse_selectors(input: &str) -> Result<Vec<Selector>, SelectorParseError> {
    let mut selectors = Vec::new();

    for part in split_selector_list(input) {
        let trimmed = part.trim();
        if !trimmed.is_empty() {
            selectors.push(parse_selector(trimmed)?);
        }
    }

    Ok(selectors)
}

/// Split a selector list on its top-level commas: not those inside
/// brackets, parentheses or quotes (`[title="a,b"]`)
fn split_selector_list(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut quote = None;
    let mut start = 0;
    for (i, ch) in input.char_indices() {
        match (quote, ch) {
            (Some(q), _) if ch == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(ch),
            (None, '[' | '(') => depth += 1,
            (None, ']' | ')') => depth = depth.saturating_sub(1),
            (None, ',') if depth == 0 => {
                parts.push(&input[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&input[start..]);
    parts
}

struct SelectorParser<'a> {
    _input: &'a str,
    chars: Vec<char>,
    pos: usize,
}

impl<'a> SelectorParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            _input: input,
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn parse_identifier(&mut self) -> Result<String, SelectorParseError> {
        let mut ident = String::new();
        while let Some(ch) = self.peek() {
            if is_name_char(ch) {
                ident.push(ch);
                self.advance();

                // Prevent DoS via excessively long identifiers
                if ident.len() > MAX_IDENTIFIER_LENGTH {
                    return Err(self.error(format!(
                        "Identifier exceeds maximum length of {}",
                        MAX_IDENTIFIER_LENGTH
                    )));
                }
            } else {
                break;
            }
        }
        Ok(ident)
    }

    /// An error at the current position
    fn error(&self, message: impl Into<String>) -> SelectorParseError {
        SelectorParseError {
            message: message.into(),
            position: self.pos,
        }
    }

    /// The name after a `#` or `.`; `missing` is the error when there is none
    fn parse_name_after(&mut self, missing: &str) -> Result<String, SelectorParseError> {
        self.advance();
        let name = self.parse_identifier()?;
        if name.is_empty() {
            return Err(self.error(missing));
        }
        Ok(name)
    }

    fn parse_selector(&mut self) -> Result<Selector, SelectorParseError> {
        let mut parts = Vec::new();

        loop {
            self.skip_whitespace();

            if self.peek().is_none() {
                break;
            }

            // Parse combinator if not first part
            let combinator = if !parts.is_empty() {
                self.parse_combinator()
            } else {
                None
            };

            self.skip_whitespace();

            // Parse selector part
            let part = self.parse_selector_part()?;

            if part.is_empty() && combinator.is_some() {
                return Err(self.error("Expected selector after combinator"));
            }

            if part.is_empty() {
                // Nothing a selector can hold starts here: anything but the
                // end or a list's comma makes the whole selector invalid, as
                // in CSS, instead of matching as the part before it
                // (`Text<'_>`, `Dock<'_>.a`; #1637)
                if let Some(ch) = self.peek().filter(|&ch| ch != ',') {
                    return Err(self.error(format!("Unexpected '{ch}' in selector")));
                }
                break;
            }

            // Join it to the part before; whitespace alone is a descendant
            if let Some((_, prev)) = parts.last_mut() {
                *prev = Some(combinator.unwrap_or(Combinator::Descendant));
            }

            parts.push((part, None));
        }

        Ok(Selector { parts })
    }

    fn parse_combinator(&mut self) -> Option<Combinator> {
        self.skip_whitespace();
        match self.peek() {
            Some('>') => {
                self.advance();
                Some(Combinator::Child)
            }
            Some('+') => {
                self.advance();
                Some(Combinator::AdjacentSibling)
            }
            Some('~') => {
                self.advance();
                Some(Combinator::GeneralSibling)
            }
            _ => None,
        }
    }

    fn parse_selector_part(&mut self) -> Result<SelectorPart, SelectorParseError> {
        let mut part = SelectorPart::new();

        loop {
            match self.peek() {
                // `*` or a type name starts a compound selector; after anything
                // else it is invalid, as in CSS (`.a*`, `[a]Button`, `*Button`)
                Some('*') => {
                    if !part.is_empty() {
                        return Err(self.error("'*' must start a compound selector"));
                    }
                    self.advance();
                    part.universal = true;
                }
                Some('#') => part.id = Some(self.parse_name_after("Expected ID after #")?),
                Some('.') => part
                    .classes
                    .push(self.parse_name_after("Expected class name after .")?),
                Some(':') => {
                    self.advance();
                    let pseudo = self.parse_pseudo_class()?;
                    part.pseudo_classes.push(pseudo);
                }
                Some('[') => {
                    self.advance();
                    let attr = self.parse_attribute_selector()?;
                    part.attributes.push(attr);
                }
                Some(ch) if ch.is_alphanumeric() || ch == '_' => {
                    if !part.is_empty() {
                        return Err(self.error("A type name must start a compound selector"));
                    }
                    let elem = self.parse_identifier()?;
                    part.element = Some(elem);
                }
                _ => break,
            }
        }

        Ok(part)
    }

    fn parse_pseudo_class(&mut self) -> Result<PseudoClass, SelectorParseError> {
        let name = self.parse_identifier()?;

        let pseudo = match name.to_lowercase().as_str() {
            "focus" => PseudoClass::Focus,
            "hover" => PseudoClass::Hover,
            "active" => PseudoClass::Active,
            "disabled" => PseudoClass::Disabled,
            "enabled" => PseudoClass::Enabled,
            "checked" => PseudoClass::Checked,
            "selected" => PseudoClass::Selected,
            "empty" => PseudoClass::Empty,
            "first-child" => PseudoClass::FirstChild,
            "last-child" => PseudoClass::LastChild,
            "only-child" => PseudoClass::OnlyChild,
            "nth-child" => {
                let n = self.parse_nth_argument()?;
                PseudoClass::NthChild(n)
            }
            "nth-last-child" => {
                let n = self.parse_nth_argument()?;
                PseudoClass::NthLastChild(n)
            }
            "not" => PseudoClass::Not(Box::new(self.parse_not_argument()?)),
            _ => {
                return Err(self.error(format!("Unknown pseudo-class: {}", name)));
            }
        };

        Ok(pseudo)
    }

    /// The `(:pseudo)` after `:not`: one pseudo-class for now
    fn parse_not_argument(&mut self) -> Result<PseudoClass, SelectorParseError> {
        if self.peek() != Some('(') {
            return Err(self.error("Expected ( after :not"));
        }
        self.advance();
        self.skip_whitespace();
        if self.peek() != Some(':') {
            return Err(self.error("Expected pseudo-class in :not()"));
        }
        self.advance();
        let inner = self.parse_pseudo_class()?;
        self.skip_whitespace();
        // Unclosed, the selector is invalid (#1645)
        if self.peek() != Some(')') {
            return Err(self.error("Expected ) to close :not("));
        }
        self.advance();
        Ok(inner)
    }

    fn parse_nth_argument(&mut self) -> Result<NthExpr, SelectorParseError> {
        if self.peek() != Some('(') {
            return Err(self.error("Expected ( for nth argument"));
        }
        self.advance();
        self.skip_whitespace();

        // Collect the content between parentheses
        let start = self.pos;
        let mut depth = 1;
        while let Some(ch) = self.peek() {
            if ch == ')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            } else if ch == '(' {
                depth += 1;
            }
            self.advance();
        }
        let content: String = self.chars[start..self.pos].iter().collect();
        let content = content.trim();

        if self.peek() != Some(')') {
            return Err(self.error("Expected ) to close the nth argument"));
        }
        self.advance();

        Self::parse_nth_expr(content).map_err(|msg| SelectorParseError {
            message: msg,
            position: start,
        })
    }

    /// Parse An+B expression from a string
    fn parse_nth_expr(input: &str) -> Result<NthExpr, String> {
        let s = input.trim().to_lowercase();

        // Keywords
        if s == "odd" {
            return Ok(NthExpr::new(2, 1));
        }
        if s == "even" {
            return Ok(NthExpr::new(2, 0));
        }

        // Find 'n' to split A and B
        if let Some(n_pos) = s.find('n') {
            // Parse A (before 'n')
            let a_str = &s[..n_pos];
            let a = match a_str {
                "" | "+" => 1,
                "-" => -1,
                _ => a_str
                    .parse::<i32>()
                    .map_err(|_| format!("Invalid An+B expression: {}", input))?,
            };

            // Parse B (after 'n'): a sign has to separate it from the n
            // term, so `2n1` and `n2` are not An+B
            let b_str = s[n_pos + 1..].trim();
            let b = if b_str.is_empty() {
                0
            } else if !b_str.starts_with(['+', '-']) {
                return Err(format!("Invalid An+B expression: {}", input));
            } else {
                b_str
                    .replace(' ', "")
                    .parse::<i32>()
                    .map_err(|_| format!("Invalid An+B expression: {}", input))?
            };

            Ok(NthExpr::new(a, b))
        } else {
            // Plain number: 0n+B
            let b = s
                .parse::<i32>()
                .map_err(|_| format!("Invalid nth argument: {}", input))?;
            Ok(NthExpr::new(0, b))
        }
    }

    fn parse_attribute_selector(&mut self) -> Result<AttributeSelector, SelectorParseError> {
        self.skip_whitespace();
        let name = self.parse_identifier()?;

        if name.is_empty() {
            return Err(self.error("Expected attribute name"));
        }

        self.skip_whitespace();

        let (op, value) = if matches!(self.peek(), Some(']') | None) {
            (AttributeOp::Exists, None)
        } else {
            let op = self.parse_attribute_op()?;
            self.skip_whitespace();
            let value = self.parse_attribute_value()?;
            (op, Some(value))
        };

        self.skip_whitespace();

        // Check for case insensitive flag
        let case_insensitive = if self.peek() == Some('i') || self.peek() == Some('I') {
            self.advance();
            self.skip_whitespace();
            true
        } else {
            false
        };

        if self.peek() != Some(']') {
            return Err(self.error("Expected ] to close the attribute selector"));
        }
        self.advance();

        Ok(AttributeSelector {
            name,
            op,
            value,
            case_insensitive,
        })
    }

    fn parse_attribute_op(&mut self) -> Result<AttributeOp, SelectorParseError> {
        let op = match self.peek() {
            Some('=') => {
                self.advance();
                return Ok(AttributeOp::Equals);
            }
            Some('~') => AttributeOp::ContainsWord,
            Some('|') => AttributeOp::StartsWithWord,
            Some('^') => AttributeOp::StartsWith,
            Some('$') => AttributeOp::EndsWith,
            Some('*') => AttributeOp::Contains,
            _ => return Err(self.error("Expected attribute operator")),
        };
        // Every other operator is its character and `=`
        let prefix = self.advance().unwrap_or_default();
        if self.peek() != Some('=') {
            return Err(self.error(format!("Expected = after {prefix}")));
        }
        self.advance();
        Ok(op)
    }

    /// A quoted string, or unquoted the same characters a class or id name
    /// takes; anything else needs quotes (`[title="a,b"]`)
    fn parse_attribute_value(&mut self) -> Result<String, SelectorParseError> {
        let Some(quote) = self.peek().filter(|&c| c == '"' || c == '\'') else {
            let value = self.parse_identifier()?;
            if value.is_empty() {
                return Err(self.error("Expected attribute value"));
            }
            return Ok(value);
        };
        self.advance();

        let mut value = String::new();
        while let Some(ch) = self.advance() {
            if ch == quote {
                return Ok(value);
            }
            value.push(ch);
        }
        Err(self.error("Unclosed quote in attribute value"))
    }
}
