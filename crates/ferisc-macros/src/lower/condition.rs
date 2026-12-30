//! Conditions the hardware can jump on.

use super::modifiers::Modifiers;
use crate::vocabulary::{ExprView, Register, SourceTokens, Word};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{BinOp, Error, Expr, ExprBinary, ExprCall, UnOp};

/// A test of the state machine and the jump it stands for.
pub struct Condition {
    /// `ferisc::isa::Cond` variant that jumps.
    pub cond: TokenStream,
    /// The test holds when the hardware does **not** jump.
    pub negated: bool,
    pub modifiers: Modifiers,
}

impl Condition {
    /// What can be tested, for error messages.
    pub const EXPECTED: &str = "conditions are `x == 0`, `y == 0`, `x != y`, `dec(x)`, `dec(y)`, `jmp_pin()`, \
                                `osr_empty()` and their negations";

    /// `None` when `expr` does not involve the state machine: Rust decides
    /// it at build time.
    pub fn from_expr(expr: &Expr) -> syn::Result<Option<Self>> {
        let mut modifiers = Modifiers::default();
        let mut negated = false;
        let mut inner = modifiers.strip(expr)?;
        while let Some((operand, inverts)) = unwrapped(inner) {
            negated ^= inverts;
            inner = modifiers.strip(operand)?;
        }
        if modifiers.has_fifo_option() {
            return Err(Error::new_spanned(
                expr,
                "`if_full`, `if_empty` and `noblock` belong to `push()` and `pull()`",
            ));
        }
        let Some(test) = HardwareTest::from_expr(inner)? else {
            return Self::build_time(expr, inner, &modifiers);
        };
        Ok(Some(Condition {
            cond: test.to_cond(),
            negated: negated ^ test.inverted,
            modifiers,
        }))
    }
}

impl Condition {
    /// Checks a condition left to Rust.
    fn build_time(expr: &Expr, inner: &Expr, modifiers: &Modifiers) -> syn::Result<Option<Self>> {
        if SourceTokens::from_node(inner).mentions_register() {
            return Err(Error::new_spanned(
                inner,
                format!("the state machine cannot test this; {}", Self::EXPECTED),
            ));
        }
        if !modifiers.is_empty() {
            return Err(Error::new_spanned(
                expr,
                "`side` and `delay` apply to a jump, and this condition is decided at build time",
            ));
        }
        Ok(None)
    }
}

/// The operand of parentheses or of a `!`, and whether it was inverted.
fn unwrapped(expr: &Expr) -> Option<(&Expr, bool)> {
    match expr {
        Expr::Paren(paren) => Some((&paren.expr, false)),
        Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => Some((&unary.expr, true)),
        _ => None,
    }
}

/// One test of the jump instruction.
#[derive(Debug, PartialEq, Eq)]
struct HardwareTest {
    /// `ferisc::isa::Cond` variant.
    variant: &'static str,
    /// The jump is taken when the test does not hold.
    inverted: bool,
}

impl HardwareTest {
    fn from_expr(expr: &Expr) -> syn::Result<Option<Self>> {
        match expr {
            Expr::Binary(binary) => Ok(Self::from_comparison(binary)),
            Expr::Call(call) => Self::from_call(call),
            _ => Ok(None),
        }
    }

    fn from_comparison(binary: &ExprBinary) -> Option<Self> {
        let is_equality = match binary.op {
            BinOp::Eq(_) => true,
            BinOp::Ne(_) => false,
            _ => return None,
        };
        let (left, right) = (ExprView::new(&binary.left), ExprView::new(&binary.right));
        match (left.register(), right.register()) {
            (Some(register), None) if right.is_zero() => Self::zero(register, is_equality),
            (None, Some(register)) if left.is_zero() => Self::zero(register, is_equality),
            (Some(Register::X), Some(Register::Y)) | (Some(Register::Y), Some(Register::X)) => {
                Some(HardwareTest {
                    variant: "XNotY",
                    inverted: is_equality,
                })
            }
            _ => None,
        }
    }

    /// `register == 0`, or `register != 0`.
    fn zero(register: Register, is_equality: bool) -> Option<Self> {
        let variant = match register {
            Register::X => "XZero",
            Register::Y => "YZero",
            _ => return None,
        };
        Some(HardwareTest {
            variant,
            inverted: !is_equality,
        })
    }

    fn from_call(call: &ExprCall) -> syn::Result<Option<Self>> {
        let name = Word::from_call(call).map(|word| word.ident.to_string());
        let (variant, inverted) = match (name.as_deref(), call.args.len()) {
            (Some("dec"), 1) => (Self::countdown(&call.args[0])?, false),
            (Some("jmp_pin"), 0) => ("Pin", false),
            (Some("osr_empty"), 0) => ("OsrNotEmpty", true),
            _ => return Ok(None),
        };
        Ok(Some(HardwareTest { variant, inverted }))
    }

    fn countdown(counter: &Expr) -> syn::Result<&'static str> {
        match ExprView::new(counter).register() {
            Some(Register::X) => Ok("XDec"),
            Some(Register::Y) => Ok("YDec"),
            _ => Err(Error::new_spanned(counter, "`dec` counts down `x` or `y`")),
        }
    }

    fn to_cond(&self) -> TokenStream {
        let variant = format_ident!("{}", self.variant);
        quote!(::ferisc::isa::Cond::#variant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn read(expr: Expr) -> Result<Option<(String, bool)>, String> {
        let condition = Condition::from_expr(&expr).map_err(|error| error.to_string())?;
        Ok(condition.map(|c| {
            let variant = c.cond.to_string();
            let variant = variant.rsplit(' ').next().expect("a variant");
            (variant.to_string(), c.negated)
        }))
    }

    fn jump(variant: &str, negated: bool) -> Result<Option<(String, bool)>, String> {
        Ok(Some((variant.to_string(), negated)))
    }

    #[test]
    fn comparisons_read_both_ways() {
        assert_eq!(read(parse_quote!(x == 0)), jump("XZero", false));
        assert_eq!(read(parse_quote!(0 != y)), jump("YZero", true));
        assert_eq!(read(parse_quote!(y == x)), jump("XNotY", true));
    }

    #[test]
    fn negations_cancel() {
        assert_eq!(read(parse_quote!(!(!dec(y)))), jump("YDec", false));
        assert_eq!(read(parse_quote!(!osr_empty())), jump("OsrNotEmpty", false));
    }

    #[test]
    fn rust_keeps_the_other_tests() {
        assert_eq!(read(parse_quote!(n == 0)), Ok(None));
    }

    #[test]
    fn a_test_the_hardware_lacks_is_refused() {
        let error = read(parse_quote!(x == 3)).expect_err("a refusal");
        assert!(error.starts_with("the state machine cannot test this"));
        let error = read(parse_quote!(dec(osr))).expect_err("a refusal");
        assert_eq!(error, "`dec` counts down `x` or `y`");
    }

    #[test]
    fn a_build_time_test_takes_no_modifier() {
        let error = read(parse_quote!(ready.side(1))).expect_err("a refusal");
        assert!(error.contains("decided at build time"));
    }
}
