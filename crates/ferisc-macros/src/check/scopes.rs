//! Which name is worth what.

use super::value::Value;
use std::collections::HashMap;
use syn::visit::Visit;
use syn::{Pat, PatIdent, Type};

/// Names in scope, by block.
#[derive(Debug, Default)]
pub struct Scopes {
    /// The innermost scope last. Arrival Usage, each scope Keyed Usage.
    scopes: Vec<HashMap<String, Value>>,
}

impl Scopes {
    /// The outer scope of a function: what it sees from its file.
    pub fn from_names(names: HashMap<String, Value>) -> Self {
        Scopes {
            scopes: vec![names],
        }
    }

    pub fn enter(&mut self, names: HashMap<String, Value>) {
        self.scopes.push(names);
    }

    pub fn leave(&mut self) {
        self.scopes.pop();
    }

    /// The value of `name`, unknown when nothing here defines it.
    pub fn value_of(&self, name: &str) -> Value {
        let mut found = self.scopes.iter().rev().filter_map(|scope| scope.get(name));
        found.next().cloned().unwrap_or(Value::Unknown)
    }

    pub fn bind(&mut self, name: String, value: Value) {
        let scope = self.scopes.last_mut().expect("a scope");
        scope.insert(name, value);
    }

    /// Binds the names of a `let` pattern.
    pub fn bind_pattern(&mut self, pat: &Pat, value: Value) {
        match pat {
            Pat::Ident(ident) if ident.subpat.is_none() => {
                self.bind(ident.ident.to_string(), value);
            }
            Pat::Tuple(tuple) => self.bind_tuple(tuple.elems.iter().collect(), value),
            Pat::Type(typed) => self.bind_pattern(&typed.pat, typed_as(value, &typed.ty)),
            other => self.bind_unknown(other),
        }
    }
}

impl Scopes {
    fn bind_tuple(&mut self, pats: Vec<&Pat>, value: Value) {
        let items = match value {
            Value::List(items) if items.len() == pats.len() => items,
            _ => vec![Value::Unknown; pats.len()],
        };
        for (pat, item) in pats.into_iter().zip(items) {
            self.bind_pattern(pat, item);
        }
    }

    /// Any name in another pattern is unknown.
    fn bind_unknown(&mut self, pat: &Pat) {
        struct NameBinder<'a>(&'a mut Scopes);
        impl<'ast> Visit<'ast> for NameBinder<'_> {
            fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
                self.0.bind(node.ident.to_string(), Value::Unknown);
            }
        }
        NameBinder(self).visit_pat(pat);
    }
}

/// The value of a variable declared as `ty`.
fn typed_as(value: Value, ty: &Type) -> Value {
    match (value, ty) {
        (Value::Int(n), Type::Path(_)) => Value::from_wrapped(n, ty),
        (value, _) => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{Stmt, parse_quote};

    fn bound(stmt: Stmt, value: Value) -> Scopes {
        let Stmt::Local(local) = stmt else {
            panic!("not a `let`");
        };
        let mut scopes = Scopes::from_names(HashMap::new());
        scopes.bind_pattern(&local.pat, value);
        scopes
    }

    #[test]
    fn an_inner_scope_hides_an_outer_one() {
        let mut scopes = bound(parse_quote!(let n = 0;), Value::Int(1));
        scopes.enter(HashMap::from([("n".to_string(), Value::Int(2))]));
        assert_eq!(scopes.value_of("n"), Value::Int(2));
        scopes.leave();
        assert_eq!(scopes.value_of("n"), Value::Int(1));
    }

    #[test]
    fn a_tuple_shares_its_list() {
        let pair = Value::List(vec![Value::Int(1), Value::Bool(true)]);
        let scopes = bound(parse_quote!(let (a, b) = 0;), pair);
        assert_eq!(scopes.value_of("b"), Value::Bool(true));
        let scopes = bound(parse_quote!(let (a, b) = 0;), Value::Int(3));
        assert_eq!(scopes.value_of("a"), Value::Unknown);
    }

    #[test]
    fn a_declared_type_wraps() {
        let scopes = bound(parse_quote!(let n: u8 = 0;), Value::Int(300));
        assert_eq!(scopes.value_of("n"), Value::Int(44));
    }

    #[test]
    fn another_pattern_hides_its_names() {
        let mut scopes = bound(parse_quote!(let n = 0;), Value::Int(1));
        let Stmt::Local(local) = parse_quote!(let Some(n) = 0;) else {
            panic!("not a `let`");
        };
        scopes.bind_pattern(&local.pat, Value::Int(2));
        assert_eq!(scopes.value_of("n"), Value::Unknown);
    }
}
