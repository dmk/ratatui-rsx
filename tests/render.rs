use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Constraint::*, Layout, Rect},
    widgets::Paragraph,
};
use ratatui_rsx::view;

struct Title;
struct TitleProps<'a> {
    text: &'a str,
}

impl Title {
    fn render(&mut self, frame: &mut Frame, area: Rect, props: TitleProps<'_>) {
        frame.render_widget(Paragraph::new(props.text), area);
    }
}

#[test]
fn nested_view_matches_handwritten_layout() {
    let title = String::from("Results");
    for (width, height) in [(60, 12), (16, 4), (4, 1)] {
        let mut expected = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut actual = Terminal::new(TestBackend::new(width, height)).unwrap();
        expected
            .draw(|frame| {
                let [top, body] = Layout::vertical([Length(1), Min(1)]).areas(frame.area());
                let [left, right] = Layout::horizontal([Length(5), Fill(1)])
                    .spacing(1)
                    .areas(body);
                frame.render_widget(Paragraph::new(title.as_str()), top);
                frame.render_widget(Paragraph::new("Item"), left);
                frame.render_widget(Paragraph::new("Details"), right);
            })
            .unwrap();
        actual
            .draw(|frame| {
                let area = frame.area();
                view! { frame, area,
                    <Column>
                        <Title height={1} text={&title} />
                        <Row min_height={1} gap={1}>
                            <Widget width={5} value={Paragraph::new("Item")} />
                            <Widget fill={1} value={Paragraph::new("Details")} />
                        </Row>
                    </Column>
                }
            })
            .unwrap();
        assert_eq!(expected.backend().buffer(), actual.backend().buffer());
    }
}
