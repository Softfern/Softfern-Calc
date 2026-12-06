//! Persisted settings.
//!
//! Settings are written through [`softfern_config::ConfigManager`], which
//! validates the document, writes atomically and preserves a damaged file
//! instead of discarding user data. The established `softfern-calc/config.json`
//! location is kept so existing installations keep their preferences.

use std::fmt;
use std::path::Path;

use iced::Color;
use serde::{Deserialize, Serialize};
use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema};

use crate::calculator::{AngleMode, RoundingMode, ScientificNotation};
use crate::{Result, SoftfernError, config_path, data_dir};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemeMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Light, Self::Dark, Self::System]
    }
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CalculatorMode {
    #[default]
    Standard,
    Scientific,
    Programmer,
    Converter,
}

impl CalculatorMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Scientific => "Scientific",
            Self::Programmer => "Programmer",
            Self::Converter => "Converter",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[
            Self::Standard,
            Self::Scientific,
            Self::Programmer,
            Self::Converter,
        ]
    }
}

impl fmt::Display for CalculatorMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: ThemeMode,
    /// Fern green by default; any `#RGB` or `#RRGGBB` value is accepted.
    pub accent: String,
    pub font_size: u16,
    pub ui_scale: f32,
    pub compact: bool,
    pub button_spacing: u8,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent: "#2F7044".to_owned(),
            font_size: 15,
            ui_scale: 1.0,
            compact: false,
            button_spacing: 6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessibilitySettings {
    pub reduced_motion: bool,
    pub high_contrast: bool,
    pub large_text: bool,
    pub focus_visible: bool,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            high_contrast: false,
            large_text: false,
            focus_visible: true,
        }
    }
}

impl AccessibilitySettings {
    pub const fn normalized(self) -> Self {
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalculatorSettings {
    pub default_mode: CalculatorMode,
    pub precision: u32,
    pub rounding: RoundingMode,
    pub angle: AngleMode,
    pub thousands_separator: bool,
    /// Single character: `.` or `,`.
    pub decimal_separator: String,
    pub notation: ScientificNotation,
}

impl Default for CalculatorSettings {
    fn default() -> Self {
        Self {
            default_mode: CalculatorMode::Standard,
            precision: 10,
            rounding: RoundingMode::HalfUp,
            angle: AngleMode::Degrees,
            thousands_separator: true,
            decimal_separator: ".".to_owned(),
            notation: ScientificNotation::Auto,
        }
    }
}

impl CalculatorSettings {
    pub fn decimal_separator_char(&self) -> char {
        self.decimal_separator.chars().next().unwrap_or('.')
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub always_on_top: bool,
    pub remember_size: bool,
    pub remember_position: bool,
    pub save_history: bool,
    pub restore_mode: bool,
    pub launch_on_startup: bool,
    pub window_width: f32,
    pub window_height: f32,
    pub window_x: Option<f32>,
    pub window_y: Option<f32>,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            remember_size: true,
            remember_position: true,
            save_history: true,
            restore_mode: true,
            launch_on_startup: false,
            window_width: 840.0,
            window_height: 640.0,
            window_x: None,
            window_y: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub appearance: Appearance,
    pub accessibility: AccessibilitySettings,
    pub calculator: CalculatorSettings,
    pub general: GeneralSettings,
}

impl ConfigSchema for Config {
    // Version 0 keeps the existing, unversioned JSON schema readable. Adding
    // fields is handled by `#[serde(default)]`, so old files migrate in place.
    const CURRENT_VERSION: u64 = 0;
}

impl Config {
    pub fn load() -> Self {
        match config_path() {
            Ok(path) => Self::load_from(&path),
            Err(error) => {
                tracing::warn!("Cannot resolve settings path: {error}");
                Self::default()
            }
        }
    }

    pub fn load_from(path: &Path) -> Self {
        let manager = Self::manager_at(path);
        match manager.load() {
            Ok(loaded) => {
                if let Some(error) = &loaded.recovered_error {
                    tracing::warn!("Recovered settings after an invalid file: {error}");
                }
                let mut config = loaded.config;
                config.sanitize();
                config
            }
            Err(error) => {
                tracing::warn!("Could not load settings: {error}");
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&config_path()?)
    }

    /// Writes through Softfern Config so an interrupted save cannot corrupt the
    /// previous configuration.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        Self::manager_at(path)
            .save(self)
            .map_err(|error| SoftfernError::Config(error.to_string()))
    }

    pub fn sanitize(&mut self) {
        if !is_hex_color(&self.appearance.accent) {
            self.appearance.accent = Appearance::default().accent;
        }
        self.appearance.font_size = self.appearance.font_size.clamp(11, 26);
        self.appearance.ui_scale = self.appearance.ui_scale.clamp(0.8, 2.0);
        self.appearance.button_spacing = self.appearance.button_spacing.clamp(2, 14);
        self.accessibility = self.accessibility.normalized();
        self.calculator.precision = self.calculator.precision.clamp(0, 28);
        let separator = self
            .calculator
            .decimal_separator
            .chars()
            .next()
            .unwrap_or('.');
        self.calculator.decimal_separator = (if separator == ',' { "," } else { "." }).to_owned();
        self.general.window_width = self.general.window_width.clamp(600.0, 4000.0);
        self.general.window_height = self.general.window_height.clamp(420.0, 3000.0);
    }

    fn manager_at(path: &Path) -> ConfigManager<Self> {
        ConfigManager::new(path.to_path_buf(), ConfigFormat::Json, Self::default())
    }
}

pub fn is_hex_color(value: &str) -> bool {
    let digits = value.strip_prefix('#');
    match digits {
        Some(hex) if hex.len() == 3 || hex.len() == 6 => hex.chars().all(|c| c.is_ascii_hexdigit()),
        _ => false,
    }
}

/// Parses `#RGB` and `#RRGGBB`; invalid input falls back to fern green.
pub fn parse_color(value: &str) -> Color {
    let fallback = Color::from_rgb(47.0 / 255.0, 112.0 / 255.0, 68.0 / 255.0);
    let Some(hex) = value.strip_prefix('#') else {
        return fallback;
    };
    let expand = |digit: char| -> Option<u8> { digit.to_digit(16).map(|value| value as u8) };
    let (r, g, b) = match hex.len() {
        3 => {
            let chars: Vec<char> = hex.chars().collect();
            (expand(chars[0]), expand(chars[1]), expand(chars[2]))
        }
        6 => {
            let bytes = hex.as_bytes();
            (
                std::str::from_utf8(&bytes[0..2])
                    .ok()
                    .and_then(|part| u8::from_str_radix(part, 16).ok()),
                std::str::from_utf8(&bytes[2..4])
                    .ok()
                    .and_then(|part| u8::from_str_radix(part, 16).ok()),
                std::str::from_utf8(&bytes[4..6])
                    .ok()
                    .and_then(|part| u8::from_str_radix(part, 16).ok()),
            )
        }
        _ => (None, None, None),
    };
    match (r, g, b) {
        (Some(r), Some(g), Some(b)) if hex.len() == 6 => {
            Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
        }
        (Some(r), Some(g), Some(b)) => {
            Color::from_rgb(r as f32 / 15.0, g as f32 / 15.0, b as f32 / 15.0)
        }
        _ => fallback,
    }
}

pub fn data_dir_path() -> Result<std::path::PathBuf> {
    data_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_parsing() {
        let green = parse_color("#2F7044");
        assert!((green.r - 47.0 / 255.0).abs() < 1e-6);
        assert_eq!(parse_color("nonsense"), parse_color("#2F7044"));
        assert_eq!(parse_color("#fff"), Color::WHITE);
        assert!(is_hex_color("#ABCDEF"));
        assert!(!is_hex_color("ABCDEF"));
    }

    #[test]
    fn settings_round_trip_and_repair() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.json");
        let mut config = Config::default();
        config.appearance.theme = ThemeMode::Dark;
        config.calculator.precision = 6;
        config.general.always_on_top = true;
        config.accessibility.high_contrast = true;
        config.save_to(&path).unwrap();

        let loaded = Config::load_from(&path);
        assert_eq!(loaded.appearance.theme, ThemeMode::Dark);
        assert_eq!(loaded.calculator.precision, 6);
        assert!(loaded.general.always_on_top);
        assert!(loaded.accessibility.high_contrast);

        std::fs::write(&path, "{ invalid json").unwrap();
        let repaired = Config::load_from(&path);
        assert_eq!(repaired, Config::default());
        let backups: Vec<_> = std::fs::read_dir(directory.path())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".corrupt-"))
            .collect();
        assert_eq!(backups.len(), 1, "invalid settings must be preserved");
    }

    #[test]
    fn invalid_values_are_clamped() {
        let mut config = Config::default();
        config.appearance.accent = "red".to_owned();
        config.appearance.ui_scale = 9.0;
        config.calculator.precision = 99;
        config.calculator.decimal_separator = "x".to_owned();
        config.sanitize();
        assert!(is_hex_color(&config.appearance.accent));
        assert_eq!(config.appearance.ui_scale, 2.0);
        assert_eq!(config.calculator.precision, 28);
        assert_eq!(config.calculator.decimal_separator_char(), '.');
    }
}
