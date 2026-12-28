use ratatui::{Frame, layout::Rect};
use ratatui_rsx::{component, view};

#[component]
fn title(text: &str) {
    view! { <Paragraph text={text} /> }
}

fn draw(frame: &mut Frame, area: Rect) {
    view! { frame, area, <Title txet={"title"} /> }
}

fn main() {}
