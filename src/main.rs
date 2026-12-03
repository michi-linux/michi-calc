mod config;
mod engine;
mod theme;

use gpui::{App, AppContext, Context, IntoElement, Render, Window, WindowOptions, div};

struct Root;

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |window, cx| {
            window.set_window_title("Calculator");
            cx.new(|_| Root)
        })
        .expect("open window");
        cx.activate(true);
    });
}
