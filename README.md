# ratatui-rsx

A prototype for writing JSX-style layouts in Rust. The `view!` macro emits ordinary Ratatui layout and drawing calls at compile time.

Run `cargo run --example search` to print a static results screen using Ratatui's in-memory backend.

```rust
use ratatui::{Frame, layout::Rect, widgets::Paragraph};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, title: &str) {
    view! { frame, area,
        <Column>
            <Widget height={1} value={Paragraph::new(title)} />
            <Widget fill={1} value={Paragraph::new("Body")} />
        </Column>
    }
}
```

The caller needs a direct `ratatui` dependency (tested with 0.30.2). Pass identifiers for the frame and area, then one root element.

- `Column` children take `height`, `min_height` or `fill`. `Row` children take `width`, `min_width` or `fill`. Both layouts accept `gap`.
- `Widget` passes its `value` to `frame.render_widget`.
- A custom tag such as `<Title text={title} />` calls `Title.render(frame, area, TitleProps { text: title })`. Bring the component, props type and any render trait into scope. The parent layout consumes the size attribute, so avoid reusing it as a prop.

## Runnable examples

Each example prints a fixture and exits. Run `cargo run --example NAME` with a name below.

| Name | What to look for |
| --- | --- |
| [search](examples/search.rs) | A profile component with borrowed props inside a results screen |
| [dashboard](examples/dashboard.rs) | Nested layouts with weighted panes, alongside equivalent handwritten Ratatui |
| [results](examples/results.rs) | A stateful list that disappears on narrow screens and returns at the same scroll position |
| [dialog](examples/dialog.rs) | A view inside a centered popup drawn over a plain Ratatui editor |

Run `cargo test --examples` for the rendering checks or `make verify` for the workspace.

