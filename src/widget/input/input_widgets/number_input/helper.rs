use super::NumberInput;

// =============================================================================
// Helper functions
// =============================================================================

/// Create a basic number input widget
///
/// # Example
/// ```rust
/// use revue::widget::number_input;
///
/// let input = number_input().value(42.0);
/// assert_eq!(input.get_value(), 42.0);
/// ```
pub fn number_input() -> NumberInput {
    NumberInput::new()
}

/// Create an integer-only number input (precision = 0, step = 1)
///
/// # Example
/// ```rust
/// use revue::widget::integer_input;
///
/// let count = integer_input().value(10.0).min(0.0);
/// assert_eq!(count.display_string(), "10");
/// ```
pub fn integer_input() -> NumberInput {
    NumberInput::new().precision(0).step(1.0)
}

/// Create a currency input with specified symbol
///
/// # Example
/// ```rust
/// use revue::widget::currency_input;
///
/// let price = currency_input("$").value(19.99);
/// let euro = currency_input("€").value(15.50);
/// assert_eq!(price.display_string(), "$19.99");
/// assert_eq!(euro.display_string(), "€15.50");
/// ```
pub fn currency_input(symbol: &str) -> NumberInput {
    NumberInput::new()
        .precision(2)
        .step(0.01)
        .prefix(symbol)
        .min(0.0)
}

/// Create a percentage input (0-100 range with % suffix)
///
/// # Example
/// ```rust
/// use revue::widget::percentage_input;
///
/// let percent = percentage_input().value(75.0);
/// assert_eq!(percent.display_string(), "75%");
/// ```
pub fn percentage_input() -> NumberInput {
    NumberInput::new()
        .precision(0)
        .step(1.0)
        .suffix("%")
        .min(0.0)
        .max(100.0)
}
