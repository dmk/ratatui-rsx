use ratatui::{Frame, Terminal, backend::TestBackend, buffer::Buffer};

/// Capture one frame, including styles, without taking over the terminal.
pub fn render(width: u16, height: u16, draw: impl FnOnce(&mut Frame)) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(draw).unwrap();
    terminal.backend().buffer().clone()
}

/// The fixtures use single-column characters. Print just the visible text.
pub fn print(buffer: &Buffer) {
    for row in buffer.content.chunks(buffer.area.width.into()) {
        let line: String = row.iter().map(|cell| cell.symbol()).collect();
        println!("{}", line.trim_end());
    }
}
