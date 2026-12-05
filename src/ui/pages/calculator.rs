//! Calculator page: standard, scientific, programmer and converter layouts.

use iced::widget::{button, column, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

use crate::app::{AppState, Message};
use crate::calculator::{self, Base, BitWidth, Category};
use crate::config::CalculatorMode;
use crate::themes::{ButtonKind, text_input_style};
use crate::ui::components::button::{icon_button, label_button, segmented};
use crate::ui::components::display;
use crate::ui::components::history;
use crate::ui::components::icon::Icon;
use crate::ui::components::keypad;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let pane: Element<'_, Message> = match state.mode {
        CalculatorMode::Standard => column![display::view(state), keypad::standard(state),]
            .spacing(8)
            .padding(crate::themes::pad(10, 14, 14, 14))
            .height(Length::Fill)
            .into(),
        CalculatorMode::Scientific => column![
            display::view(state),
            scrollable(keypad::scientific(state)).height(Length::Fill),
        ]
        .spacing(8)
        .padding(crate::themes::pad(10, 14, 14, 14))
        .height(Length::Fill)
        .into(),
        CalculatorMode::Programmer => programmer(state),
        CalculatorMode::Converter => converter(state),
    };

    if state.history_open {
        row![
            iced::widget::container(pane)
                .width(Length::Fill)
                .height(Length::Fill),
            history::view(state),
        ]
        .spacing(6)
        .padding(crate::themes::pad(0, 0, 0, 4))
        .height(Length::Fill)
        .into()
    } else {
        pane
    }
}

fn programmer(state: &AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let size = state.config.appearance.font_size;

    let bases = segmented(
        Base::all()
            .iter()
            .map(|base| (*base, base.label(), Message::BaseChanged(*base))),
        state.programmer.base,
        palette,
    );
    let widths = segmented(
        BitWidth::all()
            .iter()
            .map(|width| (*width, width.label(), Message::BitWidthChanged(*width))),
        state.programmer.width,
        palette,
    );

    let controls = column![
        row![
            text("Base").size(12).color(palette.muted),
            bases,
            label_button(
                if state.programmer.signed {
                    "Signed"
                } else {
                    "Unsigned"
                },
                None,
                palette,
                ButtonKind::Active,
                Some(Message::SignedToggled),
            ),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        row![text("Word").size(12).color(palette.muted), widths,]
            .spacing(6)
            .align_y(Alignment::Center),
    ]
    .spacing(6)
    .padding(crate::themes::pad(2, 14, 0, 14));

    let mut readouts = column![].spacing(2).padding([6, 14]);
    if let Some(bits) = state.bits() {
        for base in Base::all() {
            let value = calculator::programmer::format_value(
                bits,
                *base,
                state.programmer.width,
                state.programmer.signed,
                true,
            );
            let label = row![
                text(base.label()).size(11).color(palette.muted),
                text(value).size(f32::from(size)).color(palette.text),
            ]
            .spacing(10)
            .align_y(Alignment::Center);
            readouts = readouts.push(
                button(label)
                    .on_press(Message::BaseChanged(*base))
                    .width(Length::Fill)
                    .padding([4, 8])
                    .style(move |_theme, status| {
                        crate::themes::button_style(
                            palette,
                            if *base == state.programmer.base {
                                ButtonKind::Active
                            } else {
                                ButtonKind::Ghost
                            },
                            status,
                            5.0,
                        )
                    }),
            );
        }
    }

    column![
        display::view(state),
        scrollable(column![controls, readouts, keypad::programmer(state)].spacing(6))
            .height(Length::Fill),
    ]
    .spacing(6)
    .padding(crate::themes::pad(10, 14, 14, 14))
    .height(Length::Fill)
    .into()
}

fn converter(state: &AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let size = state.config.appearance.font_size;
    let config = &state.config.calculator;

    let mut category_buttons = row![].spacing(3);
    for category in Category::all() {
        category_buttons = category_buttons.push(label_button(
            category.label(),
            None,
            palette,
            if *category == state.converter.category {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(Message::ConverterCategoryChanged(*category)),
        ));
    }

    let from = state.converter.from_unit();
    let to = state.converter.to_unit();
    let from_label = from.map(|unit| unit.symbol).unwrap_or("-");
    let to_label = to.map(|unit| unit.symbol).unwrap_or("-");

    let value_input = text_input("Value", &state.converter.value)
        .on_input(Message::ConverterValueChanged)
        .padding(if palette.compact { 8 } else { 10 })
        .size(f32::from(size) + 2.0)
        .style(move |_theme, status: iced::widget::text_input::Status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    let converted = state.converter_result();
    let invalid = converted == "—";
    let result = text(converted.clone())
        .size(f32::from(size) * 2.4)
        .color(if invalid {
            palette.danger
        } else {
            palette.text
        });

    column![
        text("Unit converter").size(13).color(palette.muted),
        scrollable(category_buttons).width(Length::Fill),
        row![
            column![
                text("From").size(11).color(palette.muted),
                label_button(
                    from_label,
                    None,
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::ConverterUnitCycled(true)),
                ),
            ]
            .spacing(4)
            .width(Length::FillPortion(1)),
            icon_button(
                Icon::Exchange,
                "Swap units",
                16,
                palette,
                ButtonKind::Ghost,
                Some(Message::ConverterSwap),
            ),
            column![
                text("To").size(11).color(palette.muted),
                label_button(
                    to_label,
                    None,
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::ConverterUnitCycled(false)),
                ),
            ]
            .spacing(4)
            .width(Length::FillPortion(1)),
        ]
        .spacing(8)
        .align_y(Alignment::End),
        text("Value").size(11).color(palette.muted),
        value_input,
        iced::widget::container(row![
            iced::widget::Space::new().width(Length::Fill),
            column![
                result,
                text("Offline conversion").size(11).color(palette.muted)
            ]
            .align_x(iced::alignment::Horizontal::Right),
        ])
        .padding([18, 12])
        .width(Length::Fill)
        .style(move |_theme| crate::themes::surface_style(palette, 8.0)),
        text(format!(
            "Precision: {} decimal places · Angle mode: {} · Decimal separator: '{}'",
            config.precision,
            config.angle.label(),
            config.decimal_separator_char(),
        ))
        .size(11)
        .color(palette.muted),
    ]
    .spacing(10)
    .padding([14, 18])
    .height(Length::Fill)
    .into()
}
