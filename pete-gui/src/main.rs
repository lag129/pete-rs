use gpui_kit::init;
use gpui_kit::{application, assets, open_window, AppContext, WindowOptions};
use view::Pete;

mod view;

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Pete))
            .expect("Failed to open window");
    });
}
