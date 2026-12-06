//! Collapsible, searchable calculation history panel built on Softfern UI.

use iced::widget::{button as iced_button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};
use softfern_ui::components::text as ui_text;
use softfern_ui::theme::{ControlSize, RadiusToken, Space, TextRole, Theme};
use softfern_ui::{ButtonVariant, Icon, empty_state, icon_button, search_bar, sidebar_with_width};

use crate::app::{AppState, Message};
use crate::utils::shorten;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let palette = theme.ui_palette();
    let has_entries = !state.history.entries.is_empty();

    let actions = row![
        icon_button(&theme, Icon::Download)
            .size(ControlSize::Small)
            .tooltip("Export history as JSON")
            .on_press_maybe(has_entries.then_some(Message::ExportHistory)),
        icon_button(&theme, Icon::Trash)
            .size(ControlSize::Small)
            .variant(ButtonVariant::Danger)
            .tooltip("Clear all history")
            .on_press_maybe(has_entries.then_some(Message::ClearHistory)),
        icon_button(&theme, Icon::Close)
            .size(ControlSize::Small)
            .tooltip("Close history panel (Ctrl+H)")
            .on_press(Message::ToggleHistory),
    ]
    .spacing(theme.space(Space::Xs));

    let header = column![
        row![
            ui_text::title(&theme, "History"),
            iced::widget::Space::new().width(Length::Fill),
            actions,
        ]
        .align_y(Alignment::Center),
        search_bar(&theme, &state.history_search)
            .placeholder("Search history")
            .on_input(Message::HistorySearchChanged)
            .on_clear(Message::ClearHistorySearch),
    ]
    .spacing(theme.space(Space::Md))
    .width(Length::Fill);

    let found: Vec<_> = state.history.search(&state.history_search).collect();
    let found_count = found.len();
    let list: Element<'_, Message> = if found.is_empty() {
        empty_state(
            &theme,
            Icon::History,
            if has_entries {
                "No matching calculations"
            } else {
                "No calculations yet"
            },
            if has_entries {
                "Try a different search term."
            } else {
                "Results you calculate will appear here for quick reuse."
            },
            None,
        )
    } else {
        let mut entries = column![]
            .spacing(theme.space(Space::Xs))
            .width(Length::Fill);
        for entry in found {
            let expression = shorten(&entry.expression, 34);
            let result = shorten(&entry.result, 30);
            let entry_id = entry.id.clone();
            let reuse = entry.expression.clone();
            let copy = entry.result.clone();
            let meta = format!("{} · {}", entry.mode, entry.time_label());
            let entry_theme = theme.clone();

            let reuse_button = iced_button(
                column![
                    ui_text::caption(&theme, expression),
                    text(result)
                        .size(theme.font_size(TextRole::Body))
                        .font(theme.font(TextRole::Body))
                        .color(palette.text),
                    ui_text::caption(&theme, meta),
                ]
                .spacing(theme.space(Space::Xs))
                .width(Length::Fill),
            )
            .on_press(Message::ReuseEntry(reuse))
            .width(Length::Fill)
            .padding(theme.space(Space::Sm))
            .style(move |_iced_theme, status| entry_style(&entry_theme, status));

            let entry_actions = column![
                icon_button(&theme, Icon::Copy)
                    .size(ControlSize::Small)
                    .tooltip("Copy result")
                    .on_press(Message::CopyText(copy)),
                icon_button(&theme, Icon::Delete)
                    .size(ControlSize::Small)
                    .variant(ButtonVariant::Danger)
                    .tooltip("Delete entry")
                    .on_press(Message::DeleteEntry(entry_id)),
            ]
            .spacing(theme.space(Space::Xs));

            entries = entries.push(
                row![reuse_button, entry_actions]
                    .spacing(theme.space(Space::Xs))
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
            );
        }
        scrollable(
            container(entries)
                .width(Length::Fill)
                .padding(iced::Padding {
                    top: 0.0,
                    right: theme.space(Space::Md),
                    bottom: 0.0,
                    left: 0.0,
                }),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    };

    let footer = row![
        ui_text::caption(
            &theme,
            format!("{} of {} entries", found_count, state.history.entries.len())
        ),
        iced::widget::Space::new().width(Length::Fill),
        ui_text::caption(&theme, "Ctrl+H toggles this panel"),
    ]
    .spacing(theme.space(Space::Sm))
    .width(Length::Fill);

    let body = column![header, list, footer]
        .spacing(theme.space(Space::Md))
        .height(Length::Fill)
        .width(Length::Fill);

    sidebar_with_width(
        &theme,
        300.0 * theme.scale,
        container(body).height(Length::Fill),
    )
    .into()
}

fn entry_style(theme: &Theme, status: iced_button::Status) -> iced_button::Style {
    let palette = theme.ui_palette();
    let background = match status {
        iced_button::Status::Hovered => palette.surface_hover,
        iced_button::Status::Pressed => palette.surface_active,
        iced_button::Status::Active | iced_button::Status::Disabled => iced::Color::TRANSPARENT,
    };

    iced_button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: palette.text,
        border: iced::Border {
            color: iced::Color::TRANSPARENT,
            width: 0.0,
            radius: theme.radius(RadiusToken::Md).into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}
