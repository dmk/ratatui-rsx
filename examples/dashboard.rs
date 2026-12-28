//! Compare the same build monitor in RSX and handwritten Ratatui.
mod support;

use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Gauge, Paragraph},
};
use ratatui_rsx::view;

struct Job {
    label: &'static str,
    percent: u16,
}

impl Job {
    fn height(&self) -> u16 {
        u16::try_from(self.label.lines().count()).unwrap_or(u16::MAX)
    }

    fn gauge(&self) -> Gauge<'static> {
        Gauge::default().percent(self.percent).cyan()
    }
}

const JOBS: &[Job] = &[
    Job {
        label: "format",
        percent: 100,
    },
    Job {
        label: "clippy",
        percent: 100,
    },
    Job {
        label: "tests\n12 / 16",
        percent: 75,
    },
    Job {
        label: "docs",
        percent: 0,
    },
];

fn title() -> Line<'static> {
    Line::from(vec!["build #42".bold(), "   main   /   linux".into()])
}

fn log() -> Paragraph<'static> {
    Paragraph::new("ok   nested layout\nok   borrowed props\n...  narrow terminal")
        .block(Block::bordered().title(" Output "))
}

fn draw(frame: &mut Frame, area: Rect, jobs: &[Job]) {
    view! { frame, area,
        <Column gap={1}>
            <Widget height={1} value={title()} />
            <Row fill={1} gap={1}>
                <Column fill={1} gap={1}>
                    <Paragraph height={1} text={"Jobs".bold()} />
                    {for job in jobs {
                        <Row height={job.height()} gap={1}>
                            <Paragraph width={8} text={job.label} />
                            <Widget fill={1} value={job.gauge()} />
                        </Row>
                    }}
                </Column>
                <Widget fill={2} value={log()} />
            </Row>
        </Column>
    }
}

fn main() {
    support::print(&support::render(64, 12, |frame| {
        draw(frame, frame.area(), JOBS);
    }));
}

#[test]
fn matches_handwritten_dashboard() {
    use ratatui::layout::{Constraint::*, Layout};

    fn handwritten(frame: &mut Frame, area: Rect, jobs: &[Job]) {
        let [header, body] = Layout::vertical([Length(1), Fill(1)])
            .spacing(1)
            .areas(area);
        let [left, right] = Layout::horizontal([Fill(1), Fill(2)])
            .spacing(1)
            .areas(body);
        let constraints =
            std::iter::once(Length(1)).chain(jobs.iter().map(|job| Length(job.height())));
        let slots = Layout::vertical(constraints).spacing(1).split(left);
        frame.render_widget(title(), header);
        frame.render_widget(Paragraph::new("Jobs".bold()), slots[0]);
        for (job, &slot) in jobs.iter().zip(&slots[1..]) {
            let [label, meter] = Layout::horizontal([Length(8), Fill(1)])
                .spacing(1)
                .areas(slot);
            frame.render_widget(Paragraph::new(job.label), label);
            frame.render_widget(job.gauge(), meter);
        }
        frame.render_widget(log(), right);
    }

    for area in [
        Rect::new(0, 0, 64, 12),
        Rect::new(2, 1, 41, 6),
        Rect::new(0, 0, 3, 1),
    ] {
        for jobs in [&JOBS[..0], &JOBS[..1], JOBS] {
            assert_eq!(
                support::render(64, 12, |frame| draw(frame, area, jobs)),
                support::render(64, 12, |frame| handwritten(frame, area, jobs)),
                "{area:?}, {} jobs",
                jobs.len(),
            );
        }
    }
}
