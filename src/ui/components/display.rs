//! The calculator display: mode context, expression, result and errors.

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length};
use softfern_ui::Icon;
use softfern_ui::components::text as ui_text;
use softfern_ui::styles;
use softfern_ui::theme::{RadiusToken, Space as Gap, TextRole};

use crate::app::{AppState, Message};

pub fn view(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let palette = theme.ui_palette();

    let badge = container(ui_text::caption(&theme, mode_label(state)).color(palette.accent))
        .padding([theme.space(Gap::Xs), theme.space(Gap::Sm)])
        .style({
            let badge_theme = theme.clone();
            move |_iced_theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(
                    badge_theme.ui_palette().accent_subtle,
                )),
                text_color: Some(badge_theme.ui_palette().accent),
                border: iced::Border {
                    color: badge_theme.ui_palette().border,
                    width: 1.0,
                    radius: badge_theme.radius(RadiusToken::Sm).into(),
                },
                ..iced::widget::container::Style::default()
            }
        });

    let mut status = row![badge].spacing(theme.space(Gap::Sm));
    if state.memory.is_some() {
        status = status.push(
            container(ui_text::caption(&theme, "Memory set").color(palette.success))
                .padding([theme.space(Gap::Xs), theme.space(Gap::Sm)])
                .style({
                    let memory_theme = theme.clone();
                    move |_iced_theme| iced::widget::container::Style {
                        background: Some(iced::Background::Color(
                            memory_theme.ui_palette().success_subtle,
                        )),
                        text_color: Some(memory_theme.ui_palette().success),
                        border: iced::Border {
                            color: memory_theme.ui_palette().border,
                            width: 1.0,
                            radius: memory_theme.radius(RadiusToken::Sm).into(),
                        },
                        ..iced::widget::container::Style::default()
                    }
                }),
        );
    }

    let previous = if state.previous.is_empty() {
        "Ready".to_owned()
    } else {
        state.previous.clone()
    };
    let expression = if state.expression.is_empty() {
        "0".to_owned()
    } else {
        state.expression.clone()
    };
    let result = if state.result.is_empty() {
        "0".to_owned()
    } else {
        state.result.clone()
    };
    let result_size = theme.font_size(TextRole::Display) * 1.45;

    let mut values = column![
        ui_text::caption(&theme, previous),
        text(expression)
            .size(theme.font_size(TextRole::Body))
            .font(theme.font(TextRole::Body))
            .color(palette.text_secondary)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right),
        text(result)
            .size(result_size)
            .font(theme.font(TextRole::Display))
            .color(if state.error.is_some() {
                palette.danger
            } else {
                palette.text
            })
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right),
    ]
    .spacing(theme.space(Gap::Xs))
    .width(Length::Fill)
    .align_x(Alignment::End);

    if let Some(error) = &state.error {
        values = values.push(
            row![
                Icon::Alert.view::<Message>(
                    theme.control_icon_size(softfern_ui::theme::ControlSize::Small),
                    palette.danger,
                ),
                ui_text::caption(&theme, error.clone()).color(palette.danger),
            ]
            .spacing(theme.space(Gap::Xs))
            .align_y(Alignment::Center),
        );
    }

    container(
        column![
            row![status, Space::new().width(Length::Fill)]
                .width(Length::Fill)
                .align_y(Alignment::Center),
            values,
        ]
        .spacing(theme.space(Gap::Md))
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(theme.space(Gap::Lg))
    .style(move |_iced_theme| styles::card(&theme))
    .into()
}

fn mode_label(state: &AppState) -> String {
    match state.mode {
        crate::config::CalculatorMode::Standard => "Standard".to_owned(),
        crate::config::CalculatorMode::Scientific => {
            format!("Scientific · {}", state.config.calculator.angle.label())
        }
        crate::config::CalculatorMode::Programmer => format!(
            "Programmer · {} · {}",
            state.programmer.base.label(),
            state.programmer.width.label()
        ),
        crate::config::CalculatorMode::Converter => "Unit converter".to_owned(),
    }
}
