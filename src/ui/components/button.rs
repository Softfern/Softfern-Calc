//! Reusable buttons. Icon-only controls always have a tooltip.

use iced::widget::{button, row, text, tooltip};
use iced::{Element, Length};

use super::icon::{self, Icon};
use crate::themes::{AppPalette, ButtonKind, button_style, flat_style};

fn icon_color(palette: AppPalette, kind: ButtonKind) -> iced::Color {
    match kind {
        ButtonKind::Primary => palette.on_accent,
        ButtonKind::Active => palette.accent_text,
        ButtonKind::Danger => palette.danger,
        ButtonKind::Ghost | ButtonKind::Secondary => palette.text,
    }
}

/// An icon-only button with a tooltip and consistent hover/disabled states.
pub fn icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    tip: &'static str,
    size: u16,
    palette: AppPalette,
    kind: ButtonKind,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let icon_view = icon::view::<Message>(icon, size, icon_color(palette, kind));
    let mut control = button(icon_view)
        .padding(if palette.compact { 5 } else { 7 })
        .style(move |_theme, status| button_style(palette, kind, status, 6.0));
    if let Some(message) = on_press {
        control = control.on_press(message);
    } else {
        control = control.style(move |_theme, _status| {
            let mut style = button_style(palette, kind, button::Status::Disabled, 6.0);
            style.background = None;
            style
        });
    }

    tooltip(
        control,
        text(tip).size(12).color(palette.muted),
        tooltip::Position::Bottom,
    )
    .style(move |_theme| flat_style(palette.elevated, 4.0))
    .gap(6)
    .into()
}

/// A compact labelled button, optionally with a leading icon.
pub fn label_button<'a, Message: Clone + 'a>(
    label: &'a str,
    leading: Option<Icon>,
    palette: AppPalette,
    kind: ButtonKind,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let mut content = row![].spacing(5).align_y(iced::Alignment::Center);
    if let Some(icon) = leading {
        content = content.push(icon::view::<Message>(icon, 14, icon_color(palette, kind)));
    }
    content = content.push(text(label).size(13));

    let mut control = button(content)
        .padding([if palette.compact { 5 } else { 7 }, 10])
        .style(move |_theme, status| button_style(palette, kind, status, 6.0));
    if let Some(message) = on_press {
        control = control.on_press(message);
    }
    control.into()
}

/// A horizontal group of mutually exclusive options.
pub fn segmented<'a, Message: Clone + 'a, T: PartialEq + Copy + 'a>(
    options: impl IntoIterator<Item = (T, &'a str, Message)>,
    selected: T,
    palette: AppPalette,
) -> Element<'a, Message> {
    let mut controls = row![].spacing(3);
    for (value, label, message) in options {
        controls = controls.push(label_button(
            label,
            None,
            palette,
            if value == selected {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(message),
        ));
    }
    controls.into()
}

/// A key on the calculator keypad.
pub fn key_button<'a, Message: Clone + 'a>(
    label: &'a str,
    message: Message,
    palette: AppPalette,
    kind: ButtonKind,
    font_size: u16,
    height: f32,
) -> Element<'a, Message> {
    button(text(label).size(f32::from(font_size)))
        .on_press(message)
        .width(Length::FillPortion(1))
        .height(height)
        .padding(0)
        .style(move |_theme, status| button_style(palette, kind, status, 7.0))
        .into()
}
