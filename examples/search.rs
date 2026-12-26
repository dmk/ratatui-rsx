//! Render the proposed showcase's results screen without a network or terminal.
mod support;

use ratatui::{Frame, layout::Rect, widgets::Paragraph};
use ratatui_rsx::view;

struct Profile;
struct ProfileProps<'a> {
    login: &'a str,
    bio: &'a str,
}

impl Profile {
    fn render(&self, frame: &mut Frame, area: Rect, props: ProfileProps<'_>) {
        view! { frame, area,
            <Column>
                <Widget height={1} value={Paragraph::new(props.login)} />
                <Widget fill={1} value={Paragraph::new(props.bio)} />
            </Column>
        }
    }
}

fn draw(frame: &mut Frame, selected: &str) {
    let area = frame.area();
    view! { frame, area,
        <Column gap={1}>
            <Widget height={1} value={Paragraph::new("User search   /ada")} />
            <Row fill={1} gap={2}>
                <Widget width={14} value={Paragraph::new("> ada\n  adaline\n  adam")} />
                <Profile fill={1} login={selected} bio={"Builds terminal tools in Rust."} />
            </Row>
            <Widget height={1} value={Paragraph::new("3 results   |   fixture data")} />
        </Column>
    }
}

fn main() {
    support::print(&support::render(52, 8, |frame| draw(frame, "@ada")));
}
