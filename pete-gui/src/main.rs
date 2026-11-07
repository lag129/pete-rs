use chat::Chat;
use gpui_kit::init;
use gpui_kit::{AppContext, WindowOptions, application, assets, open_window};
use pete_core::PeteError;

mod chat;
mod settings;

pub enum GuiError {
    Settings,
    Pete(PeteError),
}

pub fn message(error: &GuiError) -> &'static str {
    match error {
        GuiError::Settings => "設定ファイルを読み書きできませんでした。",
        GuiError::Pete(PeteError::Connection) => "ローカルLLMに接続できませんでした。",
        GuiError::Pete(PeteError::ModelNotFound) => "モデルが見つかりませんでした。",
        GuiError::Pete(PeteError::Timeout) => "応答を待つ間にタイムアウトしました。",
        GuiError::Pete(PeteError::Database) => "会話の履歴にアクセスできませんでした。",
        GuiError::Pete(PeteError::Initialization) => "Peteを起動できませんでした。",
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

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
