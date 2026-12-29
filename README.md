# ratatui-rsx

Write a pane of a Ratatui app with nested tags. The `view!` macro expands to ordinary Ratatui layout and render calls. Your app keeps its event loop, frame and widget state.

## Draw a results pane

Use Rust 1.88 or newer and declare a direct dependency named `ratatui`. The workspace tests Ratatui 0.30.2 with default features disabled. Keep your app's existing Ratatui backend features.

```toml
[dependencies]
ratatui = { version = "0.30.2", default-features = false }
ratatui-rsx = "0.4.0"
```

```rust
use ratatui::{Frame, layout::Rect, style::Style, widgets::{ListState, Wrap}};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, state: &mut ListState, bio: &str) {
    view! { frame, area,
        <Column gap={1}>
            <Paragraph height={1} text={"User search   /ada"} />
            <Row fill={1} gap={2}>
                {if area.width >= 38 {
                    <List width={12} items={["ada", "adaline", "adam"]} state={state}
                        highlight_symbol={"> "} highlight_style={Style::new().cyan()} />
                }}
                <Paragraph fill={1} text={bio} wrap={Wrap { trim: true }} />
            </Row>
        </Column>
    }
}
```

Pass identifiers for the frame and area, then one root tag or conditional. Draw into any assigned subrectangle, then keep using the frame as usual. Use `name={expr}` to pass a Rust expression. Built-in tags use the `ratatui` crate directly. Import the types you use in expressions.

## Layouts and widgets

Each child of a layout needs exactly one size on the parent's axis. Both layouts accept an optional `gap`. The root uses the supplied rectangle.

| Parent | Fixed length | Minimum length | Share of remaining space |
| --- | --- | --- | --- |
| `Column` | `height` | `min_height` | `fill` |
| `Row` | `width` | `min_width` | `fill` |

- `Paragraph` takes `text` (anything accepted by `Paragraph::new`, including borrowed strings and styled lines) and optional `wrap`.
- `List` takes `items` (including one-shot iterators), optional `highlight_symbol` and `highlight_style`. Without `state` it calls `frame.render_widget`. Supply a mutable borrow of a `ListState` for `frame.render_stateful_widget`. Keep that state between draws to preserve selection and scrolling. Hidden lists leave it untouched.
- `Widget` passes its `value` to `frame.render_widget`. Use it for prebuilt and third-party widgets, or when you need more builder methods.

### Attribute shorthand

This syntax is available in this checkout. To try it before the next release, use a path dependency such as `ratatui-rsx = { path = "../ratatui-rsx" }`.

```rust
use ratatui::{Frame, layout::Rect, widgets::ListState};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, state: &mut ListState, title: &str) {
    let items = ["ada", "adaline", "adam"];
    view! { frame, area,
        <Column gap=1>
            <Paragraph height=1 text={title} />
            <List fill=1 {items} {state} highlight_symbol="> " />
        </Column>
    }
}
```

| Shorthand | Explicit form |
| --- | --- |
| `{state}` | `state={state}` |
| `gap=1` | `gap={1}` |
| `highlight_symbol="> "` | `highlight_symbol={"> "}` |
| `bordered` on a component with a boolean prop | `bordered={true}` |

`{name}` reads the local binding with that name. Use `state={&mut app.list_state}` for a different expression.

### Conditional panes

Wrap an `if` in braces to choose a tag at draw time. Add `else if` and `else` for alternatives. Each branch contains one tag, which can be a nested layout.

```rust
use ratatui::{Frame, layout::Rect};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, loading: bool, error: Option<&str>, names: &[&str]) {
    view! { frame, area,
        {if loading {
            <Paragraph text={"Loading…"} />
        } else if error.is_some() {
            <Paragraph text={error.unwrap_or_default()} />
        } else {
            <List items={names.iter().copied()} />
        }}
    }
}
```

At the root, the selected tag uses the supplied rectangle. Inside a row or column, every branch tag needs a size on the parent's axis. A false condition with no matching branch frees the child's space and gap. When all children are hidden, the layout draws nothing.

Each layout evaluates its conditions once in source order before it evaluates the visible sizes and splits the area. Only the selected branches evaluate their sizes and props. Use ordinary Rust before `view!` to bind patterns for use inside a branch.

### Repeated children

Use a braced `for` inside a `Column` or `Row` when each item needs its own rectangle.

```rust
use ratatui::{Frame, layout::Rect, widgets::Gauge};
use ratatui_rsx::view;

struct Job {
    label: String,
    percent: u16,
    height: u16,
}

fn draw(frame: &mut Frame, area: Rect, jobs: impl IntoIterator<Item = Job>) {
    view! { frame, area,
        <Column gap={1}>
            <Paragraph height={1} text={"Build jobs"} />
            {for job in jobs {
                <Row height={job.height} gap={1}>
                    <Paragraph width={12} text={job.label} />
                    <Widget fill={1} value={Gauge::default().percent(job.percent)} />
                </Row>
            }}
        </Column>
    }
}
```

Give the loop one binding name or `_` and one sized tag. A nested layout can group several widgets in that tag. Any finite `IntoIterator` works. Each item retained after sizing gets a sibling rectangle in the same split as the surrounding children, with spacing and clipping from Ratatui.

A size expression sees a shared borrow of the yielded item. Drawing receives the item as yielded, so an owned job can move its `String` into `text={job.label}`. A borrowed job with an `&str` label uses the same expression. Use `text={job.label.as_str()}` when borrowing a job that owns a `String`.

If the iterator borrows from a collection, keep the collection alive through the draw. For a function that returns an owned collection, write `let jobs = make_jobs();` before `view!` and use `for job in jobs.iter()` inside it. To yield owned items, use `for job in make_jobs()` directly.

The macro consumes each iterable once and buffers retained items before drawing, including items beyond the viewport. Bound large inputs before layout, for example with `jobs.into_iter().take(limit)`. An empty loop takes up no space. Use `List` for scrolling within one rectangle.

In a repeated size expression, `continue` skips that item and `break` ends collection before adding it. In a repeated tag's draw expressions, `continue` skips to the next item and `break` ends that loop's drawing. Their rectangles and gaps stay assigned, and following siblings keep their positions. Use `.filter(…)` or `.take_while(…)` on the input to remove rows from the split.

### Layout evaluation order

1. Choose conditional branches in source order, short-circuiting each `if` chain. Inactive branches evaluate no sizes, iterators or props.
2. Visit the chosen children in source order. Evaluate each size once. For a repeated child, evaluate the iterable once and size each item as it arrives.
3. Evaluate the gap once and split the area once when there are constraints. A child clipped to zero cells still participates.
4. Draw the children in order. Built-ins follow Ratatui constructor and builder order. For example, `List` evaluates items, highlight symbol, highlight style and then state. Custom props evaluate in written order after the size is removed.

Each nested layout starts this sequence when its parent draws it.

## Custom components

`<Title text={title} />` calls `Title.render(frame, area, TitleProps { text: title })`. Bring the component, props type and any render trait into scope.

The built-in names are `Column`, `Row`, `Widget`, `Paragraph` and `List`. If your component was named `List` or `Paragraph`, rename both the component and its props. For example, import `use my_ui::{List as UserList, ListProps as UserListProps};` and write `<UserList items={users} />`.

Only the immediate parent consumes a size. In a `Column`, `<Panel height={1} width={20} state={data} />` passes `width` and `state` to `PanelProps`. In a `Row`, `<Panel width={20} state={data} />` uses `width` for the slot. Rename the prop to `content_width` if the component needs it in both layouts. A root component receives all of its props, and custom props such as `state`, `key` and callbacks belong to the component in every position.

### Define a component with a function

```rust
mod profile {
    use ratatui_rsx::component;

    #[component]
    pub(super) fn profile(login: &str, bio: &str) {
        let heading = format!("@{login}");
        view! {
            <Column>
                <Paragraph height={1} text={heading} />
                <Paragraph fill={1} text={bio} />
            </Column>
        }
    }
}

use profile::{Profile, ProfileProps};
use ratatui::{Frame, layout::Rect};
use ratatui_rsx::view;

fn draw(frame: &mut Frame, area: Rect, login: &str, bio: &str) {
    view! { frame, area, <Profile login={login} bio={bio} /> }
}
```

`#[component]` turns a snake_case name such as `user_profile` into `UserProfile` and `UserProfileProps`. Both generated types and their public interface use the function's visibility. Import both at the call site, as you would for a handwritten component.

Use named parameters in a synchronous function without generics or a return annotation. Props can be owned values or contain borrows such as `&mut ListState`, `Option<&str>` and `&[&str]`. Elided references in data and placeholders such as `Option<User<'_>>` share an inferred draw lifetime. Explicit `'static` references and the independent lifetimes of function pointers and `Fn` signatures keep their usual Rust meaning.

End the function with a bare `view!` containing one root tag or conditional. The attribute supplies the frame and assigned rectangle to that view after running your local Rust statements.

## Inspect a view

Run the independently versioned CLI from this checkout. Give `expand` one complete body of a regular `view!` invocation, either on stdin or as a file path.

```sh
cargo run --quiet -p ratatui-rsx-cli -- expand <<'RSX'
frame, area,
<Profile login={selected} bio={bio} />
RSX
```

The printed Rust shows `Profile.render(frame, area, ProfileProps { login: selected, bio: bio })`. If Rust cannot find `ProfileProps`, import it alongside `Profile`. If you write `bIo` or omit `bio`, Rust checks the generated struct literal and points to the tag or prop in your view. Expressions such as `login={&bio}` and `bio={{ bio.push('!'); &bio }}` conflict for a mutable `String` because the first field borrows it while the second field tries to mutate it.

## Runnable examples

From the repository root, run `cargo run --example search` or substitute another name below. Each example prints a fixture and exits.

| Name | What to look for |
| --- | --- |
| [search](https://github.com/dmk/ratatui-rsx/blob/main/examples/search.rs) | A profile component with borrowed props inside a results screen |
| [dashboard](https://github.com/dmk/ratatui-rsx/blob/main/examples/dashboard.rs) | A row and progress gauge per build job, alongside equivalent handwritten Ratatui |
| [results](https://github.com/dmk/ratatui-rsx/blob/main/examples/results.rs) | A stateful list that disappears on narrow screens and returns at the same scroll position |
| [filter](https://github.com/dmk/ratatui-rsx/blob/main/examples/filter.rs) | An optional log filter that returns its row and gap when closed |
| [dialog](https://github.com/dmk/ratatui-rsx/blob/main/examples/dialog.rs) | A view inside a centered popup drawn over a plain Ratatui editor |

Run `cargo test --examples` for the rendering checks or `make verify` for the workspace.

See the [changelog](https://github.com/dmk/ratatui-rsx/blob/main/release/CHANGELOG.md) for release notes.

## License

[MIT](https://github.com/dmk/ratatui-rsx/blob/main/LICENSE)
