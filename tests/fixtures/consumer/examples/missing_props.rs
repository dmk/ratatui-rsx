use ratatui::{Frame, layout::Rect};
use ratatui_rsx::view;

mod panes {
    #[ratatui_rsx::component]
    pub(super) fn title(text: &str) {
        view! { <Paragraph text={text} /> }
    }
}

use panes::Title;

fn draw(frame: &mut Frame, area: Rect) {
    view! { frame, area, <Title text={"title"} /> }
}

fn main() {}
