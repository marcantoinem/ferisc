//! Whether a loop is ever left.

use syn::visit::{self, Visit};
use syn::{ExprBreak, ExprForLoop, ExprLoop, ExprReturn, ExprWhile};

/// Looks for a way out of a loop in its body.
pub struct BreakFinder<'a> {
    /// Name of the loop, if it has one.
    name: Option<&'a syn::Ident>,
    /// Loops entered since.
    depth: usize,
    found: bool,
}

impl<'a> BreakFinder<'a> {
    /// Whether `node` contains a `break` out of it, or a `return`.
    pub fn find(node: &'a ExprLoop) -> bool {
        let mut finder = BreakFinder {
            name: node.label.as_ref().map(|label| &label.name.ident),
            depth: 0,
            found: false,
        };
        finder.visit_block(&node.body);
        finder.found
    }
}

impl<'ast> Visit<'ast> for BreakFinder<'_> {
    fn visit_expr_break(&mut self, node: &'ast ExprBreak) {
        self.found |= match &node.label {
            Some(label) => self.name == Some(&label.ident),
            None => self.depth == 0,
        };
    }

    // `return` restarts the program, which is not where a wrapped loop restarts.
    fn visit_expr_return(&mut self, _: &'ast ExprReturn) {
        self.found = true;
    }

    fn visit_expr_loop(&mut self, node: &'ast ExprLoop) {
        self.depth += 1;
        visit::visit_expr_loop(self, node);
        self.depth -= 1;
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.depth += 1;
        visit::visit_expr_while(self, node);
        self.depth -= 1;
    }

    fn visit_expr_for_loop(&mut self, node: &'ast ExprForLoop) {
        self.depth += 1;
        visit::visit_expr_for_loop(self, node);
        self.depth -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn a_break_counts_for_the_loop_it_leaves() {
        assert!(BreakFinder::find(&parse_quote!(loop {
            if a {
                break;
            }
        })));
        assert!(BreakFinder::find(&parse_quote!('a: loop {
            loop {
                break 'a;
            }
        })));
        assert!(!BreakFinder::find(&parse_quote!(loop {
            loop {
                break;
            }
        })));
        assert!(!BreakFinder::find(&parse_quote!('a: loop {
            'b: loop {
                break 'b;
            }
        })));
    }

    #[test]
    fn a_return_leaves_every_loop() {
        assert!(BreakFinder::find(&parse_quote!(loop {
            for i in a {
                return;
            }
        })));
    }
}
