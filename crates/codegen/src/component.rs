use heck::ToUpperCamelCase;
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::{
    Error, Expr, FnArg, ItemFn, Lifetime, ParenthesizedGenericArguments, Pat, Result, ReturnType,
    Stmt, TypeBareFn, TypeReference,
    ext::IdentExt,
    visit_mut::{self, VisitMut},
};

use crate::parse::Child;

struct PropLifetimes {
    draw: Lifetime,
    used: bool,
}

impl VisitMut for PropLifetimes {
    fn visit_type_reference_mut(&mut self, reference: &mut TypeReference) {
        if reference.lifetime.is_none() {
            reference.lifetime = Some(self.draw.clone());
            self.used = true;
        }
        visit_mut::visit_type_reference_mut(self, reference);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
        if lifetime.ident == "_" {
            *lifetime = self.draw.clone();
            self.used = true;
        }
    }

    // Function pointers and Fn signatures have their own lifetime elision.
    fn visit_type_bare_fn_mut(&mut self, _: &mut TypeBareFn) {}
    fn visit_parenthesized_generic_arguments_mut(&mut self, _: &mut ParenthesizedGenericArguments) {
    }

    // Types inside const expressions do not borrow from the draw.
    fn visit_expr_mut(&mut self, _: &mut Expr) {}
}

/// Expand a function component into a component, its props type and a render method.
pub fn expand_component(args: TokenStream, item: TokenStream) -> Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(args, "component takes no arguments"));
    }
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
    } = syn::parse2(item)?;
    if sig.constness.is_some()
        || sig.asyncness.is_some()
        || sig.unsafety.is_some()
        || sig.abi.is_some()
        || sig.variadic.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
        || !matches!(sig.output, ReturnType::Default)
    {
        return Err(Error::new_spanned(
            sig,
            "component expects a safe, synchronous function without generics or a return type",
        ));
    }

    let name = sig.ident.unraw().to_string().to_upper_camel_case();
    let mut tag: Ident = syn::parse_str(&name)
        .map_err(|_| Error::new(sig.ident.span(), "expected a valid component name"))?;
    tag.set_span(sig.ident.span());
    if matches!(
        name.as_str(),
        "Column" | "Row" | "Widget" | "Paragraph" | "List"
    ) {
        return Err(Error::new(tag.span(), format!("{tag} is a built-in tag")));
    }
    let props = format_ident!("{tag}Props");

    let mut lifetimes = PropLifetimes {
        draw: Lifetime::new("'__rsx_props", Span::mixed_site()),
        used: false,
    };
    let mut bindings = Vec::new();
    let mut fields = Vec::new();
    for arg in sig.inputs {
        let FnArg::Typed(mut param) = arg else {
            return Err(Error::new_spanned(arg, "component expects named props"));
        };
        let Pat::Ident(binding) = *param.pat else {
            return Err(Error::new_spanned(
                param.pat,
                "component expects named props",
            ));
        };
        if !param.attrs.is_empty() || binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(Error::new_spanned(
                binding,
                "component expects plain named props",
            ));
        }
        lifetimes.visit_type_mut(&mut param.ty);
        let field = &binding.ident;
        let ty = &param.ty;
        fields.push(quote!(#vis #field: #ty));
        bindings.push(binding);
    }
    let PropLifetimes {
        draw: lifetime,
        used,
    } = lifetimes;
    let props_generics = used.then(|| quote!(<#lifetime>));
    let render_generics = used.then(|| quote!(<'_>));

    let mut statements = block.stmts;
    let view = match statements.pop() {
        Some(Stmt::Macro(stmt)) => stmt.mac,
        Some(Stmt::Expr(Expr::Macro(expr), _)) => expr.mac,
        Some(last) => return Err(Error::new_spanned(last, "component must end with view!")),
        None => return Err(Error::new(tag.span(), "component must end with view!")),
    };
    if !view.path.is_ident("view") {
        return Err(Error::new_spanned(
            view.path,
            "component must end with view!",
        ));
    }

    let frame = Ident::new("__rsx_frame", Span::mixed_site());
    let area = Ident::new("__rsx_area", Span::mixed_site());
    let values = Ident::new("__rsx_props", Span::mixed_site());
    let root: Child = syn::parse2(view.tokens)?;
    let draw = root.draw(&frame, &area)?;

    let conditional_attrs: Vec<_> = attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
        .collect();
    let lint_attrs = attrs.iter().filter(|attr| {
        matches!(
            attr.path().get_ident().map(Ident::to_string).as_deref(),
            Some("allow" | "expect" | "warn" | "deny" | "forbid")
        )
    });

    Ok(quote! {
        #(#attrs)*
        #vis struct #tag;

        #(#conditional_attrs)*
        #vis struct #props #props_generics {
            #(#fields),*
        }

        #(#conditional_attrs)*
        impl #tag {
            #(#lint_attrs)*
            #vis fn render(
                &self,
                #frame: &mut ::ratatui::Frame<'_>,
                #area: ::ratatui::layout::Rect,
                #values: #props #render_generics,
            ) {
                let #props { #(#bindings),* } = #values;
                #(#statements)*
                #draw
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsupported_component_syntax() {
        let cases = [
            (
                quote!(
                    fn profile() {}
                ),
                "must end with view!",
            ),
            (
                quote!(
                    fn profile() {
                        other! {}
                    }
                ),
                "must end with view!",
            ),
            (
                quote!(
                    fn profile((login, bio): (&str, &str)) {
                        view! {}
                    }
                ),
                "expects named props",
            ),
            (
                quote!(
                    async fn profile() {
                        view! {}
                    }
                ),
                "expects a safe, synchronous function",
            ),
            (
                quote!(
                    fn profile() {
                        view! { <Paragraph /> }
                    }
                ),
                "Paragraph needs text={...}",
            ),
            (
                quote!(
                    fn list() {
                        view! {}
                    }
                ),
                "List is a built-in tag",
            ),
        ];
        for (item, expected) in cases {
            let error = expand_component(TokenStream::new(), item.clone()).unwrap_err();
            assert!(error.to_string().contains(expected), "{item} gave {error}");
        }
        let error = expand_component(
            quote!(extra),
            quote!(
                fn profile() {}
            ),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "component takes no arguments");
    }
}
