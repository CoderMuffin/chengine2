use super::*;
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, SharedString,
    Styled, TaskExt, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;
 
pub struct WindowBoardDisplay {
    text: SharedString,
}
 
impl Render for WindowBoardDisplay {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0x505050))
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", self.text))
    }
}

impl BoardDisplay for WindowBoardDisplay {
    fn get_command(&mut self, board: &Board, color: Color) -> BoardDriverCommand {
        todo!()
    }

    fn set_board(&mut self, board: &Board, info: BoardDisplayInfo) {
        todo!()
    }

    fn send_feedback(&mut self, feedback: &str) {
        todo!()
    }
}

impl WindowBoardDisplay {
    pub fn new() {
        application()
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(|cx: &mut App| {
                let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    |_, cx| {
                        cx.new(|_| HelloWorld {
                            text: "World".into(),
                        })
                    },
                )
                .detach_and_log_err(cx);
                cx.activate(true);
            });
    }
}
