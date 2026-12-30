//! What a program can use from the file it is written in.

use super::evaluator::Evaluator;
use super::program_file::ProgramFile;
use super::value::Value;
use crate::lower::BodyCompiler;
use crate::vocabulary::SourceTokens;
use std::collections::HashMap;
use std::rc::Rc;
use syn::{Attribute, File, FnArg, Item, ItemConst, ItemFn, Pat, Type};

/// The top-level items of a file that a check can follow. An item under
/// `#[cfg]` may not be the one compiled, and is left out.
#[derive(Clone, Default)]
pub struct FileItems {
    /// The uppercase `const`s, evaluated: parameters are lowercase, so these
    /// can never be shadowed. Keyed Usage.
    pub consts: HashMap<String, Value>,
    /// `#[fragment]` functions: parameter names and lowered body, as text
    /// (tokens hold handles that only live through one macro call). Keyed
    /// Usage.
    pub fragments: HashMap<String, (Vec<String>, String)>,
}

impl FileItems {
    pub fn from_file(file: &File) -> Self {
        FileItems {
            consts: consts(file),
            fragments: file.items.iter().filter_map(fragment).collect(),
        }
    }
}

fn is_always_compiled(attrs: &[Attribute]) -> bool {
    !attrs.iter().any(|attr| attr.path().is_ident("cfg"))
}

/// Each constant sees those above it.
fn consts(file: &File) -> HashMap<String, Value> {
    let mut consts = HashMap::new();
    for item in &file.items {
        let Item::Const(item) = item else {
            continue;
        };
        let name = item.ident.to_string();
        if !is_always_compiled(&item.attrs) || !name.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        let value = const_value(item, &consts);
        consts.insert(name, value);
    }
    consts
}

fn const_value(item: &ItemConst, consts: &HashMap<String, Value>) -> Value {
    let file = Rc::new(ProgramFile::default());
    let mut evaluator = Evaluator::new(file, consts.clone(), false);
    match (evaluator.evaluate(&item.expr), &*item.ty) {
        (Ok(Value::Int(n)), ty @ Type::Path(_)) => Value::from_wrapped(n, ty),
        (Ok(Value::Bool(b)), _) => Value::Bool(b),
        _ => Value::Unknown,
    }
}

fn fragment(item: &Item) -> Option<(String, (Vec<String>, String))> {
    let Item::Fn(function) = item else {
        return None;
    };
    let is_fragment = |attr: &Attribute| attr.path().is_ident("fragment");
    if !is_always_compiled(&function.attrs) || !function.attrs.iter().any(is_fragment) {
        return None;
    }
    let body = BodyCompiler::compile(&function.block.stmts, false);
    if SourceTokens::from_node(&body).mentions_name("compile_error") {
        return None;
    }
    let names = parameter_names(function)?;
    Some((
        function.sig.ident.to_string(),
        (names, format!("{{ {body} }}")),
    ))
}

/// `None` when a parameter is not a plain name.
fn parameter_names(function: &ItemFn) -> Option<Vec<String>> {
    function
        .sig
        .inputs
        .iter()
        .map(|input| match input {
            FnArg::Typed(typed) => match &*typed.pat {
                Pat::Ident(ident) => Some(ident.ident.to_string()),
                _ => None,
            },
            FnArg::Receiver(_) => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(text: &str) -> FileItems {
        FileItems::from_file(&syn::parse_file(text).expect("a file"))
    }

    #[test]
    fn constants_build_on_each_other() {
        let consts = items(
            "const LOW: u8 = 3; const HIGH: u8 = LOW * 100; const NAME: &str = \"a\";
             const OTHER: u8 = other(); const lower: u8 = 1;",
        )
        .consts;
        assert_eq!(consts["HIGH"], Value::Int(44));
        assert_eq!(consts["NAME"], Value::Unknown);
        assert_eq!(consts["OTHER"], Value::Unknown);
        assert!(!consts.contains_key("lower"));
    }

    #[test]
    fn a_conditional_item_is_left_out() {
        let items = items("#[cfg(a)] const A: u8 = 1; #[cfg(a)] #[fragment] fn f() { nop(); }");
        assert!(items.consts.is_empty());
        assert!(items.fragments.is_empty());
    }

    #[test]
    fn fragments_with_plain_parameters_can_be_followed() {
        let fragments = items(
            "#[fragment] fn a(n: u8) { set(x, n); }
             #[fragment] fn b((n, _): (u8, u8)) { set(x, n); }
             #[fragment] fn c() { set(osr, 1); }
             fn d() {}",
        )
        .fragments;
        assert_eq!(fragments.keys().collect::<Vec<_>>(), ["a"]);
        assert_eq!(fragments["a"].0, ["n"]);
    }
}
