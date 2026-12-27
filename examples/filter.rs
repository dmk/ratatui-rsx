//! Closing the filter returns its row and gap to the event log.
mod support;

use ratatui::Frame;
use ratatui_rsx::view;

const EVENTS: [&str; 4] = [
    "09:10  start",
    "09:11  connect",
    "09:12  cache miss",
    "09:13  cache hit",
];

fn draw(frame: &mut Frame, filter_open: bool) {
    let area = frame.area();
    let (events, summary) = if filter_open {
        (&EVENTS[2..], "2 matching")
    } else {
        (&EVENTS[..], "4 events")
    };
    view! { frame, area,
        <Column gap={1}>
            {if filter_open {
                <Paragraph height={1} text={"/ cache"} />
            }}
            <List fill={1} items={events.iter().copied()} />
            <Paragraph height={1} text={summary} />
        </Column>
    }
}

fn main() {
    for filter_open in [true, false] {
        support::print(&support::render(18, 6, |frame| draw(frame, filter_open)));
        println!();
    }
}

#[test]
fn closing_the_filter_recovers_its_row_and_gap() {
    use ratatui::{
        layout::{Constraint::*, Layout},
        widgets::{List, Paragraph},
    };

    for filter_open in [true, false] {
        let actual = support::render(18, 6, |frame| draw(frame, filter_open));
        let expected = support::render(18, 6, |frame| {
            let area = frame.area();
            if filter_open {
                let [filter, log, summary] = Layout::vertical([Length(1), Fill(1), Length(1)])
                    .spacing(1)
                    .areas(area);
                assert_eq!(log.height, 2);
                frame.render_widget(Paragraph::new("/ cache"), filter);
                frame.render_widget(List::new(EVENTS[2..].iter().copied()), log);
                frame.render_widget(Paragraph::new("2 matching"), summary);
            } else {
                let [log, summary] = Layout::vertical([Fill(1), Length(1)])
                    .spacing(1)
                    .areas(area);
                assert_eq!(log.height, 4);
                frame.render_widget(List::new(EVENTS), log);
                frame.render_widget(Paragraph::new("4 events"), summary);
            }
        });
        assert_eq!(actual, expected);
    }
}
