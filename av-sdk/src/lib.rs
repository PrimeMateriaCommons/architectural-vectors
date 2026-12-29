//! Architectural Vectors SDK
//!
//! Core library for building AV applications.
//!
//! # Features
//!
//! - `default` — Core functionality
//! - `full` — All optional features
//! - `parser` — Contract parsing and validation

use thiserror::Error;

/// Contract parser module
pub mod av_parser;
pub mod interval;
pub mod kuramoto;
pub mod receipt;

/// SDK version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Result type
pub type Result<T> = std::result::Result<T, Error>;

/// Error type
#[derive(Error, Debug)]
pub enum Error {
    #[error("Initialization failed: {0}")]
    InitFailed(String),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Contract error: {0}")]
    Contract(String),
    #[error("Verification error: {0}")]
    Verification(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Initialize the SDK
pub fn init() -> Result<()> {
    tracing::info!("Initializing AV SDK v{}", VERSION);
    Ok(())
}

/// Contract module placeholder
pub mod contract {
    use super::*;
    use serde::{Serialize, Deserialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Contract {
        pub name: String,
        pub version: String,
    }

    impl Contract {
        pub fn new(name: &str, version: &str) -> Self {
            Self {
                name: name.into(),
                version: version.into(),
            }
        }
    }
}

/// Verification module placeholder
pub mod verify {
    use super::*;

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct VerificationResult {
        pub success: bool,
        pub details: String,
    }

    pub fn verify_contract(_contract: &contract::Contract) -> Result<VerificationResult> {
        Ok(VerificationResult {
            success: true,
            details: "verified".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_init() {
        assert!(init().is_ok());
    }

    #[test]
    fn test_contract() {
        let c = contract::Contract::new("test", "1.0");
        assert_eq!(c.name, "test");
    }

    #[test]
    fn test_verify() {
        let c = contract::Contract::new("test", "1.0");
        let result = verify::verify_contract(&c).unwrap();
        assert!(result.success);
    }
}