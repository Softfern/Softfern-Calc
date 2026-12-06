//! Application state, message handling and Iced view root.

use std::str::FromStr;

use iced::keyboard::{self, Key, Modifiers, key};
use iced::widget::{Space, column, container, row, stack};
use iced::{Element, Length, Point, Size, Subscription, Task, window};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use softfern_ui::components::text as ui_text;
use softfern_ui::theme::{ControlSize, RadiusToken, Space as Gap, Theme};
use softfern_ui::{
    ButtonVariant, Icon, NotificationKind, dropdown, icon_button, notification, toolbar,
};

use crate::calculator::{
    self, AngleMode, Base, BitWidth, Category, EvalContext, RoundingMode, ScientificNotation,
    UnaryOperation, Unit,
};
use crate::config::{CalculatorMode, Config, ThemeMode};
use crate::history::History;
use crate::ui::pages::{calculator as calculator_page, settings as settings_page};
use crate::ui::theme as ui_theme;
use crate::utils::default_export_name;
use crate::{APP_NAME, REPOSITORY_URL, platform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Calculator,
    General,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    Clear,
    Recall,
    Add,
    Subtract,
    Store,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgrammerState {
    pub base: Base,
    pub width: BitWidth,
    pub signed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConverterState {
    pub category: Category,
    pub from: &'static str,
    pub to: &'static str,
    pub value: String,
}

impl Default for ConverterState {
    fn default() -> Self {
        Self {
            category: Category::Length,
            from: "km",
            to: "mi",
            value: "1".to_owned(),
        }
    }
}

impl ConverterState {
    pub fn from_unit(&self) -> Option<&'static Unit> {
        calculator::find_unit(self.category, self.from)
    }

    pub fn to_unit(&self) -> Option<&'static Unit> {
        calculator::find_unit(self.category, self.to)
    }

    fn cycle(&mut self, from: bool) {
        let available = calculator::units(self.category);
        if available.is_empty() {
            return;
        }
        let current = if from { self.from } else { self.to };
        let index = available
            .iter()
            .position(|unit| unit.id == current)
            .unwrap_or(0);
        let next = available[(index + 1) % available.len()].id;
        if from {
            self.from = next;
        } else {
            self.to = next;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Focus {
    #[default]
    Calculator,
    Converter,
    Search,
}

pub struct AppState {
    pub config: Config,
    pub mode: CalculatorMode,
    pub expression: String,
    pub previous: String,
    pub result: String,
    pub error: Option<String>,
    pub last_decimal: Option<Decimal>,
    pub last_bits: Option<u128>,
    pub memory: Option<Decimal>,
    pub history: History,
    pub history_open: bool,
    pub history_search: String,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    /// Draft text for the accent-color field. It can temporarily be invalid
    /// while the user types; only valid values are persisted and applied.
    pub accent_input: String,
    pub programmer: ProgrammerState,
    pub converter: ConverterState,
    pub sci_inverse: bool,
    pub system_dark: bool,
    pub window_id: Option<window::Id>,
    pub toast: Option<String>,
    fresh: bool,
    focus: Focus,
}

#[derive(Debug, Clone)]
pub enum Message {
    KeyPressed(Key, key::Physical, Modifiers),
    Input(String),
    Evaluate,
    ClearAll,
    ClearEntry,
    Backspace,
    ToggleSign,
    Percent,
    Unary(UnaryOperation),
    Memory(MemoryAction),
    ToggleInverse,
    ToggleAngle,
    SetMode(CalculatorMode),
    ToggleHistory,
    HistorySearchChanged(String),
    ClearHistorySearch,
    ReuseEntry(String),
    DeleteEntry(String),
    ClearHistory,
    ExportHistory,
    CopyText(String),
    PasteText(Option<String>),
    OpenSettings,
    CloseSettings,
    SettingsTab(SettingsTab),
    ThemeChanged(ThemeMode),
    AccentChanged(String),
    FontSizeChanged(f32),
    ScaleChanged(f32),
    CompactChanged(bool),
    SpacingChanged(f32),
    ReducedMotionChanged(bool),
    HighContrastChanged(bool),
    LargeTextChanged(bool),
    FocusVisibleChanged(bool),
    DefaultModeChanged(CalculatorMode),
    PrecisionChanged(f32),
    RoundingChanged(RoundingMode),
    AngleChanged(AngleMode),
    GroupingChanged(bool),
    DecimalSeparatorChanged(String),
    NotationChanged(ScientificNotation),
    AlwaysOnTopChanged(bool),
    RememberSizeChanged(bool),
    RememberPositionChanged(bool),
    SaveHistoryChanged(bool),
    RestoreModeChanged(bool),
    StartupChanged(bool),
    BaseChanged(Base),
    BitWidthChanged(BitWidth),
    SignedToggled,
    ConverterCategoryChanged(Category),
    ConverterFromChanged(Unit),
    ConverterToChanged(Unit),
    ConverterUnitCycled(bool),
    ConverterSwap,
    ConverterValueChanged(String),
    OpenRepository,
    SystemThemeChanged(bool),
    WindowReady(Option<window::Id>),
    WindowResized(window::Id, Size),
    WindowPositioned(Option<Point>),
    WindowClosed(window::Id),
    CloseRequested(window::Id),
    DismissToast,
    Noop,
}

pub fn boot() -> (AppState, Task<Message>) {
    let config = Config::load();
    let history = History::load();
    let initial_theme =
        softfern_ui::theme::system_theme().map(|mode| Message::SystemThemeChanged(mode.is_dark()));
    (
        boot_with(config, history),
        Task::batch([window::oldest().map(Message::WindowReady), initial_theme]),
    )
}

/// Creates state from explicit settings and history. Used by tests and by
/// `boot`; no filesystem access happens here.
pub fn boot_with(config: Config, history: History) -> AppState {
    let mode = if config.general.restore_mode {
        config.calculator.default_mode
    } else {
        CalculatorMode::Standard
    };
    let accent_input = config.appearance.accent.clone();
    AppState {
        config,
        mode,
        expression: String::new(),
        previous: String::new(),
        result: "0".to_owned(),
        error: None,
        last_decimal: None,
        last_bits: None,
        memory: None,
        history,
        history_open: false,
        history_search: String::new(),
        settings_open: false,
        settings_tab: SettingsTab::Appearance,
        accent_input,
        programmer: ProgrammerState {
            base: Base::Decimal,
            width: BitWidth::Bits64,
            signed: false,
        },
        converter: ConverterState::default(),
        sci_inverse: false,
        system_dark: false,
        window_id: None,
        toast: None,
        fresh: true,
        focus: Focus::Calculator,
    }
}

impl AppState {
    /// The complete shared Softfern theme for the current settings.
    pub fn theme(&self) -> Theme {
        ui_theme::app_theme(&self.config, self.system_dark)
    }

    pub fn iced_theme(&self) -> iced::Theme {
        self.theme().iced_theme()
    }

    fn context(&self) -> EvalContext {
        EvalContext {
            angle: self.config.calculator.angle,
            precision: self.config.calculator.precision,
            rounding: self.config.calculator.rounding,
        }
    }

    pub fn bits(&self) -> Option<u128> {
        if let Some(bits) = self.last_bits {
            return Some(bits);
        }
        if self.expression.trim().is_empty() {
            return None;
        }
        calculator::programmer::evaluate(
            &self.expression,
            self.programmer.base,
            self.programmer.width,
            self.programmer.signed,
        )
        .ok()
    }

    pub fn current_decimal(&self) -> Option<Decimal> {
        if let Some(value) = self.last_decimal {
            return Some(value);
        }
        match self.mode {
            CalculatorMode::Programmer => self.bits().map(Decimal::from),
            CalculatorMode::Converter => f64::from_str(&self.converter.value)
                .ok()
                .and_then(Decimal::from_f64),
            _ => {
                if self.expression.trim().is_empty() {
                    None
                } else {
                    calculator::evaluate(&self.expression, &self.context()).ok()
                }
            }
        }
    }

    fn format(&self, value: Decimal) -> String {
        calculator::format_value(
            value,
            self.config.calculator.precision,
            self.config.calculator.thousands_separator,
            self.config.calculator.decimal_separator_char(),
            self.config.calculator.notation,
        )
    }

    fn set_result(&mut self, value: Decimal) {
        self.result = self.format(value);
        self.last_decimal = Some(value);
        self.last_bits = None;
        self.error = None;
        self.fresh = true;
    }

    /// Unformatted value for starting a new expression after `=`.
    fn raw_value(&self) -> Option<String> {
        if let Some(value) = self.last_decimal {
            return Some(value.normalize().to_string());
        }
        self.bits().map(|bits| bits.to_string())
    }

    fn record(&mut self, expression: String, result: String) {
        if !self.config.general.save_history {
            return;
        }
        self.history
            .add(expression, result, self.mode.label().to_owned());
        if let Err(error) = self.history.save() {
            self.toast = Some(format!("Could not save history: {error}"));
        }
    }

    fn save_config(&mut self) {
        if let Err(error) = self.config.save() {
            self.toast = Some(format!("Could not save settings: {error}"));
        }
    }

    pub fn converter_result(&self) -> String {
        let Some(from) = self.converter.from_unit() else {
            return "—".to_owned();
        };
        let Some(to) = self.converter.to_unit() else {
            return "—".to_owned();
        };
        let Ok(value) = f64::from_str(self.converter.value.trim()) else {
            return "—".to_owned();
        };
        match calculator::convert(value, from, to) {
            Ok(result) => calculator::format_result(
                result,
                self.config.calculator.precision,
                self.config.calculator.decimal_separator_char(),
            ),
            Err(_) => "—".to_owned(),
        }
    }

    fn append(&mut self, token: &str) {
        if self.fresh && !self.expression.is_empty() {
            self.expression.clear();
        }
        self.expression.push_str(token);
        self.fresh = false;
        self.error = None;
        self.focus = Focus::Calculator;
    }
}

fn is_valid_setting_key(state: &AppState, character: char) -> bool {
    if state.mode == CalculatorMode::Programmer {
        character.is_ascii_hexdigit() || "+-*/()%&|^~<>".contains(character)
    } else {
        character.is_ascii_digit() || "+-*/().=%!^πτ".contains(character)
    }
}

/// Returns the typed character, applying Shift for platforms that report the
/// unshifted physical key instead of the logical character.
fn input_character(key: &Key, physical: key::Physical, modifiers: Modifiers) -> Option<char> {
    let character = key.to_latin(physical)?;
    if !modifiers.shift() {
        return Some(character);
    }

    Some(match character {
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '^',
        '7' => '&',
        '8' => '*',
        '9' => '(',
        '0' => ')',
        '-' => '_',
        '=' => '+',
        '[' => '{',
        ']' => '}',
        '\\' => '|',
        ';' => ':',
        '\'' => '"',
        ',' => '<',
        '.' => '>',
        '/' => '?',
        '`' => '~',
        other => other.to_ascii_uppercase(),
    })
}

pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::KeyPressed(key, physical, modifiers) => {
            // The settings page owns its text fields and controls. Do not let
            // calculator shortcuts edit the hidden calculator state while it
            // is open; Escape still closes the page.
            if state.settings_open && !matches!(key, Key::Named(key::Named::Escape)) {
                return Task::none();
            }
            if modifiers.command() {
                let character = key.to_latin(physical);
                return match character {
                    Some('c' | 'C') => {
                        let result = state.result.clone();
                        iced::clipboard::write(result)
                    }
                    Some('v' | 'V') => iced::clipboard::read().map(Message::PasteText),
                    Some('h' | 'H') => update(state, Message::ToggleHistory),
                    Some('1') => update(state, Message::SetMode(CalculatorMode::Standard)),
                    Some('2') => update(state, Message::SetMode(CalculatorMode::Scientific)),
                    Some('3') => update(state, Message::SetMode(CalculatorMode::Programmer)),
                    Some('4') => update(state, Message::SetMode(CalculatorMode::Converter)),
                    Some(',') => update(state, Message::OpenSettings),
                    Some('q' | 'Q') => match state.window_id {
                        Some(id) => window::close(id),
                        None => Task::none(),
                    },
                    _ => Task::none(),
                };
            }

            match key {
                Key::Named(key::Named::Enter) => update(state, Message::Evaluate),
                Key::Named(key::Named::Escape) => {
                    state.focus = Focus::Calculator;
                    if state.settings_open {
                        update(state, Message::CloseSettings)
                    } else {
                        update(state, Message::ClearAll)
                    }
                }
                Key::Named(key::Named::Backspace) => match state.focus {
                    Focus::Converter => {
                        state.converter.value.pop();
                        Task::none()
                    }
                    Focus::Search => {
                        state.history_search.pop();
                        Task::none()
                    }
                    Focus::Calculator => update(state, Message::Backspace),
                },
                Key::Named(key::Named::Delete) => update(state, Message::ClearEntry),
                _ => {
                    if state.settings_open {
                        return Task::none();
                    }
                    let Some(character) = input_character(&key, physical, modifiers) else {
                        return Task::none();
                    };
                    if state.focus == Focus::Converter {
                        if character.is_ascii_digit() || character == '.' || character == '-' {
                            state.converter.value.push(character);
                        }
                    } else if state.focus == Focus::Search {
                        state.history_search.push(character);
                    } else if is_valid_setting_key(state, character) {
                        let token = character.to_string();
                        return update(
                            state,
                            Message::Input(if state.mode == CalculatorMode::Programmer {
                                token.to_uppercase()
                            } else {
                                token
                            }),
                        );
                    }
                    Task::none()
                }
            }
        }
        Message::Input(token) => {
            state.focus = Focus::Calculator;
            if state.mode != CalculatorMode::Converter {
                state.append(&token);
            }
            Task::none()
        }
        Message::Evaluate => {
            state.focus = Focus::Calculator;
            let expression = state.expression.trim().to_owned();
            if expression.is_empty() {
                return Task::none();
            }
            match state.mode {
                CalculatorMode::Standard | CalculatorMode::Scientific => {
                    match calculator::evaluate(&expression, &state.context()) {
                        Ok(value) => {
                            let formatted = state.format(value);
                            state.previous = format!("{expression} =");
                            state.set_result(value);
                            state.record(expression, formatted);
                        }
                        Err(error) => {
                            state.error = Some(error.to_string());
                            state.fresh = false;
                        }
                    }
                }
                CalculatorMode::Programmer => {
                    match calculator::programmer::evaluate(
                        &expression,
                        state.programmer.base,
                        state.programmer.width,
                        state.programmer.signed,
                    ) {
                        Ok(bits) => {
                            let formatted = calculator::programmer::format_value(
                                bits,
                                state.programmer.base,
                                state.programmer.width,
                                state.programmer.signed,
                                false,
                            );
                            state.previous = format!("{expression} =");
                            state.result = formatted.clone();
                            state.last_bits = Some(bits);
                            state.last_decimal = None;
                            state.error = None;
                            state.fresh = true;
                            state.record(expression, formatted);
                        }
                        Err(error) => {
                            state.error = Some(error.to_string());
                            state.fresh = false;
                        }
                    }
                }
                CalculatorMode::Converter => {}
            }
            Task::none()
        }
        Message::ClearAll => {
            state.expression.clear();
            state.previous.clear();
            state.result = "0".to_owned();
            state.error = None;
            state.last_decimal = None;
            state.last_bits = None;
            state.fresh = true;
            Task::none()
        }
        Message::ClearEntry => {
            state.expression.clear();
            state.error = None;
            state.fresh = true;
            Task::none()
        }
        Message::Backspace => {
            state.expression.pop();
            state.error = None;
            Task::none()
        }
        Message::ToggleSign => {
            let expression = if state.expression.trim().is_empty() {
                state.raw_value().unwrap_or_else(|| "0".to_owned())
            } else {
                calculator::standard::toggle_last_sign(&state.expression)
            };
            state.expression = expression;
            state.fresh = false;
            state.error = None;
            update(state, Message::Evaluate)
        }
        Message::Percent => {
            if state.expression.trim().is_empty()
                && let Some(value) = state.raw_value()
            {
                state.expression = value;
                state.fresh = false;
            }
            state.append("%");
            if state.mode != CalculatorMode::Programmer {
                return update(state, Message::Evaluate);
            }
            Task::none()
        }
        Message::Unary(operation) => {
            state.focus = Focus::Calculator;
            let Some(value) = state.current_decimal() else {
                state.error = Some("Enter a value first".to_owned());
                return Task::none();
            };
            match operation.apply(value, &state.context()) {
                Ok(result) => {
                    let formatted = state.format(result);
                    state.previous = format!("{}({}) =", operation.label(), state.format(value));
                    state.set_result(result);
                    state.expression = state.raw_value().unwrap_or_else(|| state.result.clone());
                    state.record(state.previous.trim_end_matches(" =").to_owned(), formatted);
                }
                Err(error) => state.error = Some(error.to_string()),
            }
            Task::none()
        }
        Message::Memory(action) => {
            let value = state.current_decimal();
            match action {
                MemoryAction::Clear => {
                    state.memory = None;
                    state.toast = Some("Memory cleared".to_owned());
                }
                MemoryAction::Store => {
                    state.memory = value;
                    state.toast = Some("Value stored in memory".to_owned());
                }
                MemoryAction::Recall => {
                    if let Some(memory) = state.memory {
                        if state.fresh && !state.expression.is_empty() {
                            state.expression.clear();
                        }
                        state.expression.push_str(&memory.normalize().to_string());
                        state.fresh = false;
                        state.result = state.format(memory);
                        state.last_decimal = Some(memory);
                    } else {
                        state.toast = Some("Memory is empty".to_owned());
                    }
                }
                MemoryAction::Add | MemoryAction::Subtract => {
                    if let Some(value) = value {
                        let current = state.memory.unwrap_or(Decimal::ZERO);
                        let updated = if action == MemoryAction::Add {
                            current.checked_add(value)
                        } else {
                            current.checked_sub(value)
                        };
                        match updated {
                            Some(result) => {
                                state.memory = Some(result);
                                state.toast = Some(format!("Memory: {}", state.format(result)));
                            }
                            None => state.error = Some("Memory overflow".to_owned()),
                        }
                    }
                }
            }
            Task::none()
        }
        Message::ToggleInverse => {
            state.sci_inverse = !state.sci_inverse;
            Task::none()
        }
        Message::ToggleAngle => {
            let next = match state.config.calculator.angle {
                AngleMode::Degrees => AngleMode::Radians,
                AngleMode::Radians => AngleMode::Degrees,
            };
            update(state, Message::AngleChanged(next))
        }
        Message::SetMode(mode) => {
            state.mode = mode;
            state.settings_open = false;
            state.accent_input = state.config.appearance.accent.clone();
            state.focus = Focus::Calculator;
            state.expression.clear();
            state.previous.clear();
            state.result = "0".to_owned();
            state.error = None;
            state.last_decimal = None;
            state.last_bits = None;
            state.fresh = true;
            if state.config.general.restore_mode {
                state.config.calculator.default_mode = mode;
                state.save_config();
            }
            Task::none()
        }
        Message::ToggleHistory => {
            state.history_open = !state.history_open;
            if state.history_open {
                state.settings_open = false;
                state.accent_input = state.config.appearance.accent.clone();
            }
            Task::none()
        }
        Message::HistorySearchChanged(value) => {
            state.history_search = value;
            state.focus = Focus::Search;
            Task::none()
        }
        Message::ClearHistorySearch => {
            state.history_search.clear();
            state.focus = Focus::Search;
            Task::none()
        }
        Message::ReuseEntry(expression) => {
            state.mode = state
                .history
                .entries
                .iter()
                .find(|entry| entry.expression == expression)
                .and_then(|entry| match entry.mode.as_str() {
                    "Standard" => Some(CalculatorMode::Standard),
                    "Scientific" => Some(CalculatorMode::Scientific),
                    "Programmer" => Some(CalculatorMode::Programmer),
                    _ => None,
                })
                .unwrap_or(state.mode);
            state.expression = expression;
            state.previous.clear();
            state.error = None;
            state.fresh = false;
            state.focus = Focus::Calculator;
            update(state, Message::Evaluate)
        }
        Message::DeleteEntry(id) => {
            state.history.remove(&id);
            if let Err(error) = state.history.save() {
                state.toast = Some(error.to_string());
            }
            Task::none()
        }
        Message::ClearHistory => {
            state.history.clear();
            if let Err(error) = state.history.save() {
                state.toast = Some(error.to_string());
            }
            Task::none()
        }
        Message::ExportHistory => {
            let dialog = rfd::FileDialog::new().set_file_name(default_export_name());
            if let Some(path) = dialog.save_file() {
                match state.history.export_json(&path) {
                    Ok(()) => state.toast = Some(format!("Exported to {}", path.display())),
                    Err(error) => state.toast = Some(error.to_string()),
                }
            }
            Task::none()
        }
        Message::CopyText(value) => iced::clipboard::write(value),
        Message::PasteText(value) => {
            if let Some(text) = value {
                if state.mode == CalculatorMode::Converter {
                    state.converter.value = text.chars().take(64).collect();
                } else {
                    state.expression = text.chars().take(512).collect();
                    state.error = None;
                    state.fresh = false;
                    state.focus = Focus::Calculator;
                }
            }
            Task::none()
        }
        Message::OpenSettings => {
            state.settings_open = true;
            state.accent_input = state.config.appearance.accent.clone();
            state.focus = Focus::Calculator;
            Task::none()
        }
        Message::CloseSettings => {
            state.settings_open = false;
            state.accent_input = state.config.appearance.accent.clone();
            Task::none()
        }
        Message::SettingsTab(tab) => {
            state.settings_tab = tab;
            Task::none()
        }
        Message::ThemeChanged(theme) => {
            state.config.appearance.theme = theme;
            state.save_config();
            Task::none()
        }
        Message::AccentChanged(value) => {
            state.accent_input = value.chars().take(7).collect();
            if crate::config::is_hex_color(&state.accent_input) {
                state.config.appearance.accent = state.accent_input.clone();
                state.save_config();
            }
            Task::none()
        }
        Message::FontSizeChanged(value) => {
            state.config.appearance.font_size = value.round() as u16;
            state.save_config();
            Task::none()
        }
        Message::ScaleChanged(value) => {
            state.config.appearance.ui_scale = value;
            state.save_config();
            Task::none()
        }
        Message::CompactChanged(value) => {
            state.config.appearance.compact = value;
            state.save_config();
            Task::none()
        }
        Message::SpacingChanged(value) => {
            state.config.appearance.button_spacing = value.round() as u8;
            state.save_config();
            Task::none()
        }
        Message::ReducedMotionChanged(value) => {
            state.config.accessibility.reduced_motion = value;
            state.save_config();
            Task::none()
        }
        Message::HighContrastChanged(value) => {
            state.config.accessibility.high_contrast = value;
            state.save_config();
            Task::none()
        }
        Message::LargeTextChanged(value) => {
            state.config.accessibility.large_text = value;
            state.save_config();
            Task::none()
        }
        Message::FocusVisibleChanged(value) => {
            state.config.accessibility.focus_visible = value;
            state.save_config();
            Task::none()
        }
        Message::DefaultModeChanged(mode) => {
            state.config.calculator.default_mode = mode;
            state.save_config();
            Task::none()
        }
        Message::PrecisionChanged(value) => {
            state.config.calculator.precision = value.round() as u32;
            state.save_config();
            Task::none()
        }
        Message::RoundingChanged(mode) => {
            state.config.calculator.rounding = mode;
            state.save_config();
            Task::none()
        }
        Message::AngleChanged(angle) => {
            state.config.calculator.angle = angle;
            state.save_config();
            Task::none()
        }
        Message::GroupingChanged(value) => {
            state.config.calculator.thousands_separator = value;
            state.save_config();
            Task::none()
        }
        Message::DecimalSeparatorChanged(value) => {
            state.config.calculator.decimal_separator = value;
            state.save_config();
            Task::none()
        }
        Message::NotationChanged(notation) => {
            state.config.calculator.notation = notation;
            state.save_config();
            Task::none()
        }
        Message::AlwaysOnTopChanged(value) => {
            state.config.general.always_on_top = value;
            state.save_config();
            match state.window_id {
                Some(id) if platform::always_on_top_supported() => window::set_level(
                    id,
                    if value {
                        window::Level::AlwaysOnTop
                    } else {
                        window::Level::Normal
                    },
                ),
                _ => Task::none(),
            }
        }
        Message::RememberSizeChanged(value) => {
            state.config.general.remember_size = value;
            state.save_config();
            Task::none()
        }
        Message::RememberPositionChanged(value) => {
            state.config.general.remember_position = value;
            state.save_config();
            Task::none()
        }
        Message::SaveHistoryChanged(value) => {
            state.config.general.save_history = value;
            state.save_config();
            Task::none()
        }
        Message::RestoreModeChanged(value) => {
            state.config.general.restore_mode = value;
            state.save_config();
            Task::none()
        }
        Message::StartupChanged(value) => {
            state.config.general.launch_on_startup = value;
            state.save_config();
            if platform::startup_supported()
                && let Err(error) = platform::set_startup(value)
            {
                state.toast = Some(format!("Startup setting unavailable: {error}"));
            }
            Task::none()
        }
        Message::BaseChanged(base) => {
            state.programmer.base = base;
            state.error = None;
            state.last_bits = None;
            Task::none()
        }
        Message::BitWidthChanged(width) => {
            state.programmer.width = width;
            state.error = None;
            if let Some(bits) = state.last_bits {
                state.last_bits = Some(bits & width.mask());
            }
            Task::none()
        }
        Message::SignedToggled => {
            state.programmer.signed = !state.programmer.signed;
            Task::none()
        }
        Message::ConverterCategoryChanged(category) => {
            let available = calculator::units(category);
            state.converter.category = category;
            state.converter.from = available.first().map(|unit| unit.id).unwrap_or("");
            state.converter.to = available.get(1).map(|unit| unit.id).unwrap_or("");
            Task::none()
        }
        Message::ConverterFromChanged(unit) => {
            state.converter.from = unit.id;
            Task::none()
        }
        Message::ConverterToChanged(unit) => {
            state.converter.to = unit.id;
            Task::none()
        }
        Message::ConverterUnitCycled(from) => {
            state.converter.cycle(from);
            Task::none()
        }
        Message::ConverterSwap => {
            std::mem::swap(&mut state.converter.from, &mut state.converter.to);
            Task::none()
        }
        Message::ConverterValueChanged(value) => {
            state.converter.value = value;
            state.focus = Focus::Converter;
            Task::none()
        }
        Message::OpenRepository => {
            if let Err(error) = platform::open_url(REPOSITORY_URL) {
                state.toast = Some(error.to_string());
            }
            Task::none()
        }
        Message::SystemThemeChanged(dark) => {
            state.system_dark = dark;
            Task::none()
        }
        Message::WindowReady(id) => {
            let Some(id) = id else {
                return Task::none();
            };
            state.window_id = Some(id);
            let mut tasks = Vec::new();
            if state.config.general.always_on_top && platform::always_on_top_supported() {
                tasks.push(window::set_level(id, window::Level::AlwaysOnTop));
            }
            if state.config.general.remember_position
                && let (Some(x), Some(y)) =
                    (state.config.general.window_x, state.config.general.window_y)
            {
                tasks.push(window::move_to(id, Point::new(x, y)));
            }
            Task::batch(tasks)
        }
        Message::WindowResized(_id, size) => {
            // Minimizing reports a zero-sized surface on some platforms; keep
            // the last real window size instead of persisting 0×0.
            if state.config.general.remember_size && size.width >= 400.0 && size.height >= 300.0 {
                state.config.general.window_width = size.width;
                state.config.general.window_height = size.height;
                state.save_config();
            }
            Task::none()
        }
        Message::WindowPositioned(position) => {
            if state.config.general.remember_position
                && let Some(point) = position
                && point.x > -10_000.0
                && point.y > -10_000.0
            {
                state.config.general.window_x = Some(point.x);
                state.config.general.window_y = Some(point.y);
                state.save_config();
            }
            Task::none()
        }
        Message::WindowClosed(_id) => Task::none(),
        Message::CloseRequested(id) => {
            let _ = state.config.save();
            let _ = state.history.save();
            Task::batch([
                window::position(id).map(Message::WindowPositioned),
                window::close(id),
            ])
        }
        Message::DismissToast => {
            state.toast = None;
            Task::none()
        }
        Message::Noop => Task::none(),
    }
}

pub fn subscription(_state: &AppState) -> Subscription<Message> {
    Subscription::batch([
        keyboard::listen().map(|event| match event {
            keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            } => Message::KeyPressed(key, physical_key, modifiers),
            _ => Message::Noop,
        }),
        softfern_ui::theme::system_theme_changes()
            .map(|mode| Message::SystemThemeChanged(mode.is_dark())),
        window::close_requests().map(Message::CloseRequested),
        window::close_events().map(Message::WindowClosed),
        window::resize_events().map(|(id, size)| Message::WindowResized(id, size)),
    ])
}

pub fn view(state: &AppState, _window: window::Id) -> Element<'_, Message> {
    let theme = state.theme();

    let body: Element<'_, Message> = if state.settings_open {
        settings_page::view(state)
    } else {
        calculator_page::view(state)
    };

    let content = column![header(state, &theme), body]
        .height(Length::Fill)
        .width(Length::Fill);

    let page = softfern_ui::page(&theme, content);

    if let Some(toast) = &state.toast {
        let notice = container(notification(
            &theme,
            NotificationKind::Info,
            "Notice",
            toast.clone(),
            Some(Message::DismissToast),
        ))
        .width(Length::Fill)
        .max_width(460.0 * theme.scale);

        let overlay = container(notice)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(iced::Padding {
                top: 0.0,
                right: 0.0,
                bottom: theme.space(Gap::Xl),
                left: 0.0,
            })
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Bottom);

        stack![page, overlay].into()
    } else {
        page.into()
    }
}

fn header<'a>(state: &'a AppState, theme: &Theme) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let mark = container(
        Icon::Calculator
            .view::<Message>(theme.control_icon_size(ControlSize::Medium), palette.accent),
    )
    .padding(theme.space(Gap::Sm))
    .style({
        let mark_theme = theme.clone();
        move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(
                mark_theme.ui_palette().accent_subtle,
            )),
            border: iced::Border {
                color: mark_theme.ui_palette().border,
                width: 1.0,
                radius: mark_theme.radius(RadiusToken::Md).into(),
            },
            ..iced::widget::container::Style::default()
        }
    });

    let brand = row![mark, ui_text::title(theme, APP_NAME)]
        .spacing(theme.space(Gap::Sm))
        .align_y(iced::Alignment::Center);

    let mode = dropdown(
        theme,
        CalculatorMode::all().to_vec(),
        Some(state.mode),
        Message::SetMode,
    )
    .width(Length::Fixed(150.0 * theme.scale));

    let pin_supported = platform::always_on_top_supported();
    let pin = icon_button(theme, Icon::Bookmark)
        .variant(if state.config.general.always_on_top {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        })
        .tooltip(if pin_supported {
            if state.config.general.always_on_top {
                "Disable always on top"
            } else {
                "Keep the calculator above other windows"
            }
        } else {
            "Always on top is unavailable on this platform"
        })
        .on_press_maybe(pin_supported.then_some(Message::AlwaysOnTopChanged(
            !state.config.general.always_on_top,
        )));

    let history = icon_button(theme, Icon::History)
        .variant(if state.history_open {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        })
        .tooltip("Toggle history (Ctrl+H)")
        .on_press(Message::ToggleHistory);

    let settings = icon_button(theme, Icon::Settings)
        .variant(if state.settings_open {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Ghost
        })
        .tooltip("Settings (Ctrl+,)")
        .on_press(Message::OpenSettings);

    toolbar(
        theme,
        row![
            brand,
            Space::new().width(Length::Fill),
            mode,
            pin,
            history,
            settings,
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(iced::Alignment::Center)
        .width(Length::Fill),
    )
    .into()
}

pub fn title(_state: &AppState, _window: window::Id) -> String {
    APP_NAME.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::{Code, Physical};

    #[test]
    fn shifted_physical_keys_become_symbols() {
        let digit = |code| Physical::Code(code);
        assert_eq!(
            input_character(
                &Key::Character("8".into()),
                digit(Code::Digit8),
                Modifiers::SHIFT
            ),
            Some('*')
        );
        assert_eq!(
            input_character(
                &Key::Character("9".into()),
                digit(Code::Digit9),
                Modifiers::SHIFT
            ),
            Some('(')
        );
        assert_eq!(
            input_character(
                &Key::Character("=".into()),
                digit(Code::Equal),
                Modifiers::SHIFT
            ),
            Some('+')
        );
    }

    #[test]
    fn already_shifted_logical_keys_are_unchanged() {
        assert_eq!(
            input_character(
                &Key::Character("*".into()),
                Physical::Code(Code::Digit8),
                Modifiers::SHIFT
            ),
            Some('*')
        );
        assert_eq!(
            input_character(
                &Key::Character("a".into()),
                Physical::Code(Code::KeyA),
                Modifiers::NONE
            ),
            Some('a')
        );
    }
}
