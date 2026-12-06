//! Calculator page: standard, scientific, programmer and converter layouts.

use iced::widget::{Space, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};
use softfern_ui::components::text as ui_text;
use softfern_ui::theme::{ControlSize, Space as Gap, TextRole, Theme};
use softfern_ui::{ButtonVariant, Icon, button, dropdown, icon_button, styles, switch, text_input};

use crate::app::{AppState, Message};
use crate::calculator::{self, Base, BitWidth, Category};
use crate::config::CalculatorMode;
use crate::ui::components::display;
use crate::ui::components::history;
use crate::ui::components::keypad;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();

    let pane: Element<'_, Message> = match state.mode {
        CalculatorMode::Standard => standard(state, &theme),
        CalculatorMode::Scientific => scientific(state, &theme),
        CalculatorMode::Programmer => programmer(state, &theme),
        CalculatorMode::Converter => converter(state, &theme),
    };

    let content: Element<'_, Message> = if state.history_open {
        row![
            container(pane).width(Length::Fill).height(Length::Fill),
            history::view(state),
        ]
        .spacing(theme.space(Gap::Md))
        .padding(theme.space(Gap::Md))
        .height(Length::Fill)
        .into()
    } else {
        pane
    };

    softfern_ui::page(&theme, content).into()
}

fn standard<'a>(state: &'a AppState, theme: &Theme) -> Element<'a, Message> {
    let body = column![
        display::view(state),
        keypad::standard(state),
        shortcut_hint(theme),
    ]
    .spacing(theme.space(Gap::Md))
    .width(Length::Fill);

    centered_scroll(theme, body, 600.0)
}

fn scientific<'a>(state: &'a AppState, theme: &Theme) -> Element<'a, Message> {
    let body = column![
        display::view(state),
        keypad::scientific(state),
        shortcut_hint(theme),
    ]
    .spacing(theme.space(Gap::Md))
    .width(Length::Fill);

    centered_scroll(theme, body, 760.0)
}

fn programmer<'a>(state: &'a AppState, theme: &Theme) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let bases = dropdown(
        theme,
        Base::all().to_vec(),
        Some(state.programmer.base),
        Message::BaseChanged,
    )
    .width(Length::Fixed(150.0 * theme.scale));

    let widths = dropdown(
        theme,
        BitWidth::all().to_vec(),
        Some(state.programmer.width),
        Message::BitWidthChanged,
    )
    .width(Length::Fixed(150.0 * theme.scale));

    let signed = switch(
        theme,
        state.programmer.signed,
        if state.programmer.signed {
            "Signed"
        } else {
            "Unsigned"
        },
    )
    .on_toggle(|_| Message::SignedToggled);

    let controls = column![
        row![
            ui_text::label(theme, "Base"),
            bases,
            Space::new().width(Length::Fill),
            signed,
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center)
        .width(Length::Fill),
        row![
            ui_text::label(theme, "Word size"),
            widths,
            Space::new().width(Length::Fill),
            ui_text::caption(theme, "Fixed-width arithmetic wraps at the selected size."),
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center)
        .width(Length::Fill),
    ]
    .spacing(theme.space(Gap::Sm))
    .width(Length::Fill);

    let mut readouts = column![].spacing(theme.space(Gap::Xs)).width(Length::Fill);
    if let Some(bits) = state.bits() {
        for base in Base::all() {
            let value = calculator::programmer::format_value(
                bits,
                *base,
                state.programmer.width,
                state.programmer.signed,
                true,
            );
            let selected = *base == state.programmer.base;
            readouts = readouts.push(
                button(theme, format!("{}   {value}", base.label()))
                    .variant(if selected {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Small)
                    .width(Length::Fill)
                    .on_press(Message::BaseChanged(*base)),
            );
        }
    } else {
        readouts = readouts.push(
            ui_text::caption(theme, "Enter a value to see it in every base.")
                .color(palette.text_secondary),
        );
    }

    let body = column![
        display::view(state),
        controls,
        readouts,
        keypad::programmer(state),
        shortcut_hint(theme),
    ]
    .spacing(theme.space(Gap::Lg))
    .width(Length::Fill);

    centered_scroll(theme, body, 820.0)
}

fn converter<'a>(state: &'a AppState, theme: &Theme) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let settings = &state.config.calculator;
    let category = state.converter.category;
    let available = calculator::units(category).to_vec();

    let category_picker = dropdown(
        theme,
        Category::all().to_vec(),
        Some(category),
        Message::ConverterCategoryChanged,
    )
    .width(Length::Fill);

    let from_picker = dropdown(
        theme,
        available.clone(),
        state.converter.from_unit().copied(),
        Message::ConverterFromChanged,
    )
    .width(Length::Fill);

    let to_picker = dropdown(
        theme,
        available,
        state.converter.to_unit().copied(),
        Message::ConverterToChanged,
    )
    .width(Length::Fill);

    let value = text_input(theme, "Value", &state.converter.value)
        .on_input(Message::ConverterValueChanged)
        .width(Length::Fill);

    let from_symbol = state
        .converter
        .from_unit()
        .map(|unit| unit.symbol)
        .unwrap_or("-");
    let to_symbol = state
        .converter
        .to_unit()
        .map(|unit| unit.symbol)
        .unwrap_or("-");
    let converted = state.converter_result();
    let invalid = converted == "—";
    let result_size = theme.font_size(TextRole::Display) * 1.15;

    let swap = icon_button(theme, Icon::Sort)
        .tooltip("Swap units")
        .on_press(Message::ConverterSwap);

    let fields = row![
        column![ui_text::label(theme, "From"), from_picker,]
            .spacing(theme.space(Gap::Xs))
            .width(Length::FillPortion(1)),
        swap,
        column![ui_text::label(theme, "To"), to_picker,]
            .spacing(theme.space(Gap::Xs))
            .width(Length::FillPortion(1)),
    ]
    .spacing(theme.space(Gap::Sm))
    .align_y(Alignment::End)
    .width(Length::Fill);

    let result_theme = theme.clone();
    let result = container(
        column![
            ui_text::caption(theme, format!("{from_symbol} → {to_symbol}")),
            text(converted.clone())
                .size(result_size)
                .font(theme.font(TextRole::Display))
                .color(if invalid {
                    palette.danger
                } else {
                    palette.text
                })
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right),
            ui_text::caption(
                theme,
                if invalid {
                    "Enter a valid number to convert."
                } else {
                    "Offline conversion using locally compiled unit data."
                },
            ),
        ]
        .spacing(theme.space(Gap::Xs))
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(theme.space(Gap::Xl))
    .style(move |_iced_theme| styles::card(&result_theme));

    let body = column![
        ui_text::title(theme, "Unit converter"),
        ui_text::body(
            theme,
            "Convert between units without sending data anywhere.",
        )
        .color(palette.text_secondary),
        column![ui_text::label(theme, "Category"), category_picker,].spacing(theme.space(Gap::Xs)),
        fields,
        column![ui_text::label(theme, "Value"), value,].spacing(theme.space(Gap::Xs)),
        result,
        ui_text::caption(
            theme,
            format!(
                "Precision: {} decimal places · Angle mode: {} · Decimal separator: '{}'",
                settings.precision,
                settings.angle.label(),
                settings.decimal_separator_char(),
            ),
        ),
    ]
    .spacing(theme.space(Gap::Lg))
    .width(Length::Fill);

    centered_scroll(theme, body, 640.0)
}

/// Centers a max-width calculator pane inside the scrollable page area.
fn centered_scroll<'a>(
    theme: &Theme,
    body: impl Into<Element<'a, Message>>,
    max_width: f32,
) -> Element<'a, Message> {
    let pane = container(body)
        .width(Length::Fill)
        .max_width(max_width * theme.scale);

    scrollable(
        container(pane)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(theme.space(Gap::Lg)),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn shortcut_hint(theme: &Theme) -> Element<'static, Message> {
    ui_text::caption(
        theme,
        "Enter evaluates · Ctrl+H history · Ctrl+, settings · Ctrl+1–4 modes",
    )
    .into()
}
