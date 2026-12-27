use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Constraint::*, Layout, Rect},
    widgets::Paragraph,
};
use ratatui_rsx::view;

#[test]
fn list_consumes_each_argument_once_and_updates_borrowed_state() {
    use ratatui::style::Style;
    use ratatui::widgets::{List, ListState};

    let mut state = ListState::default().with_selected(Some(2));
    let mut items = Some(vec!["one", "two", "three"].into_iter());
    let mut symbol = Some("> ");
    let mut style = Some(Style::new().cyan());
    let mut borrow = Some(&mut state);
    let mut actual = Terminal::new(TestBackend::new(10, 2)).unwrap();
    actual.draw(|frame| {
        let area = frame.area();
        view! { frame, area,
            <List items={items.take().unwrap()} state={borrow.take().unwrap()}
                highlight_symbol={symbol.take().unwrap()} highlight_style={style.take().unwrap()} />
        }
    }).unwrap();

    let mut expected = Terminal::new(TestBackend::new(10, 2)).unwrap();
    expected
        .draw(|frame| {
            let list = List::new(["one", "two", "three"])
                .highlight_symbol("> ")
                .highlight_style(Style::new().cyan());
            let mut expected_state = ListState::default().with_selected(Some(2));
            frame.render_stateful_widget(list, frame.area(), &mut expected_state);
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
    assert_eq!(state.offset(), 1);
}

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

#[test]
fn conditional_children_choose_once_before_sizing_and_rendering() {
    for (loading, failed, notice, notice_size, conditions) in [
        (true, false, "Loading", Length(1), &["loading?"][..]),
        (false, true, "Failed", Length(2), &["loading?", "failed?"]),
        (false, false, "Ready", Length(1), &["loading?", "failed?"]),
    ] {
        let area = Rect::new(2, 1, 10, 5);
        let mut trace = Vec::new();
        let message = String::from(notice);
        let mut actual = Terminal::new(TestBackend::new(15, 8)).unwrap();
        actual
            .draw(|frame| {
                view! { frame, area,
                    <Column gap={1}>
                        {if { trace.push("loading?"); loading } {
                            <Paragraph height={{ trace.push("notice size"); 1 }}
                                text={{ trace.push("notice text"); message }} />
                        } else if { trace.push("failed?"); failed } {
                            <Paragraph height={{ trace.push("notice size"); 2 }}
                                text={{ trace.push("notice text"); message }} />
                        } else {
                            <Paragraph height={{ trace.push("notice size"); 1 }}
                                text={{ trace.push("notice text"); message }} />
                        }}
                        {if { trace.push("filter?"); false } {
                            <Paragraph height={{ trace.push("hidden size"); 1 }}
                                text={{ trace.push("hidden text"); "hidden" }} />
                        }}
                        <Paragraph fill={{ trace.push("body size"); 1 }}
                            text={{ trace.push("body text"); "Body" }} />
                    </Column>
                }
            })
            .unwrap();

        let mut expected = Terminal::new(TestBackend::new(15, 8)).unwrap();
        expected
            .draw(|frame| {
                let [top, body] = Layout::vertical([notice_size, Fill(1)])
                    .spacing(1)
                    .areas(area);
                frame.render_widget(Paragraph::new(notice), top);
                frame.render_widget(Paragraph::new("Body"), body);
            })
            .unwrap();
        assert_eq!(actual.backend().buffer(), expected.backend().buffer());
        assert_eq!(
            trace,
            [
                conditions,
                &[
                    "filter?",
                    "notice size",
                    "body size",
                    "notice text",
                    "body text"
                ],
            ]
            .concat()
        );
    }
}

#[test]
fn an_all_hidden_layout_draws_nothing() {
    let mut actual = Terminal::new(TestBackend::new(10, 2)).unwrap();
    actual
        .draw(|frame| {
            let area = frame.area();
            let visible = false;
            let evaluate = || -> u16 { panic!("empty layout should skip the gap and child size") };
            let text = || -> &'static str { panic!("an inactive child should skip its props") };
            frame.render_widget(Paragraph::new("Underneath"), area);
            view! { frame, area,
                <Row gap={evaluate()}>
                    {if visible { <Paragraph width={evaluate()} text={text()} /> }}
                </Row>
            }
        })
        .unwrap();
    let mut expected = Terminal::new(TestBackend::new(10, 2)).unwrap();
    expected
        .draw(|frame| frame.render_widget(Paragraph::new("Underneath"), frame.area()))
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
}
