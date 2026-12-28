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

#[test]
fn repeated_children_share_a_split_with_optional_and_fixed_siblings() {
    use std::cell::Cell;

    for show_status in [false, true] {
        let mut trace = Vec::new();
        let item_count = Cell::new(0);
        let mut items = Some([(3, String::from("One")), (4, String::from("Two"))]);
        let mut actual = Terminal::new(TestBackend::new(24, 2)).unwrap();
        actual.draw(|frame| {
            let area = Rect::new(1, 1, 22, 1);
            view! { frame, area,
                <Row gap={{ trace.push("gap"); 1 }}>
                    <Paragraph width={{ trace.push("title size"); 5 }} text={"Title"} />
                    {for item in {
                        trace.push("iterator");
                        items.take().unwrap().into_iter().inspect(|_| item_count.set(item_count.get() + 1))
                    } {
                        <Paragraph width={{ trace.push("item size"); item.0 }}
                            text={{ trace.push("item text"); item.1 }} />
                    }}
                    {if { trace.push("status?"); show_status } {
                        <Paragraph width={{ trace.push("status size"); 2 }}
                            text={{ trace.push("status text"); "OK" }} />
                    }}
                    {for _ in 0..1 {
                        <Paragraph fill={1} text={"End"} />
                    }}
                </Row>
            }
        }).unwrap();

        let mut expected = Terminal::new(TestBackend::new(24, 2)).unwrap();
        expected
            .draw(|frame| {
                let area = Rect::new(1, 1, 22, 1);
                let mut children =
                    vec![(Length(5), "Title"), (Length(3), "One"), (Length(4), "Two")];
                if show_status {
                    children.push((Length(2), "OK"));
                }
                children.push((Fill(1), "End"));
                let slots = Layout::horizontal(children.iter().map(|&(size, _)| size))
                    .spacing(1)
                    .split(area);
                for ((_, text), &slot) in children.into_iter().zip(slots.iter()) {
                    frame.render_widget(Paragraph::new(text), slot);
                }
            })
            .unwrap();

        assert_eq!(actual.backend().buffer(), expected.backend().buffer());
        assert!(items.is_none());
        assert_eq!(item_count.get(), 2);
        let mut expected_trace = vec![
            "status?",
            "title size",
            "iterator",
            "item size",
            "item size",
        ];
        if show_status {
            expected_trace.push("status size");
        }
        expected_trace.extend(["gap", "item text", "item text"]);
        if show_status {
            expected_trace.push("status text");
        }
        assert_eq!(trace, expected_trace);
    }
}

#[test]
fn an_empty_repetition_skips_the_split_and_gap() {
    let mut terminal = Terminal::new(TestBackend::new(10, 2)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            let evaluate =
                || -> u16 { panic!("empty repetition should skip the gap and child size") };
            let text = || -> &'static str { panic!("empty repetition should skip its props") };
            frame.render_widget(Paragraph::new("Underneath"), area);
            view! { frame, area,
                <Column gap={evaluate()}>
                    {for _ in std::iter::empty::<()>() {
                        <Paragraph height={evaluate()} text={text()} />
                    }}
                </Column>
            }
        })
        .unwrap();
    assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "U");
}

struct Recorded;
struct RecordedProps<'a> {
    text: &'a str,
    rectangles: &'a mut Vec<Rect>,
}

impl Recorded {
    fn render(&self, frame: &mut Frame, area: Rect, props: RecordedProps<'_>) {
        props.rectangles.push(area);
        frame.render_widget(Paragraph::new(props.text), area);
    }
}

#[test]
fn breaking_a_repetition_preserves_the_rectangles_of_following_children() {
    for show_details in [false, true] {
        let area = Rect::new(1, 1, 8, 6);
        let mut actual = Terminal::new(TestBackend::new(10, 8)).unwrap();
        let mut actual_rectangles = Vec::new();
        actual
            .draw(|frame| {
                frame.render_widget(Paragraph::new(".\n.\n.\n.\n.\n."), area);
                view! { frame, area,
                    <Column>
                        {for item in ["a", "b", "c"] {
                            <Recorded height={1} rectangles={&mut actual_rectangles}
                                text={if item == "b" { break } else { item }} />
                        }}
                        {if show_details {
                            <Recorded height={2} rectangles={&mut actual_rectangles}
                                text={"first\nsecond"} />
                        }}
                        <Recorded height={1} rectangles={&mut actual_rectangles} text={"footer"} />
                    </Column>
                }
            })
            .unwrap();

        let mut expected = Terminal::new(TestBackend::new(10, 8)).unwrap();
        let mut expected_rectangles = Vec::new();
        expected
            .draw(|frame| {
                frame.render_widget(Paragraph::new(".\n.\n.\n.\n.\n."), area);
                let mut constraints = vec![Length(1); 3];
                if show_details {
                    constraints.push(Length(2));
                }
                constraints.push(Length(1));
                let slots = Layout::vertical(constraints).split(area);
                expected_rectangles.push(slots[0]);
                frame.render_widget(Paragraph::new("a"), slots[0]);
                if show_details {
                    expected_rectangles.push(slots[3]);
                    frame.render_widget(Paragraph::new("first\nsecond"), slots[3]);
                }
                expected_rectangles.push(slots[slots.len() - 1]);
                frame.render_widget(Paragraph::new("footer"), slots[slots.len() - 1]);
            })
            .unwrap();

        assert_eq!(actual_rectangles, expected_rectangles);
        assert_eq!(actual.backend().buffer(), expected.backend().buffer());
    }
}

#[test]
fn adjacent_nested_repetitions_keep_their_rectangles_on_early_exit() {
    for stop in 0..3 {
        for skip in [false, true] {
            let area = Rect::new(1, 1, 12, 2);
            let mut actual = Terminal::new(TestBackend::new(14, 4)).unwrap();
            let mut actual_rectangles = Vec::new();
            actual
                .draw(|frame| {
                    frame.render_widget(Paragraph::new("............\n............"), area);
                    view! { frame, area,
                        <Column>
                            {for row in ["A", "B"] {
                                <Row height={1} gap={1}>
                                    {for index in 0..3 {
                                        <Recorded width={1} rectangles={&mut actual_rectangles}
                                            text={{
                                                if index == stop {
                                                    if skip { continue; }
                                                    break;
                                                }
                                                row
                                            }} />
                                    }}
                                    {for value in ["C", "D"] {
                                        <Recorded width={1} rectangles={&mut actual_rectangles}
                                            text={value} />
                                    }}
                                    <Recorded fill={1} rectangles={&mut actual_rectangles} text={"E"} />
                                </Row>
                            }}
                        </Column>
                    }
                })
                .unwrap();

            let mut expected = Terminal::new(TestBackend::new(14, 4)).unwrap();
            let mut expected_rectangles = Vec::new();
            expected
                .draw(|frame| {
                    frame.render_widget(Paragraph::new("............\n............"), area);
                    let rows = Layout::vertical([Length(1), Length(1)]).areas::<2>(area);
                    for (row, label) in rows.into_iter().zip(["A", "B"]) {
                        let slots = Layout::horizontal([
                            Length(1),
                            Length(1),
                            Length(1),
                            Length(1),
                            Length(1),
                            Fill(1),
                        ])
                        .spacing(1)
                        .areas::<6>(row);
                        for (index, (slot, text)) in slots
                            .into_iter()
                            .zip([label, label, label, "C", "D", "E"])
                            .enumerate()
                        {
                            if index < 3 && (index == stop || (!skip && index > stop)) {
                                continue;
                            }
                            expected_rectangles.push(slot);
                            frame.render_widget(Paragraph::new(text), slot);
                        }
                    }
                })
                .unwrap();

            assert_eq!(
                actual_rectangles, expected_rectangles,
                "stop {stop}, skip {skip}"
            );
            assert_eq!(actual.backend().buffer(), expected.backend().buffer());
        }
    }
}

#[test]
fn repetition_bindings_can_shadow_frame_and_area() {
    let frames: &[&str] = &["A", "B"];
    let mut actual = Terminal::new(TestBackend::new(14, 6)).unwrap();
    actual
        .draw(|frame| {
            let area = Rect::new(1, 1, 12, 4);
            view! { frame, area,
                <Column>
                    {for frame in frames {
                        <Paragraph height={1} text={*frame} />
                    }}
                    {for area in ["C"] {
                        <Paragraph height={1} text={area} />
                    }}
                    <Paragraph height={1} text={if frame.area().width == 14 { "D" } else { "" }} />
                </Column>
            }
            frame.render_widget(Paragraph::new("manual"), Rect::new(2, 5, 6, 1));
        })
        .unwrap();

    let mut expected = Terminal::new(TestBackend::new(14, 6)).unwrap();
    expected
        .draw(|frame| {
            frame.render_widget(Paragraph::new("A\nB\nC\nD"), Rect::new(1, 1, 12, 4));
            frame.render_widget(Paragraph::new("manual"), Rect::new(2, 5, 6, 1));
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
}

#[test]
fn nested_repetitions_keep_user_bindings_and_the_frame_distinct() {
    let mut actual = Terminal::new(TestBackend::new(10, 4)).unwrap();
    actual
        .draw(|r#f| {
            let area = r#f.area();
            view! { r#f, area,
                <Column>
                    {for f in [["a", "b"], ["e", "f"]] {
                        <Row height={1}>
                            {for f in f {
                                <Title width={1} text={f} />
                            }}
                            {for __rsx_item in ["c"] {
                                <Paragraph width={1} text={__rsx_item} />
                            }}
                            {for __rsx_slot in ["d"] {
                                <Paragraph fill={1} text={__rsx_slot} />
                            }}
                        </Row>
                    }}
                </Column>
            }
            view! { f, area,
                <Column>
                    <Paragraph height={2} text={""} />
                    {for r#f in ["raw"] {
                        <Title height={1} text={r#f} />
                    }}
                    <Paragraph height={1} text={""} />
                </Column>
            }
            r#f.render_widget(Paragraph::new("manual"), Rect::new(1, 3, 6, 1));
        })
        .unwrap();

    let mut expected = Terminal::new(TestBackend::new(10, 4)).unwrap();
    expected
        .draw(|frame| {
            frame.render_widget(Paragraph::new("abcd\nefcd\nraw"), frame.area());
            frame.render_widget(Paragraph::new("manual"), Rect::new(1, 3, 6, 1));
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
}
