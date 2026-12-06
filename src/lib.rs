//! Softfern Calc — simple software for everyone.
//!
//! The calculation engine, settings and history live in a library so they can
//! be tested without starting the graphical interface.

pub mod app;
pub mod calculator;
pub mod config;
pub mod history;
pub mod platform;
pub mod ui;
pub mod utils;

use std::fmt;
use std::path::PathBuf;

use softfern_core::AppMetadata;

pub const APP_NAME: &str = "Softfern Calc";
pub const APP_ORGANIZATION: &str = "Softfern";
pub const APP_SLOGAN: &str = "Simple software for everyone.";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_IDENTIFIER: &str = "dev.softfern.softfern-calc";
pub const REPOSITORY_URL: &str = "https://github.com/Softfern/Softfern-Calc";

/// Application identity shared with the Softfern About page and packaging.
pub fn metadata() -> AppMetadata {
    AppMetadata::new(
        APP_NAME,
        APP_VERSION,
        APP_IDENTIFIER,
        APP_ORGANIZATION,
    )
    .with_description(
        "A fast, private, open-source native calculator. Powered by Softfern Core and Hugeicons.",
    )
    .with_repository(REPOSITORY_URL)
    .with_license("MIT")
    .with_copyright("Copyright 2026 Softfern contributors")
}

pub type Result<T> = std::result::Result<T, SoftfernError>;

#[derive(Debug)]
pub enum SoftfernError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Config(String),
    Platform(String),
    InvalidInput(String),
}

impl fmt::Display for SoftfernError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "File system error: {error}"),
            Self::Json(error) => write!(f, "Invalid JSON: {error}"),
            Self::Config(message) => write!(f, "Settings error: {message}"),
            Self::Platform(message) => write!(f, "Platform feature unavailable: {message}"),
            Self::InvalidInput(message) => write!(f, "Invalid input: {message}"),
        }
    }
}

impl std::error::Error for SoftfernError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for SoftfernError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for SoftfernError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

/// Returns the per-user directory for settings, history and logs.
pub fn data_dir() -> Result<PathBuf> {
    dirs::data_dir()
        .map(|dir| dir.join("softfern-calc"))
        .ok_or_else(|| SoftfernError::Platform("No data directory available".to_owned()))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("config.json"))
}

pub fn history_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("history.json"))
}

pub fn log_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("softfern-calc.log"))
}
