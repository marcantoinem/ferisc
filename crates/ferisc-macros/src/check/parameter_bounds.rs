//! What the `assert!`s of a program say about its parameters.

use std::collections::HashMap;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{
    BinOp, Block, Expr, ExprBinary, ExprLit, ExprMethodCall, ExprRange, Lit, Macro, RangeLimits,
    Token,
};

/// Longest range kept.
const VALUE_LIMIT_COUNT: i128 = 4096;

/// The values that a program accepts for its parameters, as far as its
/// `assert!`s name them: `(1..=32).contains(&steps)`,
/// `[1, 2, 4].contains(&width)`, `n < 128`.
#[derive(Default)]
pub struct ParameterBounds {
    /// Values by name. Keyed Usage.
    values: HashMap<String, Vec<i128>>,
}

impl ParameterBounds {
    pub fn from_block(block: &Block) -> Self {
        let mut bounds = ParameterBounds::default();
        bounds.visit_block(block);
        bounds
    }

    /// The values named for a parameter, `None` when there are none.
    pub fn values_of(&self, parameter: &str) -> Option<&[i128]> {
        self.values.get(parameter).map(Vec::as_slice)
    }
}

impl ParameterBounds {
    /// Several conditions on a name all hold.
    fn narrow(&mut self, name: String, values: Vec<i128>) {
        match self.values.get_mut(&name) {
            Some(known) => known.retain(|value| values.contains(value)),
            None => drop(self.values.insert(name, values)),
        }
    }
}

impl<'ast> Visit<'ast> for ParameterBounds {
    // The conditions of `assert!`s are tokens to `syn`: parse them.
    fn visit_macro(&mut self, mac: &'ast Macro) {
        if !mac.path.is_ident("assert") {
            return;
        }
        let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
        let args = mac.parse_body_with(parser).unwrap_or_default();
        if let Some(condition) = args.first() {
            Visit::visit_expr(self, condition);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        visit::visit_expr_method_call(self, call);
        if let Some((name, values)) = membership(call) {
            self.narrow(name, values);
        }
    }

    fn visit_expr_binary(&mut self, binary: &'ast ExprBinary) {
        visit::visit_expr_binary(self, binary);
        if let Some((name, values)) = comparison(binary) {
            self.narrow(name, values);
        }
    }
}

/// `values.contains(&name)`.
fn membership(call: &ExprMethodCall) -> Option<(String, Vec<i128>)> {
    if call.method != "contains" || call.args.len() != 1 {
        return None;
    }
    let Expr::Reference(arg) = &call.args[0] else {
        return None;
    };
    let name = name(&arg.expr)?;
    Some((name, literal_values(&call.receiver)?))
}

/// `name <= 3`, `name < 128`.
fn comparison(binary: &ExprBinary) -> Option<(String, Vec<i128>)> {
    let bound = literal(&binary.right)?;
    let high = match binary.op {
        BinOp::Le(_) => bound,
        BinOp::Lt(_) => bound - 1,
        _ => return None,
    };
    let values = (0..=high.min(VALUE_LIMIT_COUNT)).collect();
    Some((name(&binary.left)?, values))
}

/// The values of a range or of an array of literals.
fn literal_values(expr: &Expr) -> Option<Vec<i128>> {
    match expr {
        Expr::Array(array) => array.elems.iter().map(literal).collect(),
        other => range_values(other),
    }
}

fn range_values(expr: &Expr) -> Option<Vec<i128>> {
    match expr {
        Expr::Range(range) => literal_range(range),
        Expr::Paren(node) => range_values(&node.expr),
        Expr::Group(node) => range_values(&node.expr),
        _ => None,
    }
}

fn literal_range(range: &ExprRange) -> Option<Vec<i128>> {
    let low = literal(range.start.as_deref()?)?;
    let end = literal(range.end.as_deref()?)?;
    let high = match range.limits {
        RangeLimits::Closed(_) => end,
        RangeLimits::HalfOpen(_) => end - 1,
    };
    Some((low..=high.min(low + VALUE_LIMIT_COUNT)).collect())
}

fn literal(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Int(int), ..
        }) => int.base10_parse().ok(),
        _ => None,
    }
}

fn name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn values_of_n(block: Block) -> Option<Vec<i128>> {
        let bounds = ParameterBounds::from_block(&block);
        bounds.values_of("n").map(<[i128]>::to_vec)
    }

    #[test]
    fn each_form_names_its_values() {
        let range = values_of_n(parse_quote!({
            assert!((1..=3).contains(&n), "steps");
        }));
        assert_eq!(range, Some(vec![1, 2, 3]));
        let array = values_of_n(parse_quote!({
            assert!([1, 4].contains(&n));
        }));
        assert_eq!(array, Some(vec![1, 4]));
        let below = values_of_n(parse_quote!({
            assert!(n < 3);
        }));
        assert_eq!(below, Some(vec![0, 1, 2]));
    }

    #[test]
    fn conditions_add_up() {
        let both = values_of_n(parse_quote!({
            assert!((2..9).contains(&n));
            assert!(n <= 3 && m <= 1);
        }));
        assert_eq!(both, Some(vec![2, 3]));
    }

    #[test]
    fn other_conditions_say_nothing() {
        let unnamed = values_of_n(parse_quote!({
            assert!(n > 3);
            assert!((1..m).contains(&n));
        }));
        assert_eq!(unnamed, None);
    }
}
