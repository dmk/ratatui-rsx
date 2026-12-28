use std::cell::Cell;

use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Constraint::*, Layout, Rect},
    widgets::Paragraph,
};
use ratatui_rsx::view;

mod panes {
    use super::*;

    pub(super) trait Draw<Props> {
        fn render(&self, frame: &mut Frame, area: Rect, props: Props);
    }

    pub(super) struct Gauge;
    pub(super) struct GaugeProps<'a> {
        pub width: u16,
        pub state: &'a Cell<u16>,
        pub key: &'a str,
        pub on_draw: fn(u16),
    }

    impl Draw<GaugeProps<'_>> for Gauge {
        fn render(&self, frame: &mut Frame, area: Rect, props: GaugeProps<'_>) {
            props.state.set(props.width);
            (props.on_draw)(props.width);
            frame.render_widget(Paragraph::new(props.key), area);
        }
    }

    #[ratatui_rsx::component]
    pub(super) fn render(text: &str, height: u16) {
        let text = if height == 7 {
            text
        } else {
            "unexpected height"
        };
        view! { <Paragraph text={text} /> }
    }

    #[ratatui_rsx::component]
    pub(super) fn children(text: &str, fill: u16) {
        assert_eq!(fill, 2);
        view! { <Paragraph text={text} /> }
    }
}

#[test]
fn v03_components_keep_their_names_and_caller_props() {
    use panes::{Children, ChildrenProps, Draw, Gauge, GaugeProps, Render, RenderProps};

    let state = Cell::new(0);
    let mut actual = Terminal::new(TestBackend::new(16, 5)).unwrap();
    let area = Rect::new(1, 1, 12, 3);
    let root = Rect::new(1, 4, 12, 1);
    actual
        .draw(|frame| {
            view! { frame, area,
                <Column>
                    <Gauge height={1} width={12} state={&state} key={"battery"}
                        on_draw={|width| assert_eq!(width, 12)} />
                    {if area.width >= 12 {
                        <Row fill={1}>
                            <Render width={6} height={7} text={"ready"} />
                            <Paragraph fill={1} text={"render"} />
                        </Row>
                    }}
                </Column>
            }
            view! { frame, root, <Children fill={2} text={"root prop"} /> }
            frame.render_widget(Paragraph::new("manual"), Rect::new(0, 0, 16, 1));
        })
        .unwrap();

    let mut expected = Terminal::new(TestBackend::new(16, 5)).unwrap();
    expected
        .draw(|frame| {
            let [top, body] = Layout::vertical([Length(1), Fill(1)]).areas(area);
            let [left, right] = Layout::horizontal([Length(6), Fill(1)]).areas(body);
            frame.render_widget(Paragraph::new("battery"), top);
            frame.render_widget(Paragraph::new("ready"), left);
            frame.render_widget(Paragraph::new("render"), right);
            frame.render_widget(Paragraph::new("root prop"), root);
            frame.render_widget(Paragraph::new("manual"), Rect::new(0, 0, 16, 1));
        })
        .unwrap();
    assert_eq!(actual.backend().buffer(), expected.backend().buffer());
    assert_eq!(state.get(), 12);
}
