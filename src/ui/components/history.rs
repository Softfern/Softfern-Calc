//! Collapsible, searchable calculation history panel.

use iced::widget::{button, column, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

use crate::app::Message;
use crate::themes::{ButtonKind, button_style, text_input_style};
use crate::ui::components::button::icon_button;
use crate::ui::components::icon::Icon;
use crate::utils::shorten;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let size = state.config.appearance.font_size;

    let search = text_input("Search history", &state.history_search)
        .on_input(Message::HistorySearchChanged)
        .padding(if palette.compact { 6 } else { 8 })
        .size(f32::from(size) - 1.0)
        .style(move |_theme, status: iced::widget::text_input::Status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    let actions = row![
        icon_button(
            Icon::Download,
            "Export history as JSON",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::ExportHistory),
        ),
        icon_button(
            Icon::Trash,
            "Clear all history",
            14,
            palette,
            ButtonKind::Danger,
            if state.history.entries.is_empty() {
                None
            } else {
                Some(Message::ClearHistory)
            },
        ),
        icon_button(
            Icon::Cross,
            "Close history panel (Ctrl+H)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::ToggleHistory),
        ),
    ]
    .spacing(2);

    let header = column![search, actions]
        .spacing(6)
        .padding(crate::themes::pad(10, 10, 6, 10));

    let mut entries = column![]
        .spacing(4)
        .padding(crate::themes::pad(0, 8, 10, 8));
    let found: Vec<_> = state.history.search(&state.history_search).collect();
    if found.is_empty() {
        entries = entries.push(
            text(if state.history.entries.is_empty() {
                "No calculations yet."
            } else {
                "No matching entries."
            })
            .size(12)
            .color(palette.muted),
        );
    }
    for entry in found {
        let expression = shorten(&entry.expression, 28);
        let result = shorten(&entry.result, 28);
        let entry_id = entry.id.clone();
        let reuse = entry.expression.clone();
        let copy = entry.result.clone();

        let reuse_button = button(
            column![
                text(expression).size(12).color(palette.muted),
                row![
                    text(result).size(14).color(palette.text),
                    text(entry.time_label()).size(10).color(palette.muted),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(2),
        )
        .on_press(Message::ReuseEntry(reuse))
        .width(Length::FillPortion(1))
        .padding([7, 8])
        .style(move |_theme, status| button_style(palette, ButtonKind::Ghost, status, 6.0));

        let copy_button = icon_button(
            Icon::Copy,
            "Copy result",
            13,
            palette,
            ButtonKind::Ghost,
            Some(Message::CopyText(copy)),
        );
        let delete_button = icon_button(
            Icon::Delete,
            "Delete entry",
            13,
            palette,
            ButtonKind::Danger,
            Some(Message::DeleteEntry(entry_id)),
        );

        entries = entries.push(
            row![reuse_button, column![copy_button, delete_button].spacing(2)]
                .spacing(2)
                .align_y(Alignment::Center),
        );
    }

    let list = scrollable(entries).height(Length::Fill).width(Length::Fill);

    // Reuse the back button for a compact "settings" shortcut only when the
    // panel is shown from the settings page; the normal path uses the header.
    let footer = row![
        text(format!("{} entries", state.history.entries.len()))
            .size(11)
            .color(palette.muted),
    ]
    .padding([6, 10]);

    iced::widget::container(column![header, list, footer].height(Length::Fill))
        .width(280)
        .height(Length::Fill)
        .style(move |_theme| crate::themes::surface_style(palette, 8.0))
        .into()
}
