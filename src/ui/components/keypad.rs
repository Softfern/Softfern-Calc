//! Calculator keypads. Every button sends a real message; no placeholder keys.

use iced::widget::{column, row};
use iced::{Alignment, Element, Length};

use crate::app::{MemoryAction, Message};
use crate::calculator::{Base, UnaryOperation};
use crate::themes::{AppPalette, ButtonKind};
use crate::ui::components::button::key_button;

fn key_height(state: &crate::app::AppState) -> f32 {
    if state.config.appearance.compact {
        36.0
    } else {
        44.0
    }
}

fn key_row<'a>(
    keys: &[(&'a str, Message, ButtonKind)],
    state: &crate::app::AppState,
    palette: AppPalette,
) -> Element<'a, Message> {
    let mut controls = row![]
        .spacing(state.config.appearance.button_spacing as f32)
        .align_y(Alignment::Center);
    for (label, message, kind) in keys {
        controls = controls.push(key_button(
            label,
            message.clone(),
            palette,
            *kind,
            state.config.appearance.font_size + 2,
            key_height(state),
        ));
    }
    controls.width(Length::Fill).into()
}

pub fn standard(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let digit = ButtonKind::Secondary;
    let function = ButtonKind::Ghost;
    let operator = ButtonKind::Active;
    let primary = ButtonKind::Primary;

    let rows = vec![
        vec![
            ("MC", Message::Memory(MemoryAction::Clear), function),
            ("MR", Message::Memory(MemoryAction::Recall), function),
            ("M+", Message::Memory(MemoryAction::Add), function),
            ("M−", Message::Memory(MemoryAction::Subtract), function),
            ("MS", Message::Memory(MemoryAction::Store), function),
        ],
        vec![
            ("%", Message::Percent, function),
            ("√", Message::Unary(UnaryOperation::SquareRoot), function),
            ("x²", Message::Unary(UnaryOperation::Square), function),
            ("1/x", Message::Unary(UnaryOperation::Reciprocal), function),
            ("(", Message::Input("(".into()), function),
            (")", Message::Input(")".into()), function),
        ],
        vec![
            ("7", Message::Input("7".into()), digit),
            ("8", Message::Input("8".into()), digit),
            ("9", Message::Input("9".into()), digit),
            ("÷", Message::Input("/".into()), operator),
        ],
        vec![
            ("4", Message::Input("4".into()), digit),
            ("5", Message::Input("5".into()), digit),
            ("6", Message::Input("6".into()), digit),
            ("×", Message::Input("*".into()), operator),
        ],
        vec![
            ("1", Message::Input("1".into()), digit),
            ("2", Message::Input("2".into()), digit),
            ("3", Message::Input("3".into()), digit),
            ("−", Message::Input("-".into()), operator),
        ],
        vec![
            ("0", Message::Input("0".into()), digit),
            (".", Message::Input(".".into()), digit),
            ("±", Message::ToggleSign, function),
            ("+", Message::Input("+".into()), operator),
        ],
        vec![
            ("C", Message::ClearAll, ButtonKind::Danger),
            ("CE", Message::ClearEntry, function),
            ("⌫", Message::Backspace, function),
            ("=", Message::Evaluate, primary),
        ],
    ];

    let mut controls = column![]
        .spacing(state.config.appearance.button_spacing as f32)
        .width(Length::Fill);
    for keys in rows {
        controls = controls.push(key_row(&keys, state, palette));
    }
    controls.into()
}

pub fn scientific(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let function = ButtonKind::Ghost;
    let operator = ButtonKind::Active;
    let inverse = if state.sci_inverse {
        ButtonKind::Active
    } else {
        ButtonKind::Ghost
    };

    let mut controls = column![]
        .spacing(state.config.appearance.button_spacing as f32)
        .width(Length::Fill);

    let trig = if state.sci_inverse {
        vec![
            ("sin⁻¹", Message::Input("asin(".into()), function),
            ("cos⁻¹", Message::Input("acos(".into()), function),
            ("tan⁻¹", Message::Input("atan(".into()), function),
        ]
    } else {
        vec![
            ("sin", Message::Input("sin(".into()), function),
            ("cos", Message::Input("cos(".into()), function),
            ("tan", Message::Input("tan(".into()), function),
        ]
    };
    let mut first = row![]
        .spacing(state.config.appearance.button_spacing as f32)
        .push(key_button(
            "INV",
            Message::ToggleInverse,
            palette,
            inverse,
            12,
            key_height(state),
        ));
    for (label, message, kind) in trig {
        first = first.push(key_button(
            label,
            message,
            palette,
            kind,
            12,
            key_height(state),
        ));
    }
    first = first.push(key_button(
        state.config.calculator.angle.label(),
        Message::ToggleAngle,
        palette,
        ButtonKind::Active,
        12,
        key_height(state),
    ));
    controls = controls.push(first);

    let second = [
        ("ln", Message::Input("ln(".into()), function),
        ("log", Message::Input("log(".into()), function),
        ("eˣ", Message::Input("exp(".into()), function),
        ("xʸ", Message::Input("^".into()), operator),
        ("n!", Message::Unary(UnaryOperation::Factorial), function),
    ];
    controls = controls.push(key_row(&second, state, palette));

    let third = [
        ("π", Message::Input("pi".into()), function),
        ("e", Message::Input("e".into()), function),
        ("|x|", Message::Unary(UnaryOperation::Absolute), function),
        ("10ˣ", Message::Input("10^".into()), function),
        ("%", Message::Input("%".into()), function),
    ];
    controls = controls.push(key_row(&third, state, palette));

    controls = controls.push(standard(state));
    controls.into()
}

pub fn programmer(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let digit = ButtonKind::Secondary;
    let function = ButtonKind::Ghost;
    let operator = ButtonKind::Active;
    let primary = ButtonKind::Primary;
    let hexadecimal = state.programmer.base == Base::Hexadecimal;
    let hex_key = |letter: &str| {
        if hexadecimal {
            (Message::Input(letter.to_owned()), digit)
        } else {
            (Message::Noop, function)
        }
    };
    let (a, a_kind) = hex_key("A");
    let (b, b_kind) = hex_key("B");
    let (c, c_kind) = hex_key("C");
    let (d, d_kind) = hex_key("D");
    let (e, e_kind) = hex_key("E");
    let (f, f_kind) = hex_key("F");

    let rows: Vec<Vec<(&'static str, Message, ButtonKind)>> = vec![
        vec![
            ("A", a, a_kind),
            ("B", b, b_kind),
            ("C", c, c_kind),
            ("D", d, d_kind),
            ("E", e, e_kind),
        ],
        vec![
            ("F", f, f_kind),
            ("0", Message::Input("0".into()), digit),
            ("1", Message::Input("1".into()), digit),
            ("2", Message::Input("2".into()), digit),
            ("3", Message::Input("3".into()), digit),
        ],
        vec![
            ("4", Message::Input("4".into()), digit),
            ("5", Message::Input("5".into()), digit),
            ("6", Message::Input("6".into()), digit),
            ("7", Message::Input("7".into()), digit),
            ("8", Message::Input("8".into()), digit),
        ],
        vec![
            ("9", Message::Input("9".into()), digit),
            ("+", Message::Input("+".into()), operator),
            ("−", Message::Input("-".into()), operator),
            ("×", Message::Input("*".into()), operator),
            ("÷", Message::Input("/".into()), operator),
        ],
        vec![
            ("AND", Message::Input("&".into()), function),
            ("OR", Message::Input("|".into()), function),
            ("XOR", Message::Input("^".into()), function),
            ("NOT", Message::Input("~".into()), function),
            ("MOD", Message::Input("%".into()), function),
        ],
        vec![
            ("<<", Message::Input("<<".into()), function),
            (">>", Message::Input(">>".into()), function),
            ("(", Message::Input("(".into()), function),
            (")", Message::Input(")".into()), function),
            ("⌫", Message::Backspace, function),
        ],
        vec![
            ("CE", Message::ClearEntry, function),
            ("C", Message::ClearAll, ButtonKind::Danger),
            ("±", Message::ToggleSign, function),
            ("=", Message::Evaluate, primary),
            ("0", Message::Input("0".into()), digit),
        ],
    ];

    let mut controls = column![]
        .spacing(state.config.appearance.button_spacing as f32)
        .width(Length::Fill);
    for keys in rows {
        controls = controls.push(key_row(&keys, state, palette));
    }
    controls.into()
}
