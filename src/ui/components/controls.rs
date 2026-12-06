//! Small calculator-specific controls built on top of Softfern UI.
//!
//! The design system has no segmented control or numeric keypad, so those two
//! widgets live here. Every other control in the application comes directly
//! from `softfern-ui`.

use iced::widget::{Button, button as iced_button, row, text};
use iced::{Element, Length};
use softfern_ui::ButtonVariant;
use softfern_ui::button;
use softfern_ui::theme::{ControlSize, RadiusToken, Space, TextRole, Theme, readable_text};

/// The visual role of a calculator key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTone {
    /// Digits and decimal point.
    Digit,
    /// Secondary functions and memory keys.
    Function,
    /// Binary operators.
    Operator,
    /// Equals and other confirming actions.
    Primary,
    /// Clear and destructive actions.
    Danger,
}

/// A horizontal group of mutually exclusive options.
pub fn segmented<'a, Message, T>(
    theme: &Theme,
    options: impl IntoIterator<Item = (T, &'a str, Message)>,
    selected: T,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    T: PartialEq + Copy + 'a,
{
    let mut controls = row![].spacing(theme.space(Space::Xs));
    for (value, label, message) in options {
        let variant = if value == selected {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        };
        controls = controls.push(
            button(theme, label)
                .variant(variant)
                .size(ControlSize::Small)
                .on_press(message),
        );
    }
    controls.into()
}

/// A full-width calculator key with a centered label.
pub fn key_button<'a, Message: Clone + 'a>(
    theme: &Theme,
    label: &'a str,
    tone: KeyTone,
    on_press: Option<Message>,
    compact: bool,
) -> Element<'a, Message> {
    let height = if compact { 32.0 } else { 42.0 } * theme.scale;
    let label_size = if compact {
        theme.font_size(TextRole::Label)
    } else {
        theme.font_size(TextRole::Title)
    };
    let content = text(label)
        .size(label_size)
        .font(theme.typography.medium)
        .width(Length::Fill)
        .height(Length::Fill)
        .center();
    let style_theme = theme.clone();

    let control: Button<'a, Message> = iced_button(content)
        .width(Length::FillPortion(1))
        .height(Length::Fixed(height))
        .padding(0)
        .on_press_maybe(on_press)
        .style(move |_iced_theme, status| key_style(&style_theme, tone, status, compact));
    control.into()
}

fn key_style(
    theme: &Theme,
    tone: KeyTone,
    status: iced_button::Status,
    compact: bool,
) -> iced_button::Style {
    let palette = theme.ui_palette();
    let disabled = matches!(status, iced_button::Status::Disabled);
    let hovered = matches!(
        status,
        iced_button::Status::Hovered | iced_button::Status::Pressed
    );
    let pressed = matches!(status, iced_button::Status::Pressed);

    let (background, text_color, border_color) = if disabled {
        (
            palette.background_subtle,
            palette.text_muted,
            palette.border,
        )
    } else {
        match tone {
            KeyTone::Digit => (
                if pressed {
                    palette.surface_active
                } else if hovered {
                    palette.surface_hover
                } else {
                    palette.surface
                },
                palette.text,
                palette.border,
            ),
            KeyTone::Function => (
                if pressed {
                    palette.surface_active
                } else if hovered {
                    palette.surface_hover
                } else {
                    iced::Color::TRANSPARENT
                },
                palette.text_secondary,
                iced::Color::TRANSPARENT,
            ),
            KeyTone::Operator => {
                let background = if pressed {
                    palette.accent_pressed
                } else if hovered {
                    palette.accent_hover
                } else {
                    palette.accent_subtle
                };
                (
                    background,
                    if hovered || pressed {
                        readable_text(background)
                    } else {
                        palette.accent
                    },
                    iced::Color::TRANSPARENT,
                )
            }
            KeyTone::Primary => {
                let background = if pressed {
                    palette.accent_pressed
                } else if hovered {
                    palette.accent_hover
                } else {
                    palette.accent
                };
                (
                    background,
                    readable_text(background),
                    iced::Color::TRANSPARENT,
                )
            }
            KeyTone::Danger => {
                let background = if hovered {
                    palette.danger
                } else {
                    palette.danger_subtle
                };
                (
                    background,
                    if hovered || pressed {
                        readable_text(background)
                    } else {
                        palette.danger
                    },
                    iced::Color::TRANSPARENT,
                )
            }
        }
    };

    iced_button::Style {
        background: Some(iced::Background::Color(background)),
        text_color,
        border: iced::Border {
            color: border_color,
            width: if tone == KeyTone::Digit && !disabled {
                1.0
            } else {
                0.0
            },
            radius: theme
                .radius(if compact {
                    RadiusToken::Sm
                } else {
                    RadiusToken::Md
                })
                .into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}
