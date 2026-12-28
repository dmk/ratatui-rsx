#![forbid(unused_variables)]

use ratatui::{Terminal, backend::TestBackend};
use ratatui_rsx::{component, view};

mod panes {
    use super::component;

    #[component]
    pub(super) fn title(text: Option<&str>) {
        let text = text.unwrap_or("untitled");
        view! { <Paragraph text={text} /> }
    }
}

#[test]
fn a_path_consumer_can_move_rows_and_extract_borrowed_props() {
    use panes::{Title, TitleProps};

    let label = String::from("build");
    let jobs = [String::from("test"), String::from("release")];
    let mut terminal = Terminal::new(TestBackend::new(10, 3)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            view! { frame, area,
                <Column>
                    <Title height={1} text={Some(&label)} />
                    {for frame in jobs {
                        <Paragraph height={1} text={frame} />
                    }}
                </Column>
            }
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "b");
    assert_eq!(buffer[(0, 1)].symbol(), "t");
    assert_eq!(buffer[(0, 2)].symbol(), "r");
}

#[test]
fn repeated_children_can_borrow_from_a_named_collection() {
    let jobs = vec![String::from("verify"), String::from("publish")];
    let mut terminal = Terminal::new(TestBackend::new(10, 4)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            view! { frame, area,
                <Column>
                    {for job in jobs.iter() {
                        <Paragraph height={1} text={job.as_str()} />
                    }}
                    {for height in [1, 1] {
                        <Paragraph height={*height} text={"ready"} />
                    }}
                </Column>
            }
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "v");
    assert_eq!(buffer[(0, 1)].symbol(), "p");
    assert_eq!(buffer[(0, 2)].symbol(), "r");
    assert_eq!(buffer[(0, 3)].symbol(), "r");
}
