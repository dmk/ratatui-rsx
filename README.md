# ratatui-rsx

Write a pane of a Ratatui app with nested tags. The `view!` macro expands to ordinary Ratatui layout and render calls. Your app keeps its event loop, frame and widget state.

## Draw a results pane

Use Rust 1.88 or newer. The example uses these direct dependencies for the 0.1.0 release. Keep your app's existing Ratatui backend features.

```toml
[dependencies]
ratatui = { version = "0.30.2", default-features = false }
ratatui-rsx = "0.1.0"
```

```rust
use ratatui::{Frame, layout::Rect, style::Style, widgets::{ListState, Wrap}};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, state: &mut ListState, bio: &str) {
    view! { frame, area,
        <Column gap={1}>
            <Paragraph height={1} text={"User search   /ada"} />
            <Row fill={1} gap={2}>
                <List width={12} items={["ada", "adaline", "adam"]} state={state}
                    highlight_symbol={"> "} highlight_style={Style::new().cyan()} />
                <Paragraph fill={1} text={bio} wrap={Wrap { trim: true }} />
            </Row>
        </Column>
    }
}
```

Pass identifiers for the frame and area, then one root element. The area can be any `Rect` in your existing draw function. Put one Rust expression inside each pair of braces. Built-in tags use the `ratatui` crate directly. Import the types you use in expressions.

## Layouts and widgets

Each child of a layout needs exactly one size on the parent's axis. Both layouts accept an optional `gap`. The root uses the supplied rectangle.

| Parent | Fixed length | Minimum length | Share of remaining space |
| --- | --- | --- | --- |
| `Column` | `height` | `min_height` | `fill` |
| `Row` | `width` | `min_width` | `fill` |

- `Paragraph` takes `text` (anything accepted by `Paragraph::new`, including borrowed strings and styled lines) and optional `wrap`.
- `List` takes `items` (including one-shot iterators), optional `highlight_symbol` and `highlight_style`. Without `state` it calls `frame.render_widget`. Supply a mutable borrow of a `ListState` for `frame.render_stateful_widget`. Keep that state between draws to preserve selection and scrolling.
- `Widget` passes its `value` to `frame.render_widget`. Use it for prebuilt and third-party widgets, or when you need more builder methods.

## Custom components

`<Title text={title} />` calls `Title.render(frame, area, TitleProps { text: title })`. Bring the component, props type and any render trait into scope.

The built-in names are `Column`, `Row`, `Widget`, `Paragraph` and `List`. If your component was named `List` or `Paragraph`, rename both the component and its props. For example, import `use my_ui::{List as UserList, ListProps as UserListProps};` and write `<UserList items={users} />`.

Only the immediate parent consumes a size. In a `Column`, `<Panel height={1} width={20} state={data} />` passes `width` and `state` to `PanelProps`. In a `Row`, `<Panel width={20} state={data} />` uses `width` for the slot. Rename the prop to `content_width` if the component needs it in both layouts. The root has no parent, and `state` always reaches custom components.

## Runnable examples

From the repository root, run `cargo run --example search` or substitute another name below. Each example prints a fixture and exits.

| Name | What to look for |
| --- | --- |
| [search](https://github.com/dmk/ratatui-rsx/blob/main/examples/search.rs) | A profile component with borrowed props inside a results screen |
| [dashboard](https://github.com/dmk/ratatui-rsx/blob/main/examples/dashboard.rs) | Nested layouts with weighted panes, alongside equivalent handwritten Ratatui |
| [results](https://github.com/dmk/ratatui-rsx/blob/main/examples/results.rs) | A stateful list that disappears on narrow screens and returns at the same scroll position |
| [dialog](https://github.com/dmk/ratatui-rsx/blob/main/examples/dialog.rs) | A view inside a centered popup drawn over a plain Ratatui editor |

Run `cargo test --examples` for the rendering checks or `make verify` for the workspace.

See the [changelog](https://github.com/dmk/ratatui-rsx/blob/main/release/CHANGELOG.md) for release notes.

## License

[MIT](https://github.com/dmk/ratatui-rsx/blob/main/LICENSE)
