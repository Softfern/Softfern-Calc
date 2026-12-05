//! Centralised Hugeicons loader.
//!
//! Every icon is a locally bundled Hugeicons Stroke Rounded SVG (MIT).
//! Icons are embedded as bytes and cached by Iced via `Handle::from_memory`;
//! the application never fetches an icon from the network.

use iced::widget::svg::{Handle, Style};
use iced::{Color, Element};

macro_rules! icon_set {
    ($(($variant:ident, $file:literal)),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($variant),*
        }

        impl Icon {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            pub fn handle(self) -> Handle {
                match self {
                    $(Self::$variant => Handle::from_memory(
                        include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/assets/icons/hugeicons/",
                            $file
                        )).as_slice()
                    )),*
                }
            }

            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => stringify!($variant)),* }
            }
        }
    };
}

icon_set![
    (Add, "add-01.svg"),
    (Alert, "alert-circle.svg"),
    (ArrowDown, "arrow-down-01.svg"),
    (ArrowLeftRight, "arrow-left-right.svg"),
    (ArrowUp, "arrow-up-01.svg"),
    (BarChart, "bar-chart.svg"),
    (BringToFront, "bring-to-front.svg"),
    (Calculator, "calculator.svg"),
    (CalculatorSmall, "calculator-01.svg"),
    (Cancel, "cancel-01.svg"),
    (Chart, "chart-01.svg"),
    (Check, "check.svg"),
    (ChevronDown, "chevron-down.svg"),
    (ChevronLeft, "chevron-left.svg"),
    (ChevronRight, "chevron-right.svg"),
    (ChevronUp, "chevron-up.svg"),
    (Computer, "computer.svg"),
    (Copy, "copy.svg"),
    (Cross, "cross.svg"),
    (Database, "database-01.svg"),
    (Delete, "delete-01.svg"),
    (Divide, "divide.svg"),
    (Download, "download-01.svg"),
    (Exchange, "exchange-01.svg"),
    (Function, "function.svg"),
    (Github, "github.svg"),
    (History, "history.svg"),
    (Info, "information-circle.svg"),
    (Keyboard, "keyboard.svg"),
    (Lock, "lock.svg"),
    (Math, "math.svg"),
    (Minus, "minus.svg"),
    (Moon, "moon.svg"),
    (Palette, "palette.svg"),
    (Percent, "percent.svg"),
    (Pin, "pin.svg"),
    (Refresh, "refresh.svg"),
    (Ruler, "ruler.svg"),
    (Scale, "scale.svg"),
    (Search, "search-01.svg"),
    (Settings, "settings-01.svg"),
    (Square, "square-01.svg"),
    (Sun, "sun-01.svg"),
    (Thermometer, "thermometer.svg"),
    (Trash, "trash.svg"),
    (Undo, "undo-02.svg"),
    (Upload, "upload-01.svg"),
];

/// Renders a theme-aware icon at `size` logical pixels.
pub fn view<'a, Message>(icon: Icon, size: u16, color: Color) -> Element<'a, Message> {
    iced::widget::svg(icon.handle())
        .width(f32::from(size))
        .height(f32::from(size))
        .style(move |_theme, _status| Style { color: Some(color) })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_icon_is_distinct_and_embedded() {
        let mut names = HashSet::new();
        for icon in Icon::ALL {
            assert!(names.insert(icon.name()));
            assert_eq!(
                icon.handle(),
                icon.handle(),
                "handles are cached by content"
            );
        }
    }

    #[test]
    fn bundled_icons_use_the_free_stroke_rounded_style() {
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons/hugeicons");
        let mut count = 0;
        for entry in std::fs::read_dir(directory).expect("icon assets") {
            let path = entry.expect("icon entry").path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("svg") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("readable SVG");
            assert!(
                source.contains("stroke-width=\"1.5\""),
                "{}",
                path.display()
            );
            count += 1;
        }
        assert!(count >= Icon::ALL.len());
    }
}
