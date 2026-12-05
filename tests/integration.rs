//! End-to-end tests of the message flow used by the graphical interface.

use softfern_calc::app::{self, AppState, Message};
use softfern_calc::calculator::{AngleMode, Base, UnaryOperation};
use softfern_calc::config::{CalculatorMode, Config};
use softfern_calc::history::History;

fn state() -> AppState {
    let mut config = Config::default();
    // Keep tests fully local: no config/history files are written.
    config.general.save_history = false;
    config.general.restore_mode = false;
    app::boot_with(config, History::default())
}

fn send(state: &mut AppState, message: Message) {
    let _ = app::update(state, message);
}

fn type_expression(state: &mut AppState, expression: &str) {
    for character in expression.chars() {
        send(state, Message::Input(character.to_string()));
    }
}

fn evaluate(state: &mut AppState, expression: &str) {
    send(state, Message::ClearAll);
    type_expression(state, expression);
    send(state, Message::Evaluate);
}

#[test]
fn standard_arithmetic_through_ui_messages() {
    let mut state = state();
    evaluate(&mut state, "2+3*4");
    assert_eq!(state.result, "14");
    assert!(state.error.is_none());

    // A digit after `=` starts a fresh expression.
    send(&mut state, Message::Input("2".to_owned()));
    send(&mut state, Message::Evaluate);
    assert_eq!(state.result, "2");
}

#[test]
fn precedence_and_parentheses_through_ui_messages() {
    let mut state = state();
    evaluate(&mut state, "(2+3)*4");
    assert_eq!(state.result, "20");
    evaluate(&mut state, "2^3^2");
    assert_eq!(state.result, "512");
}

#[test]
fn decimal_precision_and_grouping() {
    let mut state = state();
    state.config.calculator.precision = 2;
    state.config.calculator.thousands_separator = true;
    evaluate(&mut state, "1234.567");
    assert_eq!(state.result, "1,234.57");
}

#[test]
fn errors_are_displayed_without_panicking() {
    let mut state = state();
    evaluate(&mut state, "1/0");
    assert!(state.error.is_some());
    evaluate(&mut state, "(2+3");
    assert!(state.error.is_some());
    evaluate(&mut state, "sqrt(-1)");
    assert!(state.error.is_some());
}

#[test]
fn percentages_and_unary_operations() {
    let mut state = state();
    evaluate(&mut state, "200+10%");
    assert_eq!(state.result, "220");

    evaluate(&mut state, "9");
    send(&mut state, Message::Unary(UnaryOperation::SquareRoot));
    assert_eq!(state.result, "3");

    evaluate(&mut state, "5");
    send(&mut state, Message::Unary(UnaryOperation::Square));
    assert_eq!(state.result, "25");
}

#[test]
fn memory_operations() {
    let mut state = state();
    evaluate(&mut state, "42");
    send(&mut state, Message::Memory(app::MemoryAction::Store));
    send(&mut state, Message::ClearAll);
    send(&mut state, Message::Memory(app::MemoryAction::Recall));
    send(&mut state, Message::Evaluate);
    assert_eq!(state.result, "42");

    send(&mut state, Message::Memory(app::MemoryAction::Add));
    assert_eq!(state.memory.unwrap().to_string(), "84");
    send(&mut state, Message::Memory(app::MemoryAction::Clear));
    assert!(state.memory.is_none());
}

#[test]
fn scientific_mode_uses_degree_setting() {
    let mut state = state();
    send(&mut state, Message::SetMode(CalculatorMode::Scientific));
    state.config.calculator.angle = AngleMode::Degrees;
    evaluate(&mut state, "sin(30)");
    assert_eq!(state.result, "0.5");
    evaluate(&mut state, "ln(e)");
    assert_eq!(state.result, "1");
}

#[test]
fn programmer_mode_switches_base() {
    let mut state = state();
    send(&mut state, Message::SetMode(CalculatorMode::Programmer));
    send(&mut state, Message::BaseChanged(Base::Hexadecimal));
    evaluate(&mut state, "FF+1");
    assert_eq!(state.result, "100");
    evaluate(&mut state, "F&3");
    assert_eq!(state.result, "3");
}

#[test]
fn converter_is_live_and_offline() {
    let mut state = state();
    send(&mut state, Message::SetMode(CalculatorMode::Converter));
    send(
        &mut state,
        Message::ConverterCategoryChanged(softfern_calc::calculator::Category::Weight),
    );
    state.converter.from = "kg";
    state.converter.to = "lb";
    send(&mut state, Message::ConverterValueChanged("1".to_owned()));
    let result = state.converter_result();
    assert!(result.starts_with("2.20462"), "unexpected result: {result}");

    send(&mut state, Message::ConverterSwap);
    let swapped = state.converter_result();
    assert!(
        swapped.starts_with("0.45359"),
        "unexpected result: {swapped}"
    );
}

#[test]
fn history_can_be_disabled() {
    let mut state = state();
    evaluate(&mut state, "6*7");
    assert!(state.history.entries.is_empty());
}
