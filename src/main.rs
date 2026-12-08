//! Softfern Calc executable entry point.

use iced::Program;
use tracing::Level;

struct SoftfernProgram;

impl Program for SoftfernProgram {
    type State = softfern_calc::app::AppState;
    type Message = softfern_calc::app::Message;
    type Theme = iced::Theme;
    type Renderer = iced::Renderer;
    type Executor = iced::executor::Default;

    fn name() -> &'static str {
        "softfern-calc"
    }

    fn settings(&self) -> iced::Settings {
        iced::Settings {
            default_font: iced::Font::DEFAULT,
            ..iced::Settings::default()
        }
    }

    fn window(&self) -> Option<iced::window::Settings> {
        Some(main_window_settings())
    }

    fn boot(&self) -> (Self::State, iced::Task<Self::Message>) {
        softfern_calc::app::boot()
    }

    fn update(&self, state: &mut Self::State, message: Self::Message) -> iced::Task<Self::Message> {
        softfern_calc::app::update(state, message)
    }

    fn view<'a>(
        &self,
        state: &'a Self::State,
        window: iced::window::Id,
    ) -> iced::Element<'a, Self::Message, Self::Theme, Self::Renderer> {
        softfern_calc::app::view(state, window)
    }

    fn title(&self, state: &Self::State, window: iced::window::Id) -> String {
        softfern_calc::app::title(state, window)
    }

    fn theme(&self, state: &Self::State, _window: iced::window::Id) -> Option<Self::Theme> {
        Some(state.iced_theme())
    }

    fn scale_factor(&self, _state: &Self::State, _window: iced::window::Id) -> f32 {
        // Softfern UI applies interface scaling to typography, spacing and
        // controls. Scaling the whole window as well would double-apply it.
        1.0
    }

    fn subscription(&self, state: &Self::State) -> iced::Subscription<Self::Message> {
        softfern_calc::app::subscription(state)
    }
}

fn main() -> Result<(), iced_winit::Error> {
    let log =
        softfern_calc::log_path().unwrap_or_else(|_| std::path::PathBuf::from("softfern-calc.log"));
    let parent = log.parent().unwrap_or(std::path::Path::new("."));
    let name = log
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("softfern-calc.log");
    let appender = tracing_appender::rolling::never(parent, name);
    let (writer, _guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_writer(writer)
        .with_ansi(false)
        .init();
    tracing::info!(
        "Starting {} {}",
        softfern_calc::APP_NAME,
        softfern_calc::APP_VERSION
    );

    iced_winit::run(SoftfernProgram)
}

fn main_window_settings() -> iced::window::Settings {
    let config = softfern_calc::config::Config::load();
    let rgba = softfern_calc::platform::app_icon(256);
    iced::window::Settings {
        size: iced::Size::new(config.general.window_width, config.general.window_height),
        min_size: Some(iced::Size::new(600.0, 420.0)),
        position: iced::window::Position::Centered,
        icon: iced::window::icon::from_rgba(rgba, 256, 256).ok(),
        ..iced::window::Settings::default()
    }
}
