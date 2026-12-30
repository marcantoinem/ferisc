//! Side-set, delay and `push`/`pull` options of one statement.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Error, Expr, ExprMethodCall};

/// What a statement adds to its instruction, each modifier at most once.
#[derive(Default)]
pub struct Modifiers {
    side: Option<Expr>,
    delay: Option<Expr>,
    if_full: bool,
    if_empty: bool,
    noblock: bool,
}

impl Modifiers {
    /// The modifiers given by the attributes of a statement.
    pub fn from_attributes(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut modifiers = Modifiers::default();
        for attr in attrs {
            modifiers.add_attribute(attr)?;
        }
        Ok(modifiers)
    }

    pub fn is_empty(&self) -> bool {
        self.side.is_none() && self.delay.is_none() && !self.has_fifo_option()
    }

    /// One of the options of `push()` and `pull()` is there.
    pub fn has_fifo_option(&self) -> bool {
        self.if_full || self.if_empty || self.noblock
    }

    pub fn if_full(&self) -> bool {
        self.if_full
    }

    pub fn if_empty(&self) -> bool {
        self.if_empty
    }

    pub fn noblock(&self) -> bool {
        self.noblock
    }

    /// `.side(..).delay(..)` to append to an emitted instruction.
    pub fn to_chain(&self) -> TokenStream {
        let (side, delay) = (self.to_side_chain(), self.delay.iter());
        quote!(#side #(.delay(#delay))*)
    }

    /// The side-set alone: what the extra jumps of a construct inherit.
    pub fn to_side_chain(&self) -> TokenStream {
        let side = self.side.iter();
        quote!(#(.side(#side))*)
    }

    /// Adds the side-set and the delay of `other`.
    pub fn add(&mut self, other: Modifiers) -> syn::Result<()> {
        if let Some(side) = other.side {
            set_once(&mut self.side, side, "side")?;
        }
        other
            .delay
            .map_or(Ok(()), |delay| set_once(&mut self.delay, delay, "delay"))
    }

    /// Takes the trailing `.side(n)`, `.delay(n)` and option calls of
    /// `expr`. Returns what they apply to.
    pub fn strip<'a>(&mut self, mut expr: &'a Expr) -> syn::Result<&'a Expr> {
        while let Some(inner) = self.strip_layer(expr)? {
            expr = inner;
        }
        Ok(expr)
    }
}

impl Modifiers {
    fn add_attribute(&mut self, attr: &Attribute) -> syn::Result<()> {
        if attr.path().is_ident("side") {
            return set_once(&mut self.side, attr.parse_args()?, "side");
        }
        if attr.path().is_ident("delay") {
            return set_once(&mut self.delay, attr.parse_args()?, "delay");
        }
        Err(Error::new_spanned(
            attr,
            "unknown attribute, expected `#[side(n)]` or `#[delay(n)]`",
        ))
    }

    fn strip_layer<'a>(&mut self, expr: &'a Expr) -> syn::Result<Option<&'a Expr>> {
        match expr {
            Expr::MethodCall(call) => self.strip_method(call),
            Expr::Paren(paren) if matches!(&*paren.expr, Expr::MethodCall(_)) => {
                Ok(Some(&paren.expr))
            }
            _ => Ok(None),
        }
    }

    fn strip_method<'a>(&mut self, call: &'a ExprMethodCall) -> syn::Result<Option<&'a Expr>> {
        match call.method.to_string().as_str() {
            "side" => set_once(&mut self.side, one_value(call)?, "side")?,
            "delay" => set_once(&mut self.delay, one_value(call)?, "delay")?,
            "if_full" => self.if_full = no_value(call)?,
            "if_empty" => self.if_empty = no_value(call)?,
            "noblock" => self.noblock = no_value(call)?,
            _ => return Ok(None),
        }
        Ok(Some(&call.receiver))
    }
}

fn set_once(slot: &mut Option<Expr>, value: Expr, name: &str) -> syn::Result<()> {
    if slot.is_some() {
        return Err(Error::new_spanned(&value, format!("`{name}` given twice")));
    }
    *slot = Some(value);
    Ok(())
}

fn one_value(call: &ExprMethodCall) -> syn::Result<Expr> {
    match call.args.len() {
        1 => Ok(call.args[0].clone()),
        _ => Err(Error::new_spanned(
            call,
            format!("`.{}(n)` takes one value", call.method),
        )),
    }
}

/// `true`, for a method without argument.
fn no_value(call: &ExprMethodCall) -> syn::Result<bool> {
    match call.args.len() {
        0 => Ok(true),
        _ => Err(Error::new_spanned(
            call,
            format!("`.{}()` takes no argument", call.method),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::ToTokens;
    use syn::parse_quote;

    fn refusal(expr: Expr) -> String {
        match Modifiers::default().strip(&expr) {
            Ok(_) => panic!("accepted"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn methods_are_taken_off_the_instruction() {
        let expr: Expr = parse_quote!((pull().noblock()).delay(2).side(1));
        let mut modifiers = Modifiers::default();
        let inner = modifiers.strip(&expr).expect("modifiers");
        assert_eq!(inner.to_token_stream().to_string(), "pull ()");
        assert!(modifiers.noblock());
        let chain = modifiers.to_chain().to_string();
        assert_eq!(chain, quote!(.side(1).delay(2)).to_string());
    }

    #[test]
    fn a_modifier_is_given_once() {
        assert_eq!(
            refusal(parse_quote!(nop().side(1).side(0))),
            "`side` given twice"
        );
    }

    #[test]
    fn arguments_are_counted() {
        assert_eq!(
            refusal(parse_quote!(nop().delay())),
            "`.delay(n)` takes one value"
        );
        assert_eq!(
            refusal(parse_quote!(pull().noblock(1))),
            "`.noblock()` takes no argument"
        );
    }
}
