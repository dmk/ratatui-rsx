//! Render the proposed showcase's results screen without a network or terminal.
mod support;

#[path = "search/profile.rs"]
mod profile;

use profile::{Profile, ProfileProps};
use ratatui::{Frame, layout::Rect};
use ratatui_rsx::view;

const BIO: &str = "Builds terminal tools in Rust.";

fn draw(frame: &mut Frame, area: Rect, selected: &str, bio: &str) {
    view! { frame, area,
        <Column gap={1}>
            <Paragraph height={1} text={"User search   /ada"} />
            <Row fill={1} gap={2}>
                <List width={14} items={["> ada", "  adaline", "  adam"]} />
                <Profile fill={1} login={selected} bio={bio} />
            </Row>
            <Paragraph height={1} text={"3 results   |   fixture data"} />
        </Column>
    }
}

fn main() {
    support::print(&support::render(52, 8, |frame| {
        draw(frame, frame.area(), "ada", BIO);
    }));
}

#[test]
fn matches_handwritten_search() {
    use ratatui::layout::{Constraint::*, Layout};
    use ratatui::widgets::Paragraph;

    fn handwritten(frame: &mut Frame, area: Rect, selected: &str, bio: &str) {
        let [header, body, footer] = Layout::vertical([Length(1), Fill(1), Length(1)])
            .spacing(1)
            .areas(area);
        let [names, profile] = Layout::horizontal([Length(14), Fill(1)])
            .spacing(2)
            .areas(body);
        let [login, bio_area] = Layout::vertical([Length(1), Fill(1)]).areas(profile);
        frame.render_widget(Paragraph::new("User search   /ada"), header);
        frame.render_widget(Paragraph::new("> ada\n  adaline\n  adam"), names);
        frame.render_widget(Paragraph::new(format!("@{selected}")), login);
        frame.render_widget(Paragraph::new(bio), bio_area);
        frame.render_widget(Paragraph::new("3 results   |   fixture data"), footer);
    }

    let selected = String::from("ada");
    let bio = String::from(BIO);
    let cases = [
        (52, 8, Rect::new(0, 0, 52, 8)),
        (30, 6, Rect::new(0, 0, 30, 6)),
        (8, 2, Rect::new(0, 0, 8, 2)),
        (52, 10, Rect::new(2, 1, 24, 8)),
    ];
    for (width, height, area) in cases {
        assert_eq!(
            support::render(width, height, |frame| draw(frame, area, &selected, &bio)),
            support::render(width, height, |frame| handwritten(
                frame, area, &selected, &bio
            ))
        );
    }
}
