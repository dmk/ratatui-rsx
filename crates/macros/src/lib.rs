use proc_macro::TokenStream;

/// Draw rows, columns, paragraphs, lists, prebuilt widgets and custom components.
/// Pass frame and area identifiers, then a root tag or a braced conditional.
/// Use a braced `for` inside a row or column to draw one tag per item.
/// Each layout child needs a size on its parent's axis or a `fill` weight.
/// Only visible children and yielded items take up layout space.
/// The caller must have a direct dependency named `ratatui`.
/// Pass a mutable borrow of the caller's `ListState` as `state` to preserve scrolling.
#[proc_macro]
pub fn view(tokens: TokenStream) -> TokenStream {
    ratatui_rsx_codegen::expand(tokens.into())
        .unwrap_or_else(|err| err.into_compile_error())
        .into()
}

/// Turn a function with named props and a final `view!` into a reusable component.
/// Import both generated types to call the component from another module.
#[proc_macro_attribute]
pub fn component(args: TokenStream, item: TokenStream) -> TokenStream {
    ratatui_rsx_codegen::expand_component(args.into(), item.into())
        .unwrap_or_else(|err| err.into_compile_error())
        .into()
}
