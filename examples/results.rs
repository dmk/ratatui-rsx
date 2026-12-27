//! The app selects a login. Ratatui keeps the scroll offset across resizes.
mod support;

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Text},
    widgets::{ListState, Wrap},
};
use ratatui_rsx::view;

type User<'a> = (&'a str, &'a str);
const USERS: &[User<'_>] = &[
    ("ada", "Builds terminal tools in Rust."),
    ("adaline", "Maintains a text editor."),
    ("adam", "Writes parsers."),
    ("adama", "Maps the night sky."),
];

struct Profile;
struct ProfileProps<'a> {
    user: Option<User<'a>>,
}

impl Profile {
    fn render(&self, frame: &mut Frame, area: Rect, props: ProfileProps<'_>) {
        let text = match props.user {
            Some((login, bio)) => Text::from(vec![
                Line::from(format!("@{login}")).bold(),
                Line::from(bio),
            ]),
            None => Text::from("No selection"),
        };
        view! { frame, area,
            <Paragraph text={text} wrap={Wrap { trim: true }} />
        }
    }
}

fn draw(frame: &mut Frame, users: &[User<'_>], selected: Option<&str>, state: &mut ListState) {
    let area = frame.area();
    // Resolve the login against the current results, even if the list is hidden.
    state.select(selected.and_then(|id| users.iter().position(|&(login, _)| login == id)));
    let user = state.selected().and_then(|index| users.get(index)).copied();
    // Reserve 12 cells for names, 2 for the gap and at least 24 for the profile.
    view! { frame, area,
        {if users.is_empty() {
            <Paragraph text={"No results"} />
        } else {
            <Row gap={2}>
                {if area.width >= 38 {
                    <List width={12} items={users.iter().map(|&(login, _)| login)} state={state}
                        highlight_symbol={"> "} highlight_style={Style::new().cyan()} />
                }}
                <Profile fill={1} user={user} />
            </Row>
        }}
    }
}

fn preview(width: u16, state: &mut ListState) -> Buffer {
    support::render(width, 3, |frame| draw(frame, USERS, Some("adama"), state))
}

fn main() {
    let mut state = ListState::default();
    for width in [44, 24, 44] {
        println!("--- {width} columns ---");
        support::print(&preview(width, &mut state));
    }
}

#[test]
fn matches_handwritten_results() {
    use ratatui::layout::{Constraint::*, Layout};
    use ratatui::widgets::{List, Paragraph};

    fn handwritten(
        frame: &mut Frame,
        users: &[User<'_>],
        selected: Option<&str>,
        state: &mut ListState,
    ) {
        let area = frame.area();
        let index = users.iter().position(|&(login, _)| Some(login) == selected);
        state.select(index);
        if users.is_empty() {
            frame.render_widget("No results", area);
            return;
        }
        let profile = if area.width >= 38 {
            let [names, profile] = Layout::horizontal([Length(12), Fill(1)])
                .spacing(2)
                .areas(area);
            let list = List::new(users.iter().map(|user| user.0))
                .highlight_symbol("> ")
                .highlight_style(Style::new().cyan());
            frame.render_stateful_widget(list, names, state);
            profile
        } else {
            area
        };
        let paragraph = match index {
            Some(i) => {
                let (login, bio) = users[i];
                Paragraph::new(vec![
                    Line::from(format!("@{login}")).bold(),
                    Line::from(bio),
                ])
            }
            None => Paragraph::new("No selection"),
        };
        frame.render_widget(paragraph.wrap(Wrap { trim: true }), profile);
    }

    let mut actual = ListState::default();
    let mut expected = ListState::default();
    for (width, users, selected) in [
        (38, USERS, Some("adama")),
        (37, USERS, Some("adama")),
        (38, USERS, Some("adama")),
        (38, &USERS[1..], Some("adama")),
        (38, USERS, Some("ada")),
        (38, USERS, Some("missing")),
        (37, USERS, None),
        (38, &[], None),
    ] {
        assert_eq!(
            support::render(width, 3, |frame| draw(frame, users, selected, &mut actual)),
            support::render(width, 3, |frame| handwritten(
                frame,
                users,
                selected,
                &mut expected
            ))
        );
        assert_eq!(actual, expected);
    }
}

#[test]
fn hiding_the_list_preserves_selection_and_scroll() {
    let mut state = ListState::default();
    let wide = preview(38, &mut state);
    assert_eq!(wide[(0, 2)].symbol(), ">");
    assert_eq!(state.offset(), 1);

    let narrow = preview(37, &mut state);
    assert_eq!(narrow[(0, 0)].symbol(), "@");
    assert_eq!(state.selected(), Some(3));
    assert_eq!(state.offset(), 1);
    assert_eq!(wide, preview(38, &mut state));
    assert_eq!(state.selected(), Some(3));
    assert_eq!(state.offset(), 1);
}

#[test]
fn filtering_moves_the_highlight_with_the_login() {
    let mut state = ListState::default();
    let original = support::render(44, 3, |frame| draw(frame, USERS, Some("adam"), &mut state));
    assert_eq!(original[(0, 2)].symbol(), ">");

    let filtered = support::render(44, 3, |frame| {
        draw(frame, &USERS[1..], Some("adam"), &mut state)
    });
    assert_eq!(state.selected(), Some(1));
    assert_eq!(filtered[(0, 1)].symbol(), ">");
    for y in 0..3 {
        for x in 14..44 {
            assert_eq!(filtered[(x, y)], original[(x, y)]);
        }
    }
}

#[test]
fn empty_results_and_missing_selection_are_distinct() {
    let mut state = ListState::default().with_selected(Some(3));
    let empty = support::render(10, 1, |frame| draw(frame, &[], Some("adama"), &mut state));
    assert_eq!(empty, Buffer::with_lines(["No results"]));
    assert_eq!(state.selected(), None);

    for selected in [None, Some("missing")] {
        let unselected = support::render(12, 1, |frame| draw(frame, USERS, selected, &mut state));
        assert_eq!(unselected, Buffer::with_lines(["No selection"]));
    }
}
