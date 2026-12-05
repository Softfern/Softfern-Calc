//! Shared palette and widget styles. Flat surfaces, one-pixel borders, no
//! gradients and no shadows — the same design language as Softfern Notes.

use iced::theme::Palette;
use iced::widget::{button, container, svg, text_input};
use iced::{Background, Border, Color, Shadow};

use crate::config::{ThemeMode, parse_color};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppPalette {
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    /// Accent colour lightened for readable text on dark surfaces.
    pub accent_text: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub success: Color,
    pub compact: bool,
}

impl AppPalette {
    pub fn new(mode: ThemeMode, accent: &str, compact: bool) -> Self {
        let (background, surface, elevated, text, muted, border) = match mode {
            ThemeMode::Light | ThemeMode::System => (
                hex("#F7F9F6"),
                hex("#FFFFFF"),
                hex("#EFF3EC"),
                hex("#1C2620"),
                hex("#55645C"),
                hex("#DCE4DC"),
            ),
            ThemeMode::Dark => (
                hex("#151A17"),
                hex("#1E2521"),
                hex("#283129"),
                hex("#EAF0EB"),
                hex("#A6B3A9"),
                hex("#354039"),
            ),
        };
        let accent_color = parse_color(accent);
        let accent_text = if mode == ThemeMode::Dark {
            Color {
                r: accent_color.r + (1.0 - accent_color.r) * 0.42,
                g: accent_color.g + (1.0 - accent_color.g) * 0.42,
                b: accent_color.b + (1.0 - accent_color.b) * 0.42,
                a: 1.0,
            }
        } else {
            accent_color
        };
        Self {
            background,
            surface,
            elevated,
            text,
            muted,
            border,
            accent: accent_color,
            accent_text,
            on_accent: Color::WHITE,
            danger: hex("#B4483D"),
            success: hex("#3F7D5A"),
            compact,
        }
    }

    pub fn icc(self) -> Palette {
        Palette {
            background: self.background,
            primary: self.accent,
            success: self.success,
            danger: self.danger,
            warning: hex("#B78A32"),
            text: self.text,
        }
    }
}

pub fn pad(top: u16, right: u16, bottom: u16, left: u16) -> iced::Padding {
    iced::Padding {
        top: f32::from(top),
        right: f32::from(right),
        bottom: f32::from(bottom),
        left: f32::from(left),
    }
}

pub fn hex(value: &str) -> Color {
    parse_color(value)
}

pub fn iced_theme(mode: ThemeMode) -> iced::Theme {
    match mode {
        ThemeMode::Dark => iced::Theme::Dark,
        ThemeMode::Light | ThemeMode::System => iced::Theme::Light,
    }
}

pub fn effective_mode(configured: ThemeMode, system_dark: bool) -> ThemeMode {
    match configured {
        ThemeMode::System if system_dark => ThemeMode::Dark,
        ThemeMode::System => ThemeMode::Light,
        other => other,
    }
}

fn border(color: Color, radius: f32) -> Border {
    Border {
        color,
        width: 1.0,
        radius: radius.into(),
    }
}

pub fn surface_style(palette: AppPalette, radius: f32) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        background: Some(Background::Color(palette.surface)),
        border: border(palette.border, radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn background_style(palette: AppPalette) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        background: Some(Background::Color(palette.background)),
        ..container::Style::default()
    }
}

pub fn flat_style(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: border(Color::TRANSPARENT, radius),
        ..container::Style::default()
    }
}

pub fn text_input_style(palette: AppPalette, focused: bool) -> text_input::Style {
    text_input::Style {
        background: Background::Color(palette.surface),
        border: border(
            if focused {
                palette.accent
            } else {
                palette.border
            },
            6.0,
        ),
        icon: palette.muted,
        placeholder: palette.muted,
        value: palette.text,
        selection: Color {
            a: 0.35,
            ..palette.accent
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Active,
}

pub fn button_style(
    palette: AppPalette,
    kind: ButtonKind,
    status: button::Status,
    radius: f32,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered);
    let pressed = matches!(status, button::Status::Pressed);
    let disabled = matches!(status, button::Status::Disabled);
    let (background, text_color, border_color) = match kind {
        ButtonKind::Primary => (palette.accent, palette.on_accent, palette.accent),
        ButtonKind::Secondary => (
            if hovered || pressed {
                palette.elevated
            } else {
                palette.surface
            },
            palette.text,
            palette.border,
        ),
        ButtonKind::Ghost => (
            if hovered || pressed {
                palette.elevated
            } else {
                Color::TRANSPARENT
            },
            palette.text,
            Color::TRANSPARENT,
        ),
        ButtonKind::Danger => (
            if hovered || pressed {
                palette.danger
            } else {
                Color::TRANSPARENT
            },
            if hovered || pressed {
                Color::WHITE
            } else {
                palette.danger
            },
            Color::TRANSPARENT,
        ),
        ButtonKind::Active => (
            Color {
                a: 0.16,
                ..palette.accent
            },
            palette.accent_text,
            Color::TRANSPARENT,
        ),
    };
    button::Style {
        background: if disabled {
            None
        } else {
            Some(Background::Color(background))
        },
        text_color: if disabled { palette.muted } else { text_color },
        border: border(border_color, radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn icon_style(color: Color) -> svg::Style {
    svg::Style { color: Some(color) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_resolution() {
        assert_eq!(effective_mode(ThemeMode::Dark, false), ThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::System, true), ThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::System, false), ThemeMode::Light);
    }

    #[test]
    fn palettes_are_distinct_and_use_the_accent() {
        let light = AppPalette::new(ThemeMode::Light, "#3F7D5A", false);
        let dark = AppPalette::new(ThemeMode::Dark, "#3F7D5A", false);
        assert_ne!(light.background, dark.background);
        assert!((light.accent.r - 63.0 / 255.0).abs() < 1e-6);
    }
}
