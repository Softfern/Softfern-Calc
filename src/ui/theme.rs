//! Maps the persisted Softfern Calc settings onto the shared Softfern theme.

use iced::widget::slider;
use iced::{Background, Border, Color};
use softfern_ui::theme::{
    Accessibility, RadiusToken, Spacing, Theme, ThemeMode as SoftfernThemeMode, ThemePreference,
    Typography, readable_text,
};

use crate::config::{Config, ThemeMode};

pub fn effective_dark(configured: ThemeMode, system_dark: bool) -> bool {
    match configured {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => system_dark,
    }
}

pub fn preference(configured: ThemeMode) -> ThemePreference {
    match configured {
        ThemeMode::Light => ThemePreference::Light,
        ThemeMode::Dark => ThemePreference::Dark,
        ThemeMode::System => ThemePreference::System,
    }
}

/// Resolves the complete shared theme, including accent, typography, spacing,
/// accessibility and interface scaling.
pub fn app_theme(config: &Config, system_dark: bool) -> Theme {
    let system_mode = if system_dark {
        SoftfernThemeMode::Dark
    } else {
        SoftfernThemeMode::Light
    };
    let mut theme = Theme::resolve(preference(config.appearance.theme), system_mode);

    let accent = crate::config::parse_color(&config.appearance.accent);
    theme = theme.with_accent(accent);
    theme.palette.text_on_accent = readable_text(accent);

    let base = f32::from(config.appearance.font_size);
    theme.typography = Typography {
        caption_size: (base - 3.0).max(10.0),
        body_size: base,
        label_size: (base - 1.0).max(11.0),
        title_size: base + 5.0,
        heading_size: base + 9.0,
        display_size: base + 17.0,
        // Some platform font stacks do not expose a usable medium face; using
        // the regular face keeps labels readable instead of rendering tofu.
        medium: iced::Font::DEFAULT,
        ..Typography::default()
    };

    if config.appearance.compact {
        theme.spacing = Spacing {
            xs: 3.0,
            sm: 6.0,
            md: 10.0,
            lg: 14.0,
            xl: 20.0,
            xxl: 26.0,
            section: 36.0,
        };
    }

    theme.accessibility = Accessibility {
        reduced_motion: config.accessibility.reduced_motion,
        text_scale: if config.accessibility.large_text {
            1.15
        } else {
            1.0
        },
        high_contrast: config.accessibility.high_contrast,
        focus_visible: config.accessibility.focus_visible,
    }
    .normalized();

    theme.with_interface_scale(config.appearance.ui_scale)
}

/// Slider styling for the few numeric settings that need fine control.
pub fn slider_style(
    theme: &Theme,
) -> impl Fn(&iced::Theme, slider::Status) -> slider::Style + 'static {
    let theme = theme.clone();

    move |_iced_theme, status| {
        let palette = theme.ui_palette();
        let handle_color = match status {
            slider::Status::Hovered => palette.accent_hover,
            slider::Status::Dragged => palette.accent_pressed,
            slider::Status::Active => palette.accent,
        };

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(palette.accent),
                    Background::Color(palette.surface_active),
                ),
                width: 4.0 * theme.scale,
                border: Border {
                    color: palette.border,
                    width: 0.0,
                    radius: theme.radius(RadiusToken::Sm).into(),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: 8.0 * theme.scale,
                },
                background: Background::Color(handle_color),
                border_width: 2.0 * theme.scale,
                border_color: palette.surface,
            },
        }
    }
}

/// A neutral focus ring color used by custom calculator keys.
pub fn focus_ring(theme: &Theme) -> Color {
    theme.ui_palette().focus_ring
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_preference_follows_the_system() {
        assert!(!effective_dark(ThemeMode::System, false));
        assert!(effective_dark(ThemeMode::System, true));
        assert!(!effective_dark(ThemeMode::Light, true));
        assert!(effective_dark(ThemeMode::Dark, false));
    }

    #[test]
    fn accent_and_accessibility_are_applied() {
        let mut config = Config::default();
        config.appearance.accent = "#336699".to_owned();
        config.accessibility.high_contrast = true;
        config.accessibility.large_text = true;
        let theme = app_theme(&config, false);
        assert!((theme.palette.accent.r - 0x33 as f32 / 255.0).abs() < 1e-6);
        assert!(theme.accessibility.high_contrast);
        assert!(theme.font_size(softfern_ui::theme::TextRole::Body) > 15.0);
        assert_eq!(theme.ui_palette().border, theme.palette.border_strong);
    }

    #[test]
    fn compact_mode_reduces_spacing() {
        let mut config = Config::default();
        config.appearance.compact = true;
        let theme = app_theme(&config, false);
        assert!(theme.spacing.md < Spacing::default().md);
    }
}
