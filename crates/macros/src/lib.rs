use proc_macro::TokenStream;

/// Draw a tree of rows, columns, widgets and stateless components.
/// Pass frame and area identifiers, then a single root element. Each child of
/// a layout needs a size on its parent's axis or a `fill` weight.
/// The caller must have a direct dependency named `ratatui`.
#[proc_macro]
pub fn view(tokens: TokenStream) -> TokenStream {
    ratatui_rsx_codegen::expand(tokens.into())
        .unwrap_or_else(|err| err.into_compile_error())
        .into()
}
