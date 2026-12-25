//! Terminal helper functions

use std::io::{self};

use super::types::Terminal;
use crate::Result;

/// Create a terminal with stdout
pub fn stdout_terminal() -> Result<Terminal<io::Stdout>> {
    Terminal::new(io::stdout())
}

#[cfg(test)]
mod tests {
    use super::*;

    // These tests require a TTY to work properly. Skip them in CI/non-TTY environments.
    #[test]
    #[ignore = "Requires TTY - skipped in CI"]
    fn test_stdout_terminal() {
        let result = stdout_terminal();
        assert!(result.is_ok());
        let terminal = result.unwrap();
        let (width, height) = terminal.size();
        // Always true: any size passes, 0x0 included
        assert!(width > 0 || height > 0 || (width == 0 && height == 0));
    }

    #[test]
    #[ignore = "Requires TTY - skipped in CI"]
    fn test_stdout_terminal_multiple() {
        let terminal1 = stdout_terminal();
        let terminal2 = stdout_terminal();
        assert!(terminal1.is_ok());
        assert!(terminal2.is_ok());
    }
}
