//! Dedicated settings page with appearance, calculator, general and about tabs.

use iced::widget::{Space, button, checkbox, column, row, scrollable, slider, text, text_input};
use iced::{Alignment, Element, Length};

use crate::app::{Message, SettingsTab};
use crate::calculator::{AngleMode, RoundingMode, ScientificNotation};
use crate::config::{CalculatorMode, ThemeMode};
use crate::themes::{ButtonKind, ButtonKind as Kind, text_input_style};
use crate::ui::components::button::{icon_button, label_button, segmented};
use crate::ui::components::icon::{self, Icon};
use crate::{APP_NAME, APP_SLOGAN, APP_VERSION, REPOSITORY_URL};

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let size = state.config.appearance.font_size;

    let tabs = segmented(
        [
            (
                SettingsTab::Appearance,
                "Appearance",
                Message::SettingsTab(SettingsTab::Appearance),
            ),
            (
                SettingsTab::Calculator,
                "Calculator",
                Message::SettingsTab(SettingsTab::Calculator),
            ),
            (
                SettingsTab::General,
                "General",
                Message::SettingsTab(SettingsTab::General),
            ),
            (
                SettingsTab::About,
                "About",
                Message::SettingsTab(SettingsTab::About),
            ),
        ],
        state.settings_tab,
        palette,
    );

    let header = row![
        icon_button(
            Icon::ChevronLeft,
            "Back to calculator",
            15,
            palette,
            ButtonKind::Ghost,
            Some(Message::CloseSettings),
        ),
        text("Settings").size(f32::from(size) + 5.0),
        Space::new().width(Length::Fill),
        tabs,
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .padding([12, 16]);

    let content = match state.settings_tab {
        SettingsTab::Appearance => appearance(state),
        SettingsTab::Calculator => calculator(state),
        SettingsTab::General => general(state),
        SettingsTab::About => about(state),
    };

    column![
        header,
        scrollable(
            iced::widget::container(content)
                .width(Length::Fill)
                .padding(crate::themes::pad(4, 16, 24, 16))
        )
        .height(Length::Fill)
        .width(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

fn section<'a>(
    palette: crate::themes::AppPalette,
    title: &'static str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![
        text(title).size(13).color(palette.accent_text),
        content.into(),
    ]
    .spacing(8)
    .padding(crate::themes::pad(10, 0, 6, 0))
    .width(Length::Fill)
    .into()
}

fn setting_row<'a>(
    label: &'static str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        text(label).size(13),
        Space::new().width(Length::Fill),
        control.into(),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn check<'a>(
    label: &'static str,
    value: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    checkbox(value).label(label).on_toggle(on_toggle).into()
}

fn appearance(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let appearance = &state.config.appearance;

    let themes = segmented(
        ThemeMode::all()
            .iter()
            .map(|mode| (*mode, mode.label(), Message::ThemeChanged(*mode))),
        appearance.theme,
        palette,
    );

    let preset_colors = [
        ("#3F7D5A", "Fern"),
        ("#3E6E9E", "Blue"),
        ("#A66B32", "Amber"),
        ("#76559B", "Violet"),
        ("#5A6660", "Slate"),
    ];
    let mut swatches = row![].spacing(6).align_y(Alignment::Center);
    for (hex, name) in preset_colors {
        swatches = swatches.push(
            button(text(name).size(12))
                .on_press(Message::AccentChanged(hex.to_owned()))
                .padding([5, 9])
                .style(move |_theme, status| {
                    crate::themes::button_style(
                        palette,
                        if appearance.accent.eq_ignore_ascii_case(hex) {
                            Kind::Active
                        } else {
                            Kind::Ghost
                        },
                        status,
                        6.0,
                    )
                }),
        );
    }

    let accent_input = text_input("#RRGGBB", &appearance.accent)
        .on_input(Message::AccentChanged)
        .padding(6)
        .size(13)
        .width(110)
        .style(move |_theme, status: iced::widget::text_input::Status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    column![
        section(palette, "Theme", setting_row("Appearance", themes)),
        section(
            palette,
            "Accent",
            column![swatches, setting_row("Custom colour", accent_input)].spacing(8)
        ),
        section(
            palette,
            "Typography",
            column![
                setting_row(
                    "Font size",
                    row![
                        text(format!("{} px", appearance.font_size)).size(12),
                        slider(11.0..=26.0, f32::from(appearance.font_size), |value| {
                            Message::FontSizeChanged(value)
                        })
                        .width(180),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                ),
                setting_row(
                    "Interface scale",
                    row![
                        text(format!("{:.2}×", appearance.ui_scale)).size(12),
                        slider(0.8..=2.0, appearance.ui_scale, Message::ScaleChanged).width(180),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                ),
            ]
            .spacing(6),
        ),
        section(
            palette,
            "Layout",
            column![
                check("Compact mode", appearance.compact, Message::CompactChanged),
                setting_row(
                    "Button spacing",
                    row![
                        text(format!("{} px", appearance.button_spacing)).size(12),
                        slider(2.0..=14.0, f32::from(appearance.button_spacing), |value| {
                            Message::SpacingChanged(value)
                        })
                        .width(180),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                ),
            ]
            .spacing(6),
        ),
    ]
    .spacing(2)
    .into()
}

fn calculator(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let settings = &state.config.calculator;

    let modes = segmented(
        CalculatorMode::all()
            .iter()
            .map(|mode| (*mode, mode.label(), Message::DefaultModeChanged(*mode))),
        settings.default_mode,
        palette,
    );
    let rounding = segmented(
        RoundingMode::all()
            .iter()
            .map(|mode| (*mode, mode.label(), Message::RoundingChanged(*mode))),
        settings.rounding,
        palette,
    );
    let angles = segmented(
        AngleMode::all()
            .iter()
            .map(|mode| (*mode, mode.label(), Message::AngleChanged(*mode))),
        settings.angle,
        palette,
    );
    let separators = segmented(
        [
            ('.', ".", Message::DecimalSeparatorChanged(".".to_owned())),
            (',', ",", Message::DecimalSeparatorChanged(",".to_owned())),
        ],
        settings.decimal_separator_char(),
        palette,
    );
    let notations = segmented(
        ScientificNotation::all().iter().map(|notation| {
            (
                *notation,
                notation.label(),
                Message::NotationChanged(*notation),
            )
        }),
        settings.notation,
        palette,
    );

    column![
        section(palette, "Default mode", setting_row("On startup", modes)),
        section(
            palette,
            "Numbers",
            column![
                setting_row(
                    "Decimal precision",
                    row![
                        text(format!("{} places", settings.precision)).size(12),
                        slider(0.0..=28.0, settings.precision as f32, |value| {
                            Message::PrecisionChanged(value)
                        })
                        .width(180),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                ),
                setting_row("Rounding", rounding),
                setting_row("Decimal separator", separators),
                check(
                    "Thousands separator",
                    settings.thousands_separator,
                    Message::GroupingChanged
                ),
            ]
            .spacing(6),
        ),
        section(
            palette,
            "Scientific",
            column![
                setting_row("Angle unit", angles),
                setting_row("Scientific notation", notations),
            ]
            .spacing(6),
        ),
    ]
    .spacing(2)
    .into()
}

fn general(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let general = &state.config.general;
    let startup = check(
        "Launch on system startup",
        general.launch_on_startup,
        Message::StartupChanged,
    );

    column![
        section(
            palette,
            "Window",
            column![
                check(
                    "Always on top",
                    general.always_on_top,
                    Message::AlwaysOnTopChanged
                ),
                check(
                    "Remember window size",
                    general.remember_size,
                    Message::RememberSizeChanged
                ),
                check(
                    "Remember window position",
                    general.remember_position,
                    Message::RememberPositionChanged
                ),
            ]
            .spacing(6),
        ),
        section(
            palette,
            "Data",
            column![
                check(
                    "Save calculation history",
                    general.save_history,
                    Message::SaveHistoryChanged
                ),
                check(
                    "Restore previous calculator mode",
                    general.restore_mode,
                    Message::RestoreModeChanged
                ),
                if crate::platform::startup_supported() {
                    startup
                } else {
                    text("Launch on startup is unavailable on this platform")
                        .size(12)
                        .into()
                },
            ]
            .spacing(6),
        ),
    ]
    .spacing(2)
    .into()
}

fn about(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let logo = icon::view::<Message>(Icon::Calculator, 56, palette.accent_text);

    column![
        row![logo, column![
            text(APP_NAME).size(22),
            text(APP_SLOGAN).size(13).color(palette.muted),
        ]
        .spacing(4)]
        .spacing(14)
        .align_y(Alignment::Center),
        section(palette,
            "Application",
            column![
                setting_row("Version", text(APP_VERSION).size(13)),
                setting_row("Organization", text("Softfern").size(13)),
                setting_row(
                    "Repository",
                    label_button(
                        "github.com/Softfern/Softfern-Calc",
                        Some(Icon::Github),
                        palette,
                        Kind::Secondary,
                        Some(Message::OpenRepository),
                    ),
                ),
            ]
            .spacing(6),
        ),
        section(palette,
            "Licenses",
            column![
                text("Softfern Calc is free and open-source software licensed under the MIT License.")
                    .size(13),
                text("Icons: Hugeicons Stroke Rounded (free), MIT License. Hugeicons is a trademark of Hugeicons.")
                    .size(13),
                text("Third-party dependency licenses are listed in THIRD_PARTY_LICENSES.md in the repository.")
                    .size(13)
                    .color(palette.muted),
                row![
                    icon_button(
                        Icon::Info,
                        "Open the project repository for license files",
                        14,
                        palette,
                        Kind::Ghost,
                        Some(Message::OpenRepository),
                    ),
                    text("No telemetry, analytics, accounts or internet connection required.")
                        .size(12)
                        .color(palette.muted),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(6),
        ),
        text(format!("Repository: {REPOSITORY_URL}"))
            .size(11)
            .color(palette.muted),
    ]
    .spacing(6)
    .into()
}
