//! Constructor functions for the multi-select widget

use super::MultiSelect;

/// Create a basic multi-select widget
///
/// # Example
/// ```rust
/// use revue::widget::multi_select;
///
/// let select = multi_select()
///     .option("Apple")
///     .option("Banana");
/// assert_eq!(select.len(), 2);
/// ```
pub fn multi_select() -> MultiSelect {
    MultiSelect::new()
}

/// Create a multi-select from an iterable of strings
///
/// # Example
/// ```rust
/// use revue::widget::multi_select_from;
///
/// let fruits = vec!["Apple", "Banana", "Cherry"];
/// let select = multi_select_from(fruits);
/// assert_eq!(select.len(), 3);
/// ```
pub fn multi_select_from<I, S>(items: I) -> MultiSelect
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    MultiSelect::new().options(items.into_iter().map(|s| s.into()).collect())
}
