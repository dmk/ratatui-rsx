use syn::{
    Error, Expr, Ident, Result, Token, braced,
    parse::{Parse, ParseStream},
};

pub(crate) struct View {
    pub frame: Ident,
    pub area: Ident,
    pub root: Child,
}

pub(crate) enum Child {
    Tag(Node),
    If(Conditional),
}

pub(crate) struct Conditional {
    pub branches: Vec<(Expr, Node)>,
    pub fallback: Option<Node>,
}

pub(crate) struct Node {
    pub tag: Ident,
    pub attrs: Vec<(Ident, Expr)>,
    pub children: Vec<Child>,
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

impl Parse for Child {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(syn::token::Brace) {
            let body;
            braced!(body in input);
            let conditional = body.parse()?;
            if !body.is_empty() {
                return Err(body.error("expected one conditional child"));
            }
            Ok(Self::If(conditional))
        } else {
            input.parse().map(Self::Tag)
        }
    }
}

impl Parse for Conditional {
    fn parse(input: ParseStream) -> Result<Self> {
        let branch = |input: ParseStream| {
            input.parse::<Token![if]>()?;
            let condition = input.call(Expr::parse_without_eager_brace)?;
            reject_pattern_binding(&condition)?;
            Ok::<_, Error>((condition, parse_branch_tag(input)?))
        };
        let mut branches = vec![branch(input)?];
        let mut fallback = None;
        while input.peek(Token![else]) {
            input.parse::<Token![else]>()?;
            if input.peek(Token![if]) {
                branches.push(branch(input)?);
            } else {
                fallback = Some(parse_branch_tag(input)?);
                break;
            }
        }
        Ok(Self { branches, fallback })
    }
}

fn reject_pattern_binding(condition: &Expr) -> Result<()> {
    match condition {
        Expr::Let(binding) => Err(Error::new(
            binding.let_token.span,
            "conditional children do not support pattern bindings",
        )),
        Expr::Binary(expr) => {
            reject_pattern_binding(&expr.left)?;
            reject_pattern_binding(&expr.right)
        }
        Expr::Group(expr) => reject_pattern_binding(&expr.expr),
        Expr::Paren(expr) => reject_pattern_binding(&expr.expr),
        _ => Ok(()),
    }
}

fn parse_branch_tag(input: ParseStream) -> Result<Node> {
    let body;
    braced!(body in input);
    if !body.peek(Token![<]) {
        return Err(Error::new(
            body.span(),
            "expected one tag in this conditional branch",
        ));
    }
    let tag = body.parse()?;
    if !body.is_empty() {
        return Err(body.error("expected one tag in this conditional branch"));
    }
    Ok(tag)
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
