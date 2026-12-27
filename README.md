# ratatui-rsx

A prototype for writing JSX-style layouts in Rust. The `view!` macro emits ordinary Ratatui layout and drawing calls at compile time.

Run `cargo run --example search` to print a static results screen using Ratatui's in-memory backend.

```rust
use ratatui::{Frame, layout::Rect};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, title: &str) {
    view! { frame, area,
        <Column>
            <Paragraph height={1} text={title} />
            <Paragraph fill={1} text={"Body"} />
        </Column>
    }
}
```

The caller needs a direct `ratatui` dependency (tested with 0.30.2). Pass identifiers for the frame and area, then one root element.

- `Column` children take `height`, `min_height` or `fill`. `Row` children take `width`, `min_width` or `fill`. Both layouts accept `gap`.
- `Paragraph` takes `text` (anything accepted by `Paragraph::new`, including borrowed strings and styled lines) and optional `wrap`, for example `wrap={Wrap { trim: true }}`.
- `List` takes `items` (including iterators), optional `highlight_symbol` and `highlight_style`. Without `state` it calls `frame.render_widget`. Pass `state={&mut list_state}` for `frame.render_stateful_widget`. Keep the `ListState` in your app between draws to preserve selection and scrolling.
- `Widget` passes its `value` to `frame.render_widget` for prebuilt or third-party widgets.

## Custom components

`<Title text={title} />` calls `Title.render(frame, area, TitleProps { text: title })`. Bring the component, props type and any render trait into scope. Reserve `Column`, `Row`, `Widget`, `Paragraph` and `List` for built-ins. To migrate a custom `List`, rename both types or import them as `use my_ui::{List as UserList, ListProps as UserListProps};` and write `<UserList … />`.

Only the immediate parent consumes a size. In a `Column`, `<Panel height={1} width={20} state={data} />` passes `width` and `state` to `PanelProps`. Move it into a `Row` and `width` sizes the slot instead. Rename the prop to `content_width` if the component needs it in both layouts. The root has no parent, and `state` always reaches custom components.

## Runnable examples

Each example prints a fixture and exits. Run `cargo run --example NAME` with a name below.

| Name | What to look for |
| --- | --- |
| [search](examples/search.rs) | A profile component with borrowed props inside a results screen |
| [dashboard](examples/dashboard.rs) | Nested layouts with weighted panes, alongside equivalent handwritten Ratatui |
| [results](examples/results.rs) | A stateful list that disappears on narrow screens and returns at the same scroll position |
| [dialog](examples/dialog.rs) | A view inside a centered popup drawn over a plain Ratatui editor |

Run `cargo test --examples` for the rendering checks or `make verify` for the workspace.

