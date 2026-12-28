use ratatui::{Frame, layout::Rect};
use ratatui_rsx::{component, view};

#[component]
fn profile(login: &str, bio: &str) {
    view! { <Paragraph text={format!("{login}: {bio}")} /> }
}

fn draw(frame: &mut Frame, area: Rect, mut bio: String) {
    view! { frame, area,
        <Profile login={&bio}
            bio={{ bio.push('!'); &bio }} />
    }
}

fn main() {}
