//! Shared parser and code generator for the inline macro and CLI.
mod component;
mod parse;

pub use component::expand_component;
use parse::{Child, Node, Repetition, View};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::{Error, Pat, Result, ext::IdentExt};

/// Expand a view body into a Rust block that draws directly into the frame.
pub fn expand(tokens: TokenStream) -> Result<TokenStream> {
    let View { frame, area, root } = syn::parse2(tokens)?;
    root.draw(&frame, &area)
}

impl Child {
    fn draw(self, frame: &Ident, area: &Ident) -> Result<TokenStream> {
        match self {
            Self::Tag(node) => node.draw(frame, area),
            Self::For(repetition) => Err(Error::new(
                repetition.for_token.span,
                "repeated children must be inside a Row or Column",
            )),
            Self::If(conditional) => {
                let mut conditions = Vec::new();
                let mut draws = Vec::new();
                for (condition, node) in conditional.branches {
                    conditions.push(condition);
                    draws.push(node.draw(frame, area)?);
                }
                let fallback = match conditional.fallback {
                    Some(node) => node.draw(frame, area)?,
                    None => quote!({}),
                };
                Ok(quote! {{ #(if #conditions #draws else)* #fallback }})
            }
        }
    }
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
                if self
                    .children
                    .iter()
                    .any(|child| !matches!(child, Child::Tag(_)))
                {
                    return self.draw_dynamic_layout(frame, area, vertical, layout, spacing);
                }
                let mut slots = Vec::new();
                let mut constraints = Vec::new();
                let mut draws = Vec::new();
                for (i, child) in self.children.into_iter().enumerate() {
                    let Child::Tag(mut child) = child else {
                        unreachable!("if and for children use a dynamic split");
                    };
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

    fn draw_dynamic_layout(
        self,
        frame: &Ident,
        area: &Ident,
        vertical: bool,
        layout: TokenStream,
        spacing: Option<TokenStream>,
    ) -> Result<TokenStream> {
        let constraints = Ident::new("__rsx_constraints", Span::mixed_site());
        let rectangles = Ident::new("__rsx_rectangles", Span::mixed_site());
        let slots = Ident::new("__rsx_slots", Span::mixed_site());
        let slot = Ident::new("__rsx_slot", Span::mixed_site());
        let remaining = Ident::new("__rsx_remaining", Span::mixed_site());
        let take_slot = quote! {
            let (&#slot, #remaining) = #slots.split_first().expect("one slot per visible child");
            #slots = #remaining;
        };
        let has_repetition = self
            .children
            .iter()
            .any(|child| matches!(child, Child::For(_)));
        let add_size = |size| {
            if has_repetition {
                quote!(#constraints.extend(#size);)
            } else {
                size
            }
        };
        let mut selections = Vec::new();
        let mut sizes = Vec::new();
        let mut draws = Vec::new();

        for (i, child) in self.children.into_iter().enumerate() {
            match child {
                Child::Tag(mut node) => {
                    let size = node.constraint(vertical)?;
                    let draw = node.draw(frame, &slot)?;
                    sizes.push(add_size(quote!(::core::option::Option::Some(#size))));
                    draws.push(quote! {{ #take_slot #draw }});
                }
                Child::For(repetition) => {
                    let Repetition {
                        binding,
                        iterable,
                        mut node,
                        ..
                    } = *repetition;
                    let items = format_ident!("__rsx_items_{i}", span = Span::mixed_site());
                    let item = Ident::new("__rsx_item", Span::mixed_site());
                    let item_slots = Ident::new("__rsx_item_slots", Span::mixed_site());
                    let size = node.constraint(vertical)?;
                    let draw_frame = Ident::new("__rsx_draw_frame", Span::mixed_site());
                    // A binding may be used in only one phase. Respect caller lint levels.
                    let mark_used = match &binding {
                        Pat::Ident(binding) => {
                            let name = &binding.ident;
                            Some(quote!(let _ = &#name;))
                        }
                        _ => None,
                    };
                    let shadows_frame = matches!(&binding, Pat::Ident(binding)
                        if binding.ident.unraw() == frame.unraw());
                    let (draw, reborrow) = if shadows_frame {
                        (
                            node.draw(&draw_frame, &slot)?,
                            Some(quote!(let #draw_frame = &mut *#frame;)),
                        )
                    } else {
                        (node.draw(frame, &slot)?, None)
                    };
                    // Borrow for sizing so drawing can still move non-Copy props out of an item.
                    sizes.push(quote! {
                        let mut #items = ::std::vec::Vec::new();
                        for #item in #iterable {
                            let #binding = &#item;
                            #mark_used
                            #constraints.push(#size);
                            #items.push(#item);
                        }
                    });
                    // Drawing can break out of this loop without returning slots to the parent.
                    draws.push(quote! {{
                        let (#item_slots, #remaining) = #slots.split_at(#items.len());
                        #slots = #remaining;
                        for (#item, &#slot) in #items.into_iter().zip(#item_slots) {
                            #reborrow
                            let #binding = #item;
                            #mark_used
                            #draw
                        }
                    }});
                }
                Child::If(conditional) => {
                    let branch = format_ident!("__rsx_branch_{i}", span = Span::mixed_site());
                    let mut conditions = Vec::new();
                    let mut branch_sizes = Vec::new();
                    let mut branch_draws = Vec::new();
                    for (condition, mut node) in conditional.branches {
                        conditions.push(condition);
                        branch_sizes.push(node.constraint(vertical)?);
                        branch_draws.push(node.draw(frame, &slot)?);
                    }
                    let indices: Vec<_> = (0..conditions.len()).collect();
                    let fallback_index = conditions.len();
                    let (fallback_size, fallback_draw) = match conditional.fallback {
                        Some(mut node) => {
                            let size = node.constraint(vertical)?;
                            let draw = node.draw(frame, &slot)?;
                            (
                                quote!(::core::option::Option::Some(#size)),
                                quote!({ #take_slot #draw }),
                            )
                        }
                        None => (quote!(::core::option::Option::None), quote!({})),
                    };
                    selections.push(quote! {
                        let #branch = #(if #conditions { #indices } else)* { #fallback_index };
                    });
                    sizes.push(add_size(quote! {
                        match #branch {
                            #(#indices => ::core::option::Option::Some(#branch_sizes),)*
                            _ => #fallback_size,
                        }
                    }));
                    draws.push(quote! {
                        match #branch {
                            #(#indices => { #take_slot #branch_draws },)*
                            _ => #fallback_draw,
                        }
                    });
                }
            }
        }
        let (collect_sizes, nonempty, layout_constraints) = if has_repetition {
            (
                quote! {
                    let mut #constraints = ::std::vec::Vec::new();
                    #(#sizes)*
                },
                quote!(!#constraints.is_empty()),
                quote!(#constraints),
            )
        } else {
            (
                quote!(let #constraints = [#(#sizes),*];),
                quote!(#constraints.iter().any(::core::option::Option::is_some)),
                quote!(#constraints.iter().copied().flatten()),
            )
        };
        Ok(quote! {{
            #(#selections)*
            #collect_sizes
            if #nonempty {
                let #rectangles = ::ratatui::layout::Layout::#layout(#layout_constraints)
                    #spacing.split(#area);
                let mut #slots = &#rectangles[..];
                #(#draws)*
            }
        }})
    }

    fn constraint(&mut self, vertical: bool) -> Result<TokenStream> {
        let (length, min) = if vertical {
            ("height", "min_height")
        } else {
            ("width", "min_width")
        };
        let axis = [(length, "Length"), (min, "Min"), ("fill", "Fill")];
        let mut sizes = self
            .attrs
            .iter()
            .enumerate()
            .filter_map(|(index, (name, _))| {
                axis.iter()
                    .find(|(attr, _)| name == *attr)
                    .map(|(_, kind)| (index, *kind))
            });
        let (index, kind) = sizes.next().ok_or_else(|| {
            Error::new(self.tag.span(), format!("expected {length}, {min} or fill"))
        })?;
        if let Some((conflict, _)) = sizes.next() {
            return Err(Error::new(
                self.attrs[conflict].0.span(),
                "use only one size per child",
            ));
        }
        let (_, expr) = self.attrs.remove(index);
        let kind = format_ident!("{kind}");
        Ok(quote!(::ratatui::layout::Constraint::#kind(#expr)))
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

    #[test]
    fn diagnoses_invalid_conditional_branches() {
        let cases = [
            (
                quote!({ if ready {} }),
                "expected one tag in this conditional branch",
            ),
            (
                quote!({if ready { <Panel /><Panel /> }}),
                "expected one tag in this conditional branch",
            ),
            (
                quote!(<Column>{if ready { <Panel height={1} /> } else { <Panel /> }}</Column>),
                "expected height, min_height or fill",
            ),
            (
                quote!(<Row>{if ready { <Panel width={1} fill={1} /> }}</Row>),
                "use only one size per child",
            ),
            (
                quote!({if let Some(v) = value { <Panel value={v} /> }}),
                "conditional children do not support pattern bindings",
            ),
            (
                quote!({if ready && let Some(v) = value { <Panel value={v} /> }}),
                "conditional children do not support pattern bindings",
            ),
        ];
        for (input, expected) in cases {
            let error = expand(quote!(frame, area, #input)).unwrap_err();
            assert_eq!(error.to_string(), expected, "{input}");
        }
    }

    #[test]
    fn diagnoses_invalid_repeated_children() {
        let cases = [
            (
                quote!({for item in items { <Paragraph text={item} /> }}),
                "repeated children must be inside a Row or Column",
            ),
            (
                quote!(<Column>{for item in items {}}</Column>),
                "expected one tag in this repeated child",
            ),
            (
                quote!(<Column>{for item in items { <Panel /><Panel /> }}</Column>),
                "expected one tag in this repeated child",
            ),
            (
                quote!(<Column>{for (a, b) in items { <Panel height={1} /> }}</Column>),
                "expected a binding name or `_`",
            ),
            (
                quote!(<Row>{for item in items { <Panel width={1} fill={1} /> }}</Row>),
                "use only one size per child",
            ),
        ];
        for (input, expected) in cases {
            let error = expand(quote!(frame, area, #input)).unwrap_err();
            assert_eq!(error.to_string(), expected, "{input}");
        }
    }
}
