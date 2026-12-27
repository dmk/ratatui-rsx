# Changelog

Add each version under a heading like `## [0.1.0]` or `## [0.1.0] - 2026-12-27`. The publish workflow uses that section as the GitHub release notes.

## [0.1.0] - 2026-12-27

First public release. Add a declarative pane to an existing Ratatui app with the `view!` macro.

- Compose `Row` and `Column` layouts with fixed lengths, minimum lengths, fill weights, and gaps.
- Draw text with `Paragraph` and items with `List`. Pass a mutable borrow of your `ListState` to preserve selection and scrolling across draws.
- Use `Widget` for prebuilt and third-party widgets. Define custom components with typed props, including borrowed data.
- Explore Search, Results, Dashboard, and Dialog in the runnable examples.
- The minimum supported Rust version is 1.88. The examples use Ratatui 0.30.2.
