//! Large calculation display with expression, previous result and errors.

use iced::widget::{Space, column, row, text};
use iced::{Alignment, Element, Length};

use crate::app::{AppState, Message};
use crate::themes::AppPalette;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let size = state.config.appearance.font_size;
    let result_size = f32::from(size) * 2.6;

    let mut lines = column![]
        .spacing(4)
        .align_x(iced::alignment::Horizontal::Right)
        .width(Length::Fill);

    let previous = if state.previous.is_empty() {
        String::new()
    } else {
        state.previous.clone()
    };
    lines = lines.push(
        text(previous)
            .size(f32::from(size) - 3.0)
            .color(palette.muted),
    );

    let expression = if state.expression.is_empty() {
        "0".to_owned()
    } else {
        state.expression.clone()
    };
    lines = lines.push(
        text(expression)
            .size(f32::from(size) + 1.0)
            .color(palette.muted),
    );

    let result = if state.result.is_empty() {
        "0".to_owned()
    } else {
        state.result.clone()
    };
    lines = lines.push(
        text(result)
            .size(result_size)
            .color(if state.error.is_some() {
                palette.danger
            } else {
                palette.text
            }),
    );

    if let Some(error) = &state.error {
        lines = lines.push(
            text(error)
                .size(f32::from(size) - 3.0)
                .color(palette.danger),
        );
    }

    let badge = mode_badge(state, palette);
    let content = row![]
        .spacing(10)
        .align_y(Alignment::Start)
        .push(Space::new().width(Length::Fill))
        .push(lines);

    iced::widget::container(
        column![badge, content]
            .spacing(6)
            .padding(if palette.compact { [10, 12] } else { [14, 18] })
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .into()
}

fn mode_badge(state: &AppState, palette: AppPalette) -> Element<'_, Message> {
    let label = match state.mode {
        crate::config::CalculatorMode::Standard => "STANDARD".to_owned(),
        crate::config::CalculatorMode::Scientific => {
            format!("SCIENTIFIC · {}", state.config.calculator.angle.label())
        }
        crate::config::CalculatorMode::Programmer => format!(
            "PROGRAMMER · {} · {} · {}",
            state.programmer.base.label(),
            state.programmer.width.label(),
            if state.programmer.signed {
                "SIGNED"
            } else {
                "UNSIGNED"
            }
        ),
        crate::config::CalculatorMode::Converter => "UNIT CONVERTER".to_owned(),
    };
    row![
        text(label).size(11).color(palette.muted),
        if state.memory.is_some() {
            text("MEMORY SET").size(11).color(palette.accent_text)
        } else {
            text("").size(11)
        },
    ]
    .spacing(12)
    .into()
}
