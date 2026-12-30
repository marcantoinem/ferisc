//! The argument of `wait`.

use crate::vocabulary::{ExprView, Word};
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::{BinOp, Error, Expr, ExprCall, UnOp};

const USAGE: &str = "expected `pin(n)`, `gpio(n)` or `irq(n)`, alone, negated with `!`, or compared with `== level`, or `deadline()`";

/// The operands of a `wait` instruction, as tokens.
pub struct WaitCondition {
    pub polarity: TokenStream,
    /// `ferisc::isa::WaitSource` variant.
    pub source: TokenStream,
    pub index: TokenStream,
}

impl WaitCondition {
    /// Reads `pin(n)`, `gpio(n)` or `irq(n)`, optionally `!`-negated or
    /// compared to a level, or `deadline()`.
    pub fn from_expr(expr: &Expr) -> syn::Result<Self> {
        match ExprView::new(expr).unparenthesized() {
            Expr::Call(call) if is_deadline(call) => Ok(WaitCondition {
                polarity: quote!(1u8),
                source: quote!(::ferisc::isa::WaitSource::Time),
                index: quote!(0u8),
            }),
            Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => {
                Self::from_source(&unary.expr, quote!(0u8))
            }
            Expr::Binary(binary) if matches!(binary.op, BinOp::Eq(_)) => {
                Self::from_source(&binary.left, binary.right.to_token_stream())
            }
            other => Self::from_source(other, quote!(1u8)),
        }
    }

    fn from_source(expr: &Expr, polarity: TokenStream) -> syn::Result<Self> {
        let Some((source, index)) = source(ExprView::new(expr).unparenthesized()) else {
            return Err(Error::new_spanned(expr, USAGE));
        };
        let source = format_ident!("{source}");
        Ok(WaitCondition {
            polarity,
            source: quote!(::ferisc::isa::WaitSource::#source),
            index: index.to_token_stream(),
        })
    }
}

fn is_deadline(call: &ExprCall) -> bool {
    Word::from_call(call).is_some_and(|word| word.ident == "deadline") && call.args.is_empty()
}

/// The `WaitSource` variant that `expr` names, and its index.
fn source(expr: &Expr) -> Option<(&'static str, &Expr)> {
    let Expr::Call(call) = expr else {
        return None;
    };
    let name = Word::from_call(call)?.ident.to_string();
    let source = match (name.as_str(), call.args.len()) {
        ("pin", 1) => "Pin",
        ("gpio", 1) => "Gpio",
        ("irq", 1) => "Irq",
        _ => return None,
    };
    Some((source, &call.args[0]))
}
