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

#[test]
fn matches_handwritten_search() {
    use ratatui::layout::{Constraint::*, Layout};

    fn handwritten(frame: &mut Frame, selected: &str) {
        let [header, body, footer] = Layout::vertical([Length(1), Fill(1), Length(1)])
            .spacing(1)
            .areas(frame.area());
        let [names, profile] = Layout::horizontal([Length(14), Fill(1)])
            .spacing(2)
            .areas(body);
        let [login, bio] = Layout::vertical([Length(1), Fill(1)]).areas(profile);
        frame.render_widget(Paragraph::new("User search   /ada"), header);
        frame.render_widget(Paragraph::new("> ada\n  adaline\n  adam"), names);
        frame.render_widget(Paragraph::new(selected), login);
        frame.render_widget(Paragraph::new("Builds terminal tools in Rust."), bio);
        frame.render_widget(Paragraph::new("3 results   |   fixture data"), footer);
    }

    let selected = String::from("@ada");
    for (width, height) in [(52, 8), (30, 6), (8, 2)] {
        assert_eq!(
            support::render(width, height, |frame| draw(frame, &selected)),
            support::render(width, height, |frame| handwritten(frame, &selected))
        );
    }
}
