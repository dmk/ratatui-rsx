use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Constraint::*, Layout, Rect},
    widgets::Paragraph,
};
use ratatui_rsx::view;

#[test]
fn shorthand_matches_handwritten_ratatui_with_borrowed_list_state() {
    use ratatui::{
        style::Stylize,
        widgets::{List, ListState},
    };

    #[ratatui_rsx::component]
    fn header(text: &str, accent: bool) {
        let text = if accent { text.cyan() } else { text.into() };
        view! { <Paragraph {text} /> }
    }

    let title = String::from("Results");
    let items = ["one", "two", "three"];
    let mut actual_state = ListState::default().with_selected(Some(2));
    let mut expected_state = actual_state;
    let mut actual = Terminal::new(TestBackend::new(10, 4)).unwrap();
    actual
        .draw(|frame| {
            let area = frame.area();
            let state = &mut actual_state;
            view! { frame, area,
                <Column gap=1>
                    <Header height=1 text={title.as_str()} accent />
                    <List fill=1 {items} highlight_symbol="> " {state} />
                </Column>
            }
        })
        .unwrap();

    let mut expected = Terminal::new(TestBackend::new(10, 4)).unwrap();
    expected
        .draw(|frame| {
            let [header, list] = Layout::vertical([Length(1), Fill(1)])
                .spacing(1)
                .areas(frame.area());
            frame.render_widget(Paragraph::new(title.as_str().cyan()), header);
            frame.render_stateful_widget(
                List::new(items).highlight_symbol("> "),
                list,
                &mut expected_state,
            );
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
    assert_eq!(actual_state, expected_state);
    assert_eq!(actual_state.offset(), 1);
}

#[test]
fn list_consumes_each_argument_once_and_updates_borrowed_state() {
    use ratatui::style::Style;
    use ratatui::widgets::{List, ListState};

    let mut state = ListState::default().with_selected(Some(2));
    let mut items = Some(vec!["one", "two", "three"].into_iter());
    let mut symbol = Some("> ");
    let mut style = Some(Style::new().cyan());
    let mut borrow = Some(&mut state);
    let mut trace = Vec::new();
    let mut actual = Terminal::new(TestBackend::new(10, 2)).unwrap();
    actual
        .draw(|frame| {
            let area = frame.area();
            view! { frame, area,
                <List state={{ trace.push("state"); borrow.take().unwrap() }}
                    highlight_style={{ trace.push("style"); style.take().unwrap() }}
                    highlight_symbol={{ trace.push("symbol"); symbol.take().unwrap() }}
                    items={{ trace.push("items"); items.take().unwrap() }} />
            }
        })
        .unwrap();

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
    assert_eq!(trace, ["items", "symbol", "style", "state"]);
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
        let mut rectangles = Vec::new();
        let mut items = Some([(3, String::from("One")), (4, String::from("Two"))]);
        let hidden_size = || -> u16 { panic!("size of hidden branch") };
        let hidden_items = || -> [(); 1] { panic!("iterator of hidden branch") };
        let hidden_text = || -> &'static str { panic!("props of hidden branch") };
        let mut actual = Terminal::new(TestBackend::new(24, 2)).unwrap();
        actual.draw(|frame| {
            let area = Rect::new(1, 1, 22, 1);
            view! { frame, area,
                <Row gap={{ trace.push("gap"); 1 }}>
                    <Paragraph width={{ trace.push("title size"); 5 }}
                        text={{ trace.push("title text"); "Title" }} />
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
                    } else if { trace.push("hidden?"); false } {
                        <Column width={hidden_size()}>
                            {for _ in hidden_items() {
                                <Paragraph height={hidden_size()} text={hidden_text()} />
                            }}
                        </Column>
                    }}
                    {for item in { trace.push("second iterator"); ["End"] } {
                        <Column width={{ trace.push("second size"); 3 }}>
                            {if { trace.push("nested?"); true } {
                                <Recorded height={{ trace.push("nested size"); 1 }}
                                    text={{ trace.push("nested text"); item }}
                                    rectangles={{ trace.push("nested rectangles"); &mut rectangles }} />
                            }}
                        </Column>
                    }}
                    <Paragraph fill={{ trace.push("footer size"); 1 }}
                        text={{ trace.push("footer text"); "!" }} />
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
                children.extend([(Length(3), "End"), (Fill(1), "!")]);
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
        let mut expected_trace = vec!["status?"];
        if !show_status {
            expected_trace.push("hidden?");
        }
        expected_trace.extend(["title size", "iterator", "item size", "item size"]);
        if show_status {
            expected_trace.push("status size");
        }
        expected_trace.extend([
            "second iterator",
            "second size",
            "footer size",
            "gap",
            "title text",
            "item text",
            "item text",
        ]);
        if show_status {
            expected_trace.push("status text");
        }
        expected_trace.extend([
            "nested?",
            "nested size",
            "nested text",
            "nested rectangles",
            "footer text",
        ]);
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

#[test]
fn sizing_and_drawing_compose_with_item_moves_and_drops() {
    use std::cell::Cell;

    struct DropCount<'a>(&'a Cell<usize>);
    impl Drop for DropCount<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    struct Job<'a> {
        index: usize,
        label: String,
        _drop_count: DropCount<'a>,
    }

    let drops: [Cell<usize>; 7] = std::array::from_fn(|_| Cell::new(0));
    let mut sized = Vec::new();
    let mut drawn = Vec::new();
    let mut terminal = Terminal::new(TestBackend::new(10, 5)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            let jobs = drops.iter().enumerate().map(|(index, count)| Job {
                index,
                label: index.to_string(),
                _drop_count: DropCount(count),
            });
            view! { frame, area,
                <Column>
                    {for job in jobs {
                        <Paragraph height={{
                            sized.push(job.index);
                            match job.index {
                                0 => continue,
                                5 => break,
                                _ => 1,
                            }
                        }} text={{
                            drawn.push(job.index);
                            match job.index {
                                2 => continue,
                                3 => break,
                                _ => job.label,
                            }
                        }} />
                    }}
                    <Paragraph height={1} text={"end"} />
                </Column>
            }
        })
        .unwrap();

    assert_eq!(sized, [0, 1, 2, 3, 4, 5]);
    assert_eq!(drawn, [1, 2, 3]);
    assert_eq!(drops.map(|count| count.get()), [1, 1, 1, 1, 1, 1, 0]);
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "1");
    for row in 1..4 {
        assert_eq!(buffer[(0, row)].symbol(), " ");
    }
    assert_eq!(buffer[(0, 4)].symbol(), "e");
}

mod extracted {
    use ratatui::{style::Style, widgets::ListState};
    use ratatui_rsx::component;

    pub(super) struct User<'a> {
        pub login: &'a str,
        pub label: String,
    }

    #[component]
    pub(super) fn results_pane(
        login: Option<&str>,
        names: &[&str],
        profile: Option<User<'_>>,
        labels: Option<(&str, &str)>,
        fallback: Option<&'static str>,
        map_name: fn(&str) -> &str,
        map_login: &dyn for<'a> Fn(&'a str) -> &'a str,
        state: &mut ListState,
    ) {
        let local = String::from("local");
        assert_eq!(map_name(&local), map_login(&local));
        let fallback: &'static str = fallback.unwrap_or("no selection");
        let detail = profile.map(|user| format!("{} {}", user.label, user.login));
        let label = labels.map(|(left, right)| format!("{left}/{right}"));
        view! {
            {if login.is_some() {
                <Row>
                    <List width={5} items={names.iter().map(|name| map_name(name))}
                        state={state} highlight_style={Style::new().cyan()} />
                    <Paragraph fill={1} text={format!(
                        "{}\n{}",
                        detail.unwrap_or_else(|| map_login(login.unwrap_or(fallback)).into()),
                        label.as_deref().unwrap_or(fallback),
                    )} />
                </Row>
            } else {
                <Paragraph text={fallback} />
            }}
        }
    }
}

#[test]
fn extracted_component_borrows_nested_props_with_a_shared_draw_lifetime() {
    use extracted::{ResultsPane, ResultsPaneProps, User};
    use ratatui::{
        style::Style,
        widgets::{List, ListState},
    };

    fn identity(name: &str) -> &str {
        name
    }

    let login = String::from("ada");
    let names = ["abe", "ada", login.as_str()];
    let labels = String::from("one two");
    let profile = Some(User {
        login: &login,
        label: String::from("Ada"),
    });
    let area = Rect::new(2, 1, 7, 2);
    let mut actual = Terminal::new(TestBackend::new(11, 5)).unwrap();
    let mut state = ListState::default().with_selected(Some(2));
    actual
        .draw(|frame| {
            frame.render_widget(Paragraph::new("background"), frame.area());
            view! { frame, area,
                <ResultsPane login={Some(&login)} names={&names} profile={profile}
                    labels={labels.split_once(' ')} fallback={Some("missing")}
                    map_name={identity} map_login={&identity} state={&mut state} />
            }
        })
        .unwrap();

    let mut expected = Terminal::new(TestBackend::new(11, 5)).unwrap();
    let mut expected_state = ListState::default().with_selected(Some(2));
    expected
        .draw(|frame| {
            frame.render_widget(Paragraph::new("background"), frame.area());
            let [list, profile] = Layout::horizontal([Length(5), Fill(1)]).areas(area);
            frame.render_stateful_widget(
                List::new(names).highlight_style(Style::new().cyan()),
                list,
                &mut expected_state,
            );
            frame.render_widget(Paragraph::new("Ada ada\none/two"), profile);
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
    assert_eq!(state, expected_state);
    assert_eq!(state.offset(), 1);
}

#[test]
fn repeated_layouts_match_ratatui_with_clipping_empty_loops_and_large_gaps() {
    use ratatui::{style::Stylize, widgets::Block};

    let labels = ["漢字", "é", "👩‍💻"];
    for area in [
        Rect::new(2, 1, 12, 3),
        Rect::new(2, 1, 3, 1),
        Rect::new(2, 1, 0, 2),
        Rect::new(2, 1, 10, 0),
    ] {
        for gap in [1, 20] {
            for (left, right) in [
                (&labels[..0], &labels[..0]),
                (&labels[..1], &labels[..0]),
                (&labels[..0], &labels[..1]),
                (&labels[..], &labels[..]),
            ] {
                let mut actual = Terminal::new(TestBackend::new(16, 5)).unwrap();
                let mut actual_rectangles = Vec::new();
                actual
                    .draw(|frame| {
                        frame.render_widget(Block::new().on_blue(), frame.area());
                        view! { frame, area,
                            <Row gap={gap}>
                                {for label in left {
                                    <Recorded min_width={2} text={label} rectangles={&mut actual_rectangles} />
                                }}
                                <Recorded width={1} text={"|"} rectangles={&mut actual_rectangles} />
                                {for label in right {
                                    <Recorded fill={1} text={label} rectangles={&mut actual_rectangles} />
                                }}
                            </Row>
                        }
                    })
                    .unwrap();

                let mut expected = Terminal::new(TestBackend::new(16, 5)).unwrap();
                let mut expected_rectangles = Vec::new();
                expected
                    .draw(|frame| {
                        frame.render_widget(Block::new().on_blue(), frame.area());
                        let children = left
                            .iter()
                            .map(|&text| (Min(2), text))
                            .chain([(Length(1), "|")])
                            .chain(right.iter().map(|&text| (Fill(1), text)));
                        let slots = Layout::horizontal(children.clone().map(|(size, _)| size))
                            .spacing(gap)
                            .split(area);
                        for ((_, text), &slot) in children.zip(slots.iter()) {
                            expected_rectangles.push(slot);
                            frame.render_widget(Paragraph::new(text), slot);
                        }
                    })
                    .unwrap();
                assert_eq!(actual_rectangles, expected_rectangles);
                assert_eq!(actual.backend().buffer(), expected.backend().buffer());
            }
        }
    }
}

#[test]
fn repeated_stateful_lists_keep_caller_owned_state_when_reordered_and_removed() {
    use ratatui::{
        style::Stylize,
        widgets::{List, ListState},
    };

    fn items(name: &str) -> impl Iterator<Item = String> + '_ {
        (0..5).map(move |i| format!("{name} {i}"))
    }

    let list = |name, selected| (name, ListState::default().with_selected(Some(selected)));
    let mut actual_lists = vec![list("first", 4), list("second", 1), list("third", 3)];
    let mut expected_lists = actual_lists.clone();

    let mut actual = Terminal::new(TestBackend::new(13, 8)).unwrap();
    let mut expected = Terminal::new(TestBackend::new(13, 8)).unwrap();
    let area = Rect::new(2, 1, 10, 6);
    for (step, offsets) in [
        &[("first", 3), ("second", 0), ("third", 2)][..],
        &[("third", 2), ("second", 0), ("first", 3)],
        &[("third", 2), ("first", 3)],
    ]
    .into_iter()
    .enumerate()
    {
        match step {
            1 => {
                actual_lists.swap(0, 2);
                expected_lists.swap(0, 2);
            }
            2 => assert_eq!(actual_lists.remove(1), expected_lists.remove(1)),
            _ => {}
        }
        actual
            .draw(|frame| {
                frame.render_widget(Paragraph::new("underlay".on_blue()), frame.area());
                view! { frame, area,
                    <Column>
                        {for pane in actual_lists.iter_mut() {
                            <List height={2} items={items(pane.0)} state={&mut pane.1}
                                highlight_symbol={"> "} />
                        }}
                    </Column>
                }
            })
            .unwrap();

        expected
            .draw(|frame| {
                frame.render_widget(Paragraph::new("underlay".on_blue()), frame.area());
                let slots = Layout::vertical(vec![Length(2); expected_lists.len()]).split(area);
                for ((name, state), &slot) in expected_lists.iter_mut().zip(slots.iter()) {
                    let list = List::new(items(name)).highlight_symbol("> ");
                    frame.render_stateful_widget(list, slot, state);
                }
            })
            .unwrap();

        assert_eq!(actual.backend().buffer(), expected.backend().buffer());
        assert_eq!(actual_lists, expected_lists);
        assert!(actual_lists.iter().zip(offsets).all(
            |((name, state), (expected_name, offset))| name == expected_name
                && state.offset() == *offset
        ));
    }
}

#[test]
fn the_same_nested_view_accepts_owned_jobs_and_a_slice_of_borrowed_jobs() {
    use ratatui::widgets::Gauge;

    struct Job<L> {
        label: L,
        height: u16,
        percent: u16,
    }

    fn borrowed(
        frame: &mut Frame,
        area: Rect,
        jobs: &[Job<&str>],
        show_filter: bool,
        query: &str,
        summary: &str,
    ) {
        include!("fixtures/jobs.rs");
    }

    fn owned(
        frame: &mut Frame,
        area: Rect,
        jobs: impl IntoIterator<Item = Job<String>>,
        show_filter: bool,
        query: &str,
        summary: &str,
    ) {
        include!("fixtures/jobs.rs");
    }

    fn loaned(
        frame: &mut Frame,
        area: Rect,
        jobs: &[Job<String>],
        show_filter: bool,
        query: &str,
        summary: &str,
    ) {
        view! { frame, area,
            <Column gap={1}>
                {if show_filter { <Paragraph height={1} text={query} /> }}
                {for job in jobs {
                    <Row height={job.height} gap={1}>
                        <Paragraph width={12} text={job.label.as_str()} />
                        <Widget fill={1} value={Gauge::default().percent(job.percent)} />
                    </Row>
                }}
                <Paragraph height={1} text={summary} />
            </Column>
        }
    }

    for show_filter in [false, true] {
        let area = Rect::new(2, 1, 24, 7);
        let jobs = [Job {
            label: "build",
            height: 1,
            percent: 50,
        }];
        let owned_jobs = || {
            jobs.each_ref().map(|job| Job {
                label: job.label.to_owned(),
                height: job.height,
                percent: job.percent,
            })
        };
        let mut borrowed_terminal = Terminal::new(TestBackend::new(30, 9)).unwrap();
        let mut owned_terminal = Terminal::new(TestBackend::new(30, 9)).unwrap();
        let mut loaned_terminal = Terminal::new(TestBackend::new(30, 9)).unwrap();
        borrowed_terminal
            .draw(|frame| borrowed(frame, area, &jobs, show_filter, "query", "summary"))
            .unwrap();
        owned_terminal
            .draw(|frame| owned(frame, area, owned_jobs(), show_filter, "query", "summary"))
            .unwrap();
        loaned_terminal
            .draw(|frame| loaned(frame, area, &owned_jobs(), show_filter, "query", "summary"))
            .unwrap();
        assert_eq!(
            owned_terminal.backend().buffer(),
            borrowed_terminal.backend().buffer()
        );
        assert_eq!(
            loaned_terminal.backend().buffer(),
            borrowed_terminal.backend().buffer()
        );
    }
}
