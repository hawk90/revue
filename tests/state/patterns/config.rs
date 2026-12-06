//! `AppConfig` loading and validation (#827)

use revue::patterns::{AppConfig, ConfigError};
use serde::Deserialize;
use std::io::Write;
use std::path::Path;

#[derive(Deserialize, Debug)]
struct Checked {
    port: u32,
}

impl AppConfig for Checked {
    fn config_dir() -> &'static str {
        "revue-test-checked"
    }

    fn validate(&self) -> Result<(), ConfigError> {
        match self.port {
            1..=65535 => Ok(()),
            port => Err(ConfigError::ValidationError(format!("port {port}"))),
        }
    }
}

fn file(contents: &str) -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(contents.as_bytes()).unwrap();
    f
}

#[test]
fn load_validated_from_returns_a_valid_config() {
    // Both ends of the valid range
    for port in [1, 65535] {
        let f = file(&format!("port = {port}"));
        assert_eq!(Checked::load_validated_from(f.path()).unwrap().port, port);
    }
}

#[test]
fn load_validated_from_returns_the_validation_error() {
    for port in [0, 65536] {
        let f = file(&format!("port = {port}"));
        match Checked::load_validated_from(f.path()) {
            Err(ConfigError::ValidationError(msg)) => assert_eq!(msg, format!("port {port}")),
            other => panic!("{port}: {other:?}"),
        }
        // `load_from` does not validate
        assert_eq!(Checked::load_from(f.path()).unwrap().port, port);
    }
}

#[test]
fn load_validated_from_keeps_the_load_errors() {
    // Not found, and a parse error: validate is never reached
    let missing = Path::new("/nonexistent/revue-test-checked/config.toml");
    assert!(matches!(
        Checked::load_validated_from(missing),
        Err(ConfigError::NotFound(p)) if p == missing
    ));
    for bad in ["", "port = \"x\"", "port ="] {
        let f = file(bad);
        assert!(
            matches!(
                Checked::load_validated_from(f.path()),
                Err(ConfigError::ParseError(_))
            ),
            "{bad:?}"
        );
    }
}
