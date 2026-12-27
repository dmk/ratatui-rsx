//! Shared parser and code generator for the inline macro and CLI.
mod component;
mod parse;

pub use component::expand_component;
use parse::{Node, View};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Result};

/// Expand a view body into a Rust block that draws directly into the frame.
pub fn expand(tokens: TokenStream) -> Result<TokenStream> {
    let View { frame, area, root } = syn::parse2(tokens)?;
    root.draw(&frame, &area)
}

impl Node {
    fn draw(mut self, frame: &Ident, area: &Ident) -> Result<TokenStream> {
        match self.tag.to_string().as_str() {
            "Column" | "Row" => {
                let vertical = self.tag == "Column";
                let layout = if vertical {
                    quote!(vertical)
                } else {
                    quote!(horizontal)
                };
                let spacing = self.take("gap").map(|gap| quote!(.spacing(#gap)));
                self.reject_extra_attrs()?;
                let mut slots = Vec::new();
                let mut constraints = Vec::new();
                let mut draws = Vec::new();
                for (i, mut child) in self.children.into_iter().enumerate() {
                    let slot = format_ident!("__rsx_slot_{i}", span = Span::mixed_site());
                    constraints.push(child.constraint(vertical)?);
                    draws.push(child.draw(frame, &slot)?);
                    slots.push(slot);
                }
                Ok(quote! {{
                    let [#(#slots),*] = ::ratatui::layout::Layout::#layout([#(#constraints),*])
                        #spacing.areas(#area);
                    #(#draws)*
                }})
            }
            "Widget" => {
                let value = self.required("value")?;
                self.reject_extra_attrs()?;
                Ok(quote! {{ #frame.render_widget(#value, #area); }})
            }
            "Paragraph" => {
                let text = self.required("text")?;
                let wrap = self.take("wrap").map(|wrap| quote!(.wrap(#wrap)));
                self.reject_extra_attrs()?;
                Ok(quote! {{
                    #frame.render_widget(::ratatui::widgets::Paragraph::new(#text) #wrap, #area);
                }})
            }
            "List" => {
                let items = self.required("items")?;
                let symbol = self
                    .take("highlight_symbol")
                    .map(|s| quote!(.highlight_symbol(#s)));
                let style = self
                    .take("highlight_style")
                    .map(|s| quote!(.highlight_style(#s)));
                let state = self.take("state");
                self.reject_extra_attrs()?;
                let list = quote!(::ratatui::widgets::List::new(#items) #symbol #style);
                match state {
                    Some(state) => {
                        Ok(quote! {{ #frame.render_stateful_widget(#list, #area, #state); }})
                    }
                    None => Ok(quote! {{ #frame.render_widget(#list, #area); }}),
                }
            }
            _ => {
                let tag = self.tag;
                let props = format_ident!("{tag}Props", span = tag.span());
                let fields = self
                    .attrs
                    .into_iter()
                    .map(|(key, expr)| quote!(#key: #expr));
                Ok(quote! {{ #tag.render(#frame, #area, #props { #(#fields),* }); }})
            }
        }
    }

    fn constraint(&mut self, vertical: bool) -> Result<TokenStream> {
        let (length, min) = if vertical {
            ("height", "min_height")
        } else {
            ("width", "min_width")
        };
        let mut size = None;
        for (attr, kind) in [(length, "Length"), (min, "Min"), ("fill", "Fill")] {
            if let Some(expr) = self.take(attr) {
                if size.is_some() {
                    return Err(Error::new_spanned(expr, "use only one size per child"));
                }
                let kind = format_ident!("{kind}");
                size = Some(quote!(::ratatui::layout::Constraint::#kind(#expr)));
            }
        }
        size.ok_or_else(|| Error::new(self.tag.span(), format!("expected {length}, {min} or fill")))
    }

    fn required(&mut self, key: &str) -> Result<syn::Expr> {
        self.take(key)
            .ok_or_else(|| Error::new(self.tag.span(), format!("{} needs {key}={{...}}", self.tag)))
    }

    fn reject_extra_attrs(&self) -> Result<()> {
        if let Some((attr, _)) = self.attrs.first() {
            return Err(Error::new(
                attr.span(),
                format!("unsupported attribute `{attr}` on {}", self.tag),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_parent_axis_consumes_component_props() {
        let mut panel: Node = syn::parse_quote!(<Panel height={1} width={20} state={data} />);
        panel.constraint(true).unwrap();
        assert!(panel.take("width").is_some());
        assert!(panel.take("state").is_some());

        let mut panel: Node = syn::parse_quote!(<Panel width={20} state={data} />);
        panel.constraint(false).unwrap();
        assert!(panel.take("width").is_none());
        assert!(panel.take("state").is_some());
    }

    #[test]
    fn rejects_invalid_views_before_rust_codegen() {
        let cases = [
            (quote!(<Row></Column>), "expected </Row>"),
            (quote!(<Column></Column>), "empty layout"),
            (quote!(<Row><Title height={2} /></Row>), "expected width"),
            (
                quote!(<Row><Panel fill={1} width={20} /></Row>),
                "only one size",
            ),
            (
                quote!(<Column><Title height={2} fill={1} /></Column>),
                "only one size",
            ),
            (quote!(<Title name={1} name={2} />), "duplicate attribute"),
            (quote!(<Widget />), "needs value"),
            (quote!(<Paragraph />), "Paragraph needs text={...}"),
            (quote!(<List state={state} />), "List needs items={...}"),
            (
                quote!(<List items={names} selected={index} />),
                "unsupported attribute `selected` on List",
            ),
            (
                quote!(<Paragraph text={title} warp={wrap} />),
                "unsupported attribute `warp` on Paragraph",
            ),
            (
                quote!(<Widget value={item} unknown={true} />),
                "unsupported attribute",
            ),
        ];
        for (input, expected) in cases {
            let error = expand(quote!(frame, area, #input)).unwrap_err();
            assert!(error.to_string().contains(expected), "{input} gave {error}");
        }
    }
}
