//! Compare the same build monitor in RSX and handwritten Ratatui.
mod support;

use ratatui::{
    Frame,
    style::Stylize,
    text::Line,
    widgets::{Block, Gauge, List, Paragraph},
};
use ratatui_rsx::view;

fn title() -> Line<'static> {
    Line::from(vec!["build #42".bold(), "   main   /   linux".into()])
}

fn jobs() -> List<'static> {
    List::new(["+ format", "+ clippy", "> tests", "  docs"])
        .block(Block::bordered().title(" Jobs "))
}

fn progress() -> Gauge<'static> {
    Gauge::default().percent(75).label(" 12 / 16 tests ").cyan()
}

fn log() -> Paragraph<'static> {
    Paragraph::new("ok   nested layout\nok   borrowed props\n...  narrow terminal")
        .block(Block::bordered().title(" Output "))
}

fn draw(frame: &mut Frame) {
    let area = frame.area();
    view! { frame, area,
        <Column gap={1}>
            <Widget height={1} value={title()} />
            <Row fill={1} gap={1}>
                <Widget fill={1} value={jobs()} />
                <Column fill={2}>
                    <Widget height={1} value={progress()} />
                    <Widget fill={1} value={log()} />
                </Column>
            </Row>
        </Column>
    }
}

fn main() {
    support::print(&support::render(55, 8, draw));
}

#[test]
fn matches_handwritten_dashboard() {
    use ratatui::layout::{Constraint::*, Layout};

    fn handwritten(frame: &mut Frame) {
        let [header, body] = Layout::vertical([Length(1), Fill(1)])
            .spacing(1)
            .areas(frame.area());
        let [left, right] = Layout::horizontal([Fill(1), Fill(2)])
            .spacing(1)
            .areas(body);
        let [meter, output] = Layout::vertical([Length(1), Fill(1)]).areas(right);
        frame.render_widget(title(), header);
        frame.render_widget(jobs(), left);
        frame.render_widget(progress(), meter);
        frame.render_widget(log(), output);
    }

    for (width, height) in [(55, 8), (41, 6), (3, 1)] {
        assert_eq!(
            support::render(width, height, draw),
            support::render(width, height, handwritten)
        );
    }
}
