use syn::{
    Error, Expr, Ident, Result, Token, braced,
    parse::{Parse, ParseStream},
};

pub(crate) struct View {
    pub frame: Ident,
    pub area: Ident,
    pub root: Node,
}

pub(crate) struct Node {
    pub tag: Ident,
    pub attrs: Vec<(Ident, Expr)>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn take(&mut self, key: &str) -> Option<Expr> {
        let i = self.attrs.iter().position(|(name, _)| name == key)?;
        Some(self.attrs.remove(i).1)
    }
}

impl Parse for View {
    fn parse(input: ParseStream) -> Result<Self> {
        let frame = input.parse()?;
        input.parse::<Token![,]>()?;
        let area = input.parse()?;
        input.parse::<Token![,]>()?;
        Ok(Self {
            frame,
            area,
            root: input.parse()?,
        })
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![<]>()?;
        let tag: Ident = input.parse()?;
        let mut attrs: Vec<(Ident, Expr)> = Vec::new();
        while input.peek(Ident) {
            let name: Ident = input.parse()?;
            if attrs.iter().any(|(key, _)| key == &name) {
                return Err(Error::new(name.span(), "duplicate attribute"));
            }
            input.parse::<Token![=]>()?;
            let body;
            braced!(body in input);
            attrs.push((name, body.parse()?));
            if !body.is_empty() {
                return Err(body.error("expected a single Rust expression"));
            }
        }
        let mut children = Vec::new();
        if tag == "Row" || tag == "Column" {
            input.parse::<Token![>]>()?;
            while !(input.peek(Token![<]) && input.peek2(Token![/])) {
                children.push(input.parse()?);
            }
            input.parse::<Token![<]>()?;
            input.parse::<Token![/]>()?;
            let close: Ident = input.parse()?;
            if close != tag {
                return Err(Error::new(close.span(), format!("expected </{tag}>")));
            }
            if children.is_empty() {
                return Err(Error::new(tag.span(), "empty layout"));
            }
        } else {
            input.parse::<Token![/]>()?;
        }
        input.parse::<Token![>]>()?;
        Ok(Self {
            tag,
            attrs,
            children,
        })
    }
}
