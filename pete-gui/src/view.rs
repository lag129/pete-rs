use gpui_kit::{div, Context, IntoElement, Render, Window};

pub struct Pete;

impl Render for Pete {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
