//! Settings and About, composed from the shared Softfern UI components.

use iced::widget::{Space, column, container, row, slider};
use iced::{Alignment, Element, Length};
use softfern_core::about_info;
use softfern_ui::components::text as ui_text;
use softfern_ui::theme::{ControlSize, Space as Gap, Theme};
use softfern_ui::{
    ButtonVariant, Icon, about_page, button, dropdown, icon_button, setting_row, settings_page,
    settings_section, switch, text_input,
};

use crate::app::{Message, SettingsTab};
use crate::calculator::{AngleMode, RoundingMode, ScientificNotation};
use crate::config::{CalculatorMode, ThemeMode};
use crate::ui::components::controls::segmented;
use crate::ui::theme as app_theme;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();

    let tabs = segmented(
        &theme,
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
    );

    let header = softfern_ui::toolbar(
        &theme,
        row![
            icon_button(&theme, Icon::ChevronLeft)
                .tooltip("Back to calculator (Esc)")
                .on_press(Message::CloseSettings),
            ui_text::title(&theme, "Settings"),
            Space::new().width(Length::Fill),
            tabs,
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center)
        .width(Length::Fill),
    );

    let content: Element<'_, Message> = match state.settings_tab {
        SettingsTab::Appearance => settings_page(
            &theme,
            "Appearance",
            "Choose how Softfern Calc looks and feels.",
            appearance(state, &theme),
        ),
        SettingsTab::Calculator => settings_page(
            &theme,
            "Calculator",
            "Set defaults for numbers, angles and startup behavior.",
            calculator(state, &theme),
        ),
        SettingsTab::General => settings_page(
            &theme,
            "General",
            "Control window behavior, local history and startup.",
            general(state, &theme),
        ),
        SettingsTab::About => about(&theme),
    };

    column![header, content]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn appearance<'a>(state: &'a crate::app::AppState, theme: &Theme) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let appearance = &state.config.appearance;

    let modes = segmented(
        theme,
        ThemeMode::all()
            .iter()
            .map(|mode| (*mode, mode.label(), Message::ThemeChanged(*mode))),
        appearance.theme,
    );

    let presets = [
        ("#2F7044", "Fern"),
        ("#3E6E9E", "Blue"),
        ("#A66B32", "Amber"),
        ("#76559B", "Violet"),
        ("#5A6660", "Slate"),
    ];
    let preset = |hex: &str, name: &str| {
        let selected = appearance.accent.eq_ignore_ascii_case(hex);
        button(theme, name)
            .variant(if selected {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Small)
            .on_press(Message::AccentChanged(hex.to_owned()))
    };

    let accent_swatch = container(Space::new())
        .width(Length::Fixed(18.0 * theme.scale))
        .height(Length::Fixed(18.0 * theme.scale))
        .style({
            let accent = crate::config::parse_color(&appearance.accent);
            move |_iced_theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(accent)),
                border: iced::Border {
                    color: palette.border_strong,
                    width: 1.0,
                    radius: 999.0.into(),
                },
                ..iced::widget::container::Style::default()
            }
        });

    let accent_input = text_input(theme, "#RRGGBB", &state.accent_input)
        .on_input(Message::AccentChanged)
        .width(Length::Fixed(130.0 * theme.scale));

    let accent_rows = column![
        row![
            accent_swatch,
            preset(presets[0].0, presets[0].1),
            preset(presets[1].0, presets[1].1),
            preset(presets[2].0, presets[2].1),
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center),
        row![
            preset(presets[3].0, presets[3].1),
            preset(presets[4].0, presets[4].1),
            accent_input,
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center),
    ]
    .spacing(theme.space(Gap::Sm));

    settings_page_content(
        theme,
        vec![
            settings_section(
                theme,
                "Theme",
                "Use light or dark colors, or follow the operating system.",
                setting_row(
                    theme,
                    "Color mode",
                    "The window and all shared components update immediately.",
                    modes,
                ),
            ),
            settings_section(
                theme,
                "Accent",
                "Fern green is the default. Choose a preset or enter any hex color.",
                accent_rows,
            ),
            settings_section(
                theme,
                "Typography and scale",
                "Text remains readable and controls grow with the interface.",
                column![
                    slider_row(
                        theme,
                        "Font size",
                        format!("{} px", appearance.font_size),
                        slider(
                            11.0..=26.0,
                            f32::from(appearance.font_size),
                            Message::FontSizeChanged
                        )
                        .width(Length::Fixed(190.0 * theme.scale))
                        .style(app_theme::slider_style(theme)),
                    ),
                    slider_row(
                        theme,
                        "Interface scale",
                        format!("{:.2}×", appearance.ui_scale),
                        slider(0.8..=2.0, appearance.ui_scale, Message::ScaleChanged)
                            .width(Length::Fixed(190.0 * theme.scale))
                            .style(app_theme::slider_style(theme)),
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
            settings_section(
                theme,
                "Layout",
                "Compact mode tightens spacing for smaller windows.",
                column![
                    setting_row(
                        theme,
                        "Compact mode",
                        "Reduces spacing between calculator keys.",
                        switch(theme, appearance.compact, "").on_toggle(Message::CompactChanged),
                    ),
                    slider_row(
                        theme,
                        "Key spacing",
                        format!("{} px", appearance.button_spacing),
                        slider(
                            2.0..=14.0,
                            f32::from(appearance.button_spacing),
                            Message::SpacingChanged,
                        )
                        .width(Length::Fixed(190.0 * theme.scale))
                        .style(app_theme::slider_style(theme)),
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
            settings_section(
                theme,
                "Accessibility",
                "Preferences apply to the whole interface.",
                column![
                    setting_row(
                        theme,
                        "Reduce motion",
                        "Removes non-essential animation durations.",
                        switch(theme, state.config.accessibility.reduced_motion, "",)
                            .on_toggle(Message::ReducedMotionChanged),
                    ),
                    setting_row(
                        theme,
                        "High contrast",
                        "Strengthens borders and removes muted text.",
                        switch(theme, state.config.accessibility.high_contrast, "")
                            .on_toggle(Message::HighContrastChanged),
                    ),
                    setting_row(
                        theme,
                        "Larger text",
                        "Increases every text role by 15 percent.",
                        switch(theme, state.config.accessibility.large_text, "")
                            .on_toggle(Message::LargeTextChanged),
                    ),
                    setting_row(
                        theme,
                        "Visible focus",
                        "Shows a focus ring on inputs and controls that support it.",
                        switch(theme, state.config.accessibility.focus_visible, "")
                            .on_toggle(Message::FocusVisibleChanged),
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
        ],
    )
}

fn calculator<'a>(state: &'a crate::app::AppState, theme: &Theme) -> Element<'a, Message> {
    let settings = &state.config.calculator;

    let default_mode = dropdown(
        theme,
        CalculatorMode::all().to_vec(),
        Some(settings.default_mode),
        Message::DefaultModeChanged,
    )
    .width(Length::Fixed(170.0 * theme.scale));

    let rounding = dropdown(
        theme,
        RoundingMode::all().to_vec(),
        Some(settings.rounding),
        Message::RoundingChanged,
    )
    .width(Length::Fixed(180.0 * theme.scale));

    let angle = dropdown(
        theme,
        AngleMode::all().to_vec(),
        Some(settings.angle),
        Message::AngleChanged,
    )
    .width(Length::Fixed(150.0 * theme.scale));

    let notation = dropdown(
        theme,
        ScientificNotation::all().to_vec(),
        Some(settings.notation),
        Message::NotationChanged,
    )
    .width(Length::Fixed(150.0 * theme.scale));

    let separators = segmented(
        theme,
        [
            ('.', ".", Message::DecimalSeparatorChanged(".".to_owned())),
            (',', ",", Message::DecimalSeparatorChanged(",".to_owned())),
        ],
        settings.decimal_separator_char(),
    );

    settings_page_content(
        theme,
        vec![
            settings_section(
                theme,
                "Default mode",
                "Choose which calculator opens when Softfern Calc starts.",
                setting_row(
                    theme,
                    "On startup",
                    "Only used when Restore previous calculator mode is enabled.",
                    default_mode,
                ),
            ),
            settings_section(
                theme,
                "Numbers",
                "Control precision and how results are formatted.",
                column![
                    slider_row(
                        theme,
                        "Decimal precision",
                        format!("{} places", settings.precision),
                        slider(
                            0.0..=28.0,
                            settings.precision as f32,
                            Message::PrecisionChanged
                        )
                        .width(Length::Fixed(190.0 * theme.scale))
                        .style(app_theme::slider_style(theme)),
                    ),
                    setting_row(
                        theme,
                        "Rounding",
                        "Applied when a result has more digits than the precision.",
                        rounding,
                    ),
                    setting_row(
                        theme,
                        "Decimal separator",
                        "Display only; input accepts both separators.",
                        separators,
                    ),
                    setting_row(
                        theme,
                        "Thousands separator",
                        "Groups digits for easier reading.",
                        switch(theme, settings.thousands_separator, "")
                            .on_toggle(Message::GroupingChanged),
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
            settings_section(
                theme,
                "Scientific",
                "Angles and notation for the scientific calculator.",
                column![
                    setting_row(
                        theme,
                        "Angle unit",
                        "Used by trigonometric functions and angle conversions.",
                        angle,
                    ),
                    setting_row(
                        theme,
                        "Scientific notation",
                        "Choose when very large or small results use exponents.",
                        notation,
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
        ],
    )
}

fn general<'a>(state: &'a crate::app::AppState, theme: &Theme) -> Element<'a, Message> {
    let general = &state.config.general;

    let startup: Element<'_, Message> = if crate::platform::startup_supported() {
        switch(theme, general.launch_on_startup, "")
            .on_toggle(Message::StartupChanged)
            .into()
    } else {
        ui_text::caption(theme, "Unavailable on this platform").into()
    };

    settings_page_content(
        theme,
        vec![
            settings_section(
                theme,
                "Window",
                "Keep Softfern Calc where you need it.",
                column![
                    setting_row(
                        theme,
                        "Always on top",
                        "Keeps the calculator above other windows.",
                        switch(theme, general.always_on_top, "")
                            .on_toggle(Message::AlwaysOnTopChanged),
                    ),
                    setting_row(
                        theme,
                        "Remember window size",
                        "Restores the last window size on launch.",
                        switch(theme, general.remember_size, "")
                            .on_toggle(Message::RememberSizeChanged),
                    ),
                    setting_row(
                        theme,
                        "Remember window position",
                        "Restores the last window position on launch.",
                        switch(theme, general.remember_position, "")
                            .on_toggle(Message::RememberPositionChanged),
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
            settings_section(
                theme,
                "History and startup",
                "Your data stays on this computer.",
                column![
                    setting_row(
                        theme,
                        "Save calculation history",
                        "When disabled, new results are not written to disk.",
                        switch(theme, general.save_history, "")
                            .on_toggle(Message::SaveHistoryChanged),
                    ),
                    setting_row(
                        theme,
                        "Restore previous calculator mode",
                        "Reopens the mode you used last.",
                        switch(theme, general.restore_mode, "")
                            .on_toggle(Message::RestoreModeChanged),
                    ),
                    setting_row(
                        theme,
                        "Launch on system startup",
                        "Starts Softfern Calc when you sign in.",
                        startup,
                    ),
                ]
                .spacing(theme.space(Gap::Sm)),
            ),
            settings_section(
                theme,
                "Privacy",
                "No account is required and nothing leaves this device.",
                ui_text::body(
                    theme,
                    "Softfern Calc has no telemetry, analytics, advertising or update checks. \
                 Settings and history are stored locally.",
                )
                .color(theme.ui_palette().text_secondary),
            ),
        ],
    )
}

fn about<'a>(theme: &Theme) -> Element<'a, Message> {
    let info = about_info(&crate::metadata());
    let about = about_page(theme, &info);

    let footer = container(
        row![
            ui_text::caption(
                theme,
                format!(
                    "Powered by Softfern Core {} and Softfern UI.",
                    softfern_core::VERSION,
                ),
            ),
            Space::new().width(Length::Fill),
            button(theme, "Open repository")
                .icon(Icon::ExternalLink)
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Small)
                .on_press(Message::OpenRepository),
        ]
        .spacing(theme.space(Gap::Sm))
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([theme.space(Gap::Md), theme.space(Gap::Xl)])
    .style({
        let footer_theme = theme.clone();
        move |_iced_theme| softfern_ui::styles::page(&footer_theme)
    });

    column![container(about).height(Length::Fill), footer]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn settings_page_content<'a>(
    theme: &Theme,
    sections: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut content = column![].width(Length::Fill);
    for section in sections {
        content = content.push(section);
    }
    content.spacing(theme.space(Gap::Xl)).into()
}

fn slider_row<'a>(
    theme: &Theme,
    title: &'static str,
    value: String,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        column![ui_text::body(theme, title), ui_text::caption(theme, value),]
            .spacing(theme.space(Gap::Xs))
            .width(Length::Fill),
        control.into(),
    ]
    .spacing(theme.space(Gap::Lg))
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}
