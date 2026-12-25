//! CSS selector types

use std::fmt;

/// An+B expression for :nth-child() and :nth-last-child()
///
/// Represents the CSS An+B microsyntax:
/// - `odd` = 2n+1
/// - `even` = 2n
/// - `3` = 0n+3 (specific index)
/// - `2n+1` = every odd element
/// - `-n+3` = first 3 elements
/// - `3n` = every 3rd element
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NthExpr {
    /// The `A` coefficient (step size)
    pub a: i32,
    /// The `B` offset
    pub b: i32,
}

impl NthExpr {
    /// Create a new An+B expression
    pub fn new(a: i32, b: i32) -> Self {
        Self { a, b }
    }

    /// Check if a 1-based index matches this expression
    pub fn matches(&self, index: usize) -> bool {
        let index = index as i32;
        if self.a == 0 {
            return index == self.b;
        }
        // Solve: An + B = index => n = (index - B) / A
        let diff = index - self.b;
        // n must be a non-negative integer
        if diff == 0 {
            return true;
        }
        if (diff > 0) != (self.a > 0) {
            return false;
        }
        diff % self.a == 0
    }
}

impl fmt::Display for NthExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.a, self.b) {
            (0, b) => write!(f, "{}", b),
            (2, 1) => write!(f, "odd"),
            (2, 0) => write!(f, "even"),
            (1, 0) => write!(f, "n"),
            (-1, 0) => write!(f, "-n"),
            (a, 0) => write!(f, "{}n", a),
            (1, b) if b > 0 => write!(f, "n+{}", b),
            (1, b) => write!(f, "n{}", b),
            (-1, b) if b > 0 => write!(f, "-n+{}", b),
            (-1, b) => write!(f, "-n{}", b),
            (a, b) if b > 0 => write!(f, "{}n+{}", a, b),
            (a, b) => write!(f, "{}n{}", a, b),
        }
    }
}

/// Pseudo-class types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PseudoClass {
    /// :focus - has keyboard focus
    Focus,
    /// :hover - mouse hovering
    Hover,
    /// :active - being activated/pressed; never matches, as nothing sets the state
    Active,
    /// :disabled - disabled state
    Disabled,
    /// :enabled - not disabled
    Enabled,
    /// :checked - checkbox/radio checked
    Checked,
    /// :selected - selected item
    Selected,
    /// :empty - no children; never matches, as nothing sets the state
    Empty,
    /// :first-child
    FirstChild,
    /// :last-child
    LastChild,
    /// :only-child
    OnlyChild,
    /// :nth-child(An+B)
    NthChild(NthExpr),
    /// :nth-last-child(An+B)
    NthLastChild(NthExpr),
    /// :not(pseudo-class) - takes one pseudo-class
    Not(Box<PseudoClass>),
}

impl fmt::Display for PseudoClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PseudoClass::Focus => write!(f, ":focus"),
            PseudoClass::Hover => write!(f, ":hover"),
            PseudoClass::Active => write!(f, ":active"),
            PseudoClass::Disabled => write!(f, ":disabled"),
            PseudoClass::Enabled => write!(f, ":enabled"),
            PseudoClass::Checked => write!(f, ":checked"),
            PseudoClass::Selected => write!(f, ":selected"),
            PseudoClass::Empty => write!(f, ":empty"),
            PseudoClass::FirstChild => write!(f, ":first-child"),
            PseudoClass::LastChild => write!(f, ":last-child"),
            PseudoClass::OnlyChild => write!(f, ":only-child"),
            PseudoClass::NthChild(expr) => write!(f, ":nth-child({})", expr),
            PseudoClass::NthLastChild(expr) => write!(f, ":nth-last-child({})", expr),
            PseudoClass::Not(inner) => write!(f, ":not({})", inner),
        }
    }
}

/// Attribute selector operator
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeOp {
    /// `[attr]` - has attribute
    Exists,
    /// `[attr=value]` - exact match
    Equals,
    /// `[attr~=value]` - contains word
    ContainsWord,
    /// `[attr|=value]` - starts with word
    StartsWithWord,
    /// `[attr^=value]` - starts with
    StartsWith,
    /// `[attr$=value]` - ends with
    EndsWith,
    /// `[attr*=value]` - contains
    Contains,
}

/// Attribute selector
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeSelector {
    /// Attribute name
    pub name: String,
    /// Operator ([`AttributeOp::Exists`] for an existence check)
    pub op: AttributeOp,
    /// Value to match (None for existence check)
    pub value: Option<String>,
    /// Case insensitive flag [attr=value i]
    pub case_insensitive: bool,
}

impl fmt::Display for AttributeOp {
    /// The operator as CSS writes it; `Exists` has none
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AttributeOp::Exists => "",
            AttributeOp::Equals => "=",
            AttributeOp::ContainsWord => "~=",
            AttributeOp::StartsWithWord => "|=",
            AttributeOp::StartsWith => "^=",
            AttributeOp::EndsWith => "$=",
            AttributeOp::Contains => "*=",
        })
    }
}

impl fmt::Display for AttributeSelector {
    /// CSS syntax that parses back to the same selector: `[name]`,
    /// `[name=value]`, `[name^="two words"]`, `[name=value i]`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}", self.name)?;
        if let (false, Some(value)) = (self.op == AttributeOp::Exists, &self.value) {
            write!(f, "{}", self.op)?;
            // Unquoted only when it parses back as a bare value
            let bare = !value.is_empty()
                && value.len() <= super::parser::MAX_IDENTIFIER_LENGTH
                && value.chars().all(super::parser::is_name_char);
            if bare {
                f.write_str(value)?;
            } else if !value.contains('"') {
                write!(f, "\"{}\"", value)?;
            } else {
                write!(f, "'{}'", value)?;
            }
            if self.case_insensitive {
                f.write_str(" i")?;
            }
        }
        f.write_str("]")
    }
}

/// A single selector part (between combinators)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectorPart {
    /// Type/element name (None = any type)
    pub element: Option<String>,
    /// ID selector
    pub id: Option<String>,
    /// Class selectors
    pub classes: Vec<String>,
    /// Attribute selectors
    pub attributes: Vec<AttributeSelector>,
    /// Pseudo-classes
    pub pseudo_classes: Vec<PseudoClass>,
    /// Universal selector (*)
    pub universal: bool,
}

impl SelectorPart {
    /// Create a new empty selector part
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a type selector
    pub fn element(name: impl Into<String>) -> Self {
        Self {
            element: Some(name.into()),
            ..Default::default()
        }
    }

    /// Create a universal selector
    pub fn universal() -> Self {
        Self {
            universal: true,
            ..Default::default()
        }
    }

    /// Create an ID selector
    pub fn id(id: impl Into<String>) -> Self {
        Self {
            id: Some(id.into()),
            ..Default::default()
        }
    }

    /// Create a class selector
    pub fn class(class: impl Into<String>) -> Self {
        Self {
            classes: vec![class.into()],
            ..Default::default()
        }
    }

    /// Add an ID
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Add a class
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.classes.push(class.into());
        self
    }

    /// Add a pseudo-class
    pub fn with_pseudo(mut self, pseudo: PseudoClass) -> Self {
        self.pseudo_classes.push(pseudo);
        self
    }

    /// Check if this part is empty (no matchers)
    pub fn is_empty(&self) -> bool {
        self.element.is_none()
            && self.id.is_none()
            && self.classes.is_empty()
            && self.attributes.is_empty()
            && self.pseudo_classes.is_empty()
            && !self.universal
    }

    /// Calculate specificity (a, b, c)
    /// - a: ID selectors
    /// - b: class selectors, attribute selectors, pseudo-classes
    /// - c: type selectors, pseudo-elements
    pub fn specificity(&self) -> (usize, usize, usize) {
        let a = if self.id.is_some() { 1 } else { 0 };
        let b = self.classes.len() + self.attributes.len() + self.pseudo_classes.len();
        let c = if self.element.is_some() { 1 } else { 0 };
        (a, b, c)
    }
}

impl fmt::Display for SelectorPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.universal {
            write!(f, "*")?;
        }
        if let Some(ref elem) = self.element {
            write!(f, "{}", elem)?;
        }
        if let Some(ref id) = self.id {
            write!(f, "#{}", id)?;
        }
        for class in &self.classes {
            write!(f, ".{}", class)?;
        }
        for attribute in &self.attributes {
            write!(f, "{}", attribute)?;
        }
        for pseudo in &self.pseudo_classes {
            write!(f, "{}", pseudo)?;
        }
        Ok(())
    }
}

/// Combinator between selector parts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    /// ` ` - descendant (any level)
    Descendant,
    /// `>` - direct child
    Child,
    /// `+` - adjacent sibling (immediately after)
    AdjacentSibling,
    /// `~` - general sibling (any sibling after)
    GeneralSibling,
}

impl fmt::Display for Combinator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Combinator::Descendant => write!(f, " "),
            Combinator::Child => write!(f, " > "),
            Combinator::AdjacentSibling => write!(f, " + "),
            Combinator::GeneralSibling => write!(f, " ~ "),
        }
    }
}

/// A complete selector (chain of parts with combinators)
#[derive(Debug, Clone)]
pub struct Selector {
    /// Parts and combinators: [(part, combinator_to_next), ...]
    /// Last part has no combinator (None)
    pub parts: Vec<(SelectorPart, Option<Combinator>)>,
}

impl Selector {
    /// Create a new selector with a single part
    pub fn new(part: SelectorPart) -> Self {
        Self {
            parts: vec![(part, None)],
        }
    }

    /// Create an empty selector
    pub fn empty() -> Self {
        Self { parts: Vec::new() }
    }

    /// Add a part with a combinator
    pub fn then(mut self, combinator: Combinator, part: SelectorPart) -> Self {
        if let Some(last) = self.parts.last_mut() {
            last.1 = Some(combinator);
        }
        self.parts.push((part, None));
        self
    }

    /// Add a descendant part
    pub fn descendant(self, part: SelectorPart) -> Self {
        self.then(Combinator::Descendant, part)
    }

    /// Add a child part
    pub fn child(self, part: SelectorPart) -> Self {
        self.then(Combinator::Child, part)
    }

    /// Get the last part, the one the matched node itself has to satisfy
    pub fn target(&self) -> Option<&SelectorPart> {
        self.parts.last().map(|(part, _)| part)
    }

    /// Calculate total specificity
    pub fn specificity(&self) -> (usize, usize, usize) {
        self.parts.iter().fold((0, 0, 0), |acc, (part, _)| {
            let (a, b, c) = part.specificity();
            (acc.0 + a, acc.1 + b, acc.2 + c)
        })
    }

    /// Check if selector is empty
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (part, _combinator)) in self.parts.iter().enumerate() {
            if i > 0 {
                if let Some(prev_comb) = self.parts.get(i - 1).and_then(|(_, c)| c.as_ref()) {
                    write!(f, "{}", prev_comb)?;
                }
            }
            write!(f, "{}", part)?;
        }
        Ok(())
    }
}

/// Parse error
#[derive(Debug, Clone)]
pub struct SelectorParseError {
    pub message: String,
    pub position: usize,
}

impl fmt::Display for SelectorParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Selector parse error at {}: {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for SelectorParseError {}
