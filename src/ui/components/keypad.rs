//! Calculator keypads. Every key sends a real message; no placeholder keys.

use iced::widget::{column, row};
use iced::{Alignment, Element, Length};
use softfern_ui::theme::Theme;

use crate::app::{AppState, MemoryAction, Message};
use crate::calculator::{Base, UnaryOperation};
use crate::ui::components::controls::{KeyTone, key_button};

fn key_row_optional<'a>(
    theme: &Theme,
    state: &AppState,
    keys: &[(&'a str, Option<Message>, KeyTone)],
) -> Element<'a, Message> {
    let mut controls = row![]
        .spacing(f32::from(state.config.appearance.button_spacing) * theme.scale)
        .align_y(Alignment::Center);
    for (label, message, tone) in keys {
        controls = controls.push(key_button(
            theme,
            label,
            *tone,
            message.clone(),
            state.config.appearance.compact,
        ));
    }
    controls.width(Length::Fill).into()
}

fn key_row<'a>(
    theme: &Theme,
    state: &AppState,
    keys: &[(&'a str, Message, KeyTone)],
) -> Element<'a, Message> {
    let keys: Vec<_> = keys
        .iter()
        .map(|(label, message, tone)| (*label, Some(message.clone()), *tone))
        .collect();
    key_row_optional(theme, state, &keys)
}

pub fn standard(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let digit = KeyTone::Digit;
    let function = KeyTone::Function;
    let operator = KeyTone::Operator;
    let primary = KeyTone::Primary;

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
            ("C", Message::ClearAll, KeyTone::Danger),
            ("CE", Message::ClearEntry, function),
            ("⌫", Message::Backspace, function),
            ("=", Message::Evaluate, primary),
        ],
    ];

    let mut controls = column![]
        .spacing(f32::from(state.config.appearance.button_spacing) * theme.scale)
        .width(Length::Fill);
    for keys in rows {
        controls = controls.push(key_row(&theme, state, &keys));
    }
    controls.into()
}

pub fn scientific(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let function = KeyTone::Function;
    let operator = KeyTone::Operator;
    let inverse = if state.sci_inverse {
        KeyTone::Operator
    } else {
        KeyTone::Function
    };
    let spacing = f32::from(state.config.appearance.button_spacing) * theme.scale;

    let mut controls = column![].spacing(spacing).width(Length::Fill);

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
        .spacing(spacing)
        .align_y(Alignment::Center)
        .push(key_button(
            &theme,
            "INV",
            inverse,
            Some(Message::ToggleInverse),
            state.config.appearance.compact,
        ));
    for (label, message, tone) in trig {
        first = first.push(key_button(
            &theme,
            label,
            tone,
            Some(message),
            state.config.appearance.compact,
        ));
    }
    first = first.push(key_button(
        &theme,
        state.config.calculator.angle.label(),
        operator,
        Some(Message::ToggleAngle),
        state.config.appearance.compact,
    ));
    controls = controls.push(first.width(Length::Fill));

    let second = [
        ("ln", Message::Input("ln(".into()), function),
        ("log", Message::Input("log(".into()), function),
        ("eˣ", Message::Input("exp(".into()), function),
        ("xʸ", Message::Input("^".into()), operator),
        ("n!", Message::Unary(UnaryOperation::Factorial), function),
    ];
    controls = controls.push(key_row(&theme, state, &second));

    let third = [
        ("π", Message::Input("pi".into()), function),
        ("e", Message::Input("e".into()), function),
        ("|x|", Message::Unary(UnaryOperation::Absolute), function),
        ("10ˣ", Message::Input("10^".into()), function),
        ("%", Message::Input("%".into()), function),
    ];
    controls = controls.push(key_row(&theme, state, &third));
    controls = controls.push(standard(state));
    controls.into()
}

pub fn programmer(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let digit = KeyTone::Digit;
    let function = KeyTone::Function;
    let operator = KeyTone::Operator;
    let primary = KeyTone::Primary;
    let hexadecimal = state.programmer.base == Base::Hexadecimal;
    let hex_tone = if hexadecimal { digit } else { function };
    let hex = |letter: &'static str| -> Option<Message> {
        hexadecimal.then(|| Message::Input(letter.to_owned()))
    };
    let hex_row_one: Vec<(&'static str, Option<Message>, KeyTone)> = vec![
        ("A", hex("A"), hex_tone),
        ("B", hex("B"), hex_tone),
        ("C", hex("C"), hex_tone),
        ("D", hex("D"), hex_tone),
        ("E", hex("E"), hex_tone),
    ];
    let hex_row_two: Vec<(&'static str, Option<Message>, KeyTone)> = vec![
        ("F", hex("F"), hex_tone),
        ("0", Some(Message::Input("0".into())), digit),
        ("1", Some(Message::Input("1".into())), digit),
        ("2", Some(Message::Input("2".into())), digit),
        ("3", Some(Message::Input("3".into())), digit),
    ];

    let rows: Vec<Vec<(&'static str, Message, KeyTone)>> = vec![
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
            ("C", Message::ClearAll, KeyTone::Danger),
            ("±", Message::ToggleSign, function),
            ("=", Message::Evaluate, primary),
            ("00", Message::Input("00".into()), digit),
        ],
    ];

    let mut controls = column![]
        .spacing(f32::from(state.config.appearance.button_spacing) * theme.scale)
        .width(Length::Fill);
    controls = controls.push(key_row_optional(&theme, state, &hex_row_one));
    controls = controls.push(key_row_optional(&theme, state, &hex_row_two));
    for keys in rows {
        controls = controls.push(key_row(&theme, state, &keys));
    }
    controls.into()
}
