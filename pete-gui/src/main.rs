use chat::Chat;
use gpui_kit::component::{Theme, set_locale};
use gpui_kit::init;
use gpui_kit::{AppContext, SharedString, WindowOptions, application, assets, open_window};
use gpui_kit::{KeyBinding, component as gpui_component};
use pete_core::PeteError;
use rust_i18n::t;

mod chat;
mod settings;

rust_i18n::i18n!("locales", fallback = "en");

enum GuiError {
    Settings,
    Pete(PeteError),
}

impl From<PeteError> for GuiError {
    fn from(error: PeteError) -> Self {
        Self::Pete(error)
    }
}

impl GuiError {
    fn message(&self) -> SharedString {
        match self {
            Self::Settings => t!("error.settings"),
            Self::Pete(PeteError::Connection) => t!("error.connection"),
            Self::Pete(PeteError::ModelNotFound) => t!("error.model_not_found"),
            Self::Pete(PeteError::Timeout) => t!("error.timeout"),
            Self::Pete(PeteError::Database) => t!("error.database"),
            Self::Pete(PeteError::Initialization) => t!("error.initialization"),
        }
        .into()
    }
}

fn main() {
    rust_i18n::extend!(gpui_component);
    gpui_kit::actions!(pete, [ZoomIn, ZoomOut, ResetZoom]);
    match sys_locale::get_locale() {
        Some(locale) if locale.starts_with("ja") => set_locale("ja"),
        _ => set_locale("en"),
    }

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        cx.bind_keys([
            KeyBinding::new("cmd-=", ZoomIn, None),
            KeyBinding::new("cmd--", ZoomOut, None),
            KeyBinding::new("cmd-0", ResetZoom, None),
        ]);
        cx.on_action(|_: &ZoomIn, cx| {
            settings::set_font_size(Theme::global(cx).font_size.as_f32() + 1., cx)
        });
        cx.on_action(|_: &ZoomOut, cx| {
            settings::set_font_size(Theme::global(cx).font_size.as_f32() - 1., cx)
        });
        cx.on_action(|_: &ResetZoom, cx| settings::set_font_size(settings::DEFAULT_FONT_SIZE, cx));

        let (window, chat) = open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Chat::new(window, cx))
        })
        .expect("Failed to open window");

        window
            .update(cx, |_, window, cx| {
                chat.update(cx, |chat, cx| chat.start(window, cx))
            })
            .expect("Failed to start");
    });
}
