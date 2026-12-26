//! Draw over an existing editor. Ratatui handles centering, clipping and paint order.
mod support;

use ratatui::{
    Frame,
    layout::Constraint::Length,
    style::Stylize,
    text::Line,
    widgets::{Block, Clear, Paragraph},
};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, confirm: bool) {
    let area = frame.area();
    let notes = Paragraph::new(
        "# Release notes\n\n- Add a compact view for small terminals.\n\
         - Keep selection visible on resize.\n- Restore the cursor after closing help.",
    )
    .block(Block::bordered().title(" notes.md [+] "));
    frame.render_widget(notes, area);

    if confirm {
        let popup = area.centered(Length(32), Length(5));
        let border = Block::bordered().title(" Close file ");
        let inner = border.inner(popup);
        frame.render_widget(Clear, popup);
        frame.render_widget(border, popup);

        let question = Line::from("Save changes to notes.md?").centered();
        view! { frame, inner,
            <Column gap={1}>
                <Widget height={1} value={question} />
                <Row height={1}>
                    <Widget fill={1} value={Line::from("[ Save ]").bold().centered()} />
                    <Widget fill={1} value={Line::from("Discard").centered()} />
                    <Widget fill={1} value={Line::from("Cancel").centered()} />
                </Row>
            </Column>
        }
    }
}

fn main() {
    support::print(&support::render(52, 9, |frame| draw(frame, true)));
}

#[test]
fn closing_restores_the_document() {
    use ratatui::{Terminal, backend::TestBackend};

    let mut terminal = Terminal::new(TestBackend::new(52, 9)).unwrap();
    terminal.draw(|frame| draw(frame, false)).unwrap();
    let document = terminal.backend().buffer().clone();
    terminal.draw(|frame| draw(frame, true)).unwrap();
    let open = terminal.backend().buffer();
    assert_eq!(open[(10, 2)].symbol(), "┌");
    assert_ne!(document[(15, 4)].symbol(), " ");
    assert_eq!(open[(15, 4)].symbol(), " ");
    assert_eq!(open[(1, 4)], document[(1, 4)]);
    terminal.draw(|frame| draw(frame, false)).unwrap();
    terminal.backend().assert_buffer(&document);
}
