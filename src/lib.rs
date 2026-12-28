#![doc = include_str!("../README.md")]

/// Generate a component and its props from a function with a final `view!`.
///
/// Elided lifetimes in borrowed data props share an inferred draw lifetime.
///
/// Rust checks required props at the call site.
///
/// ```compile_fail,E0063
/// # use ratatui::{Frame, layout::Rect};
/// # use ratatui_rsx::{component, view};
/// # #[component]
/// # fn title(text: &str) { view! { <Paragraph text={text} /> } }
/// # fn draw(frame: &mut Frame, area: Rect) {
/// view! { frame, area, <Title /> }
/// # }
/// ```
///
/// ```compile_fail,E0560
/// # use ratatui::{Frame, layout::Rect};
/// # use ratatui_rsx::{component, view};
/// # #[component]
/// # fn title(text: &str) { view! { <Paragraph text={text} /> } }
/// # fn draw(frame: &mut Frame, area: Rect) {
/// view! { frame, area, <Title txet={"Results"} /> }
/// # }
/// ```
pub use ratatui_rsx_macros::component;
/// Draw one root tag or conditional into a Ratatui frame and rectangle.
///
/// Layout children can be conditional or repeated. A repetition buffers a
/// finite input once before splitting the area and drawing its children.
pub use ratatui_rsx_macros::view;
