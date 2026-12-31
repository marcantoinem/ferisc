use syn::{FnArg, Ident, ItemFn, Pat, PatIdent, PatType, Type};

/// The types a timing check gives values to.
const KINDS: [&str; 11] = [
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "bool",
];

/// A parameter as the timing contract sees it.
pub struct Parameter {
    pub name: Ident,
    /// `u8`, `u16`, ..., `bool`; `None` for any other type.
    pub kind: Option<String>,
}

impl Parameter {
    /// The plain name that `input` binds, if it is one.
    pub fn name(input: &FnArg) -> Option<&PatIdent> {
        let FnArg::Typed(typed) = input else {
            return None;
        };
        match &*typed.pat {
            Pat::Ident(pat) => Some(pat),
            _ => None,
        }
    }

    /// The parameters of `function` that are plain names.
    pub fn from_function(function: &ItemFn) -> Vec<Self> {
        let inputs = function.sig.inputs.iter();
        inputs.filter_map(Self::from_input).collect()
    }

    fn from_input(input: &FnArg) -> Option<Self> {
        let FnArg::Typed(PatType { ty, .. }) = input else {
            return None;
        };
        Some(Parameter {
            name: Self::name(input)?.ident.clone(),
            kind: kind(ty),
        })
    }
}

fn kind(ty: &Type) -> Option<String> {
    let Type::Path(path) = ty else {
        return None;
    };
    let kind = path.path.get_ident()?.to_string();
    KINDS.contains(&kind.as_str()).then_some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn only_numbers_have_a_kind() {
        let function = parse_quote!(
            fn f(a: u8, (b, c): (u8, u8), d: &str, e: bool, g: std::primitive::u8) {}
        );
        let parameters = Parameter::from_function(&function);
        let kinds: Vec<_> = parameters
            .iter()
            .map(|p| (p.name.to_string(), p.kind.as_deref()))
            .collect();
        let name = |name: &str| name.to_string();
        assert_eq!(
            kinds,
            [
                (name("a"), Some("u8")),
                (name("d"), None),
                (name("e"), Some("bool")),
                (name("g"), None),
            ]
        );
    }
}
