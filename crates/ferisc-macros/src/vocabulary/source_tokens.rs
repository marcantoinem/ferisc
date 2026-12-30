//! Questions about tokens that no syntax tree answers.

use super::Register;
use proc_macro2::{Ident, TokenStream, TokenTree};
use quote::ToTokens;

/// What the printing of tokens spaces out, and how people write it.
const SPACINGS: [(&str, &str); 7] = [
    (" (", "("),
    ("( ", "("),
    (" )", ")"),
    (" ,", ","),
    (" . ", "."),
    (" ;", ";"),
    ("! ", "!"),
];

/// The tokens of a piece of program, looked through at any depth.
pub struct SourceTokens(TokenStream);

impl SourceTokens {
    pub fn from_node(node: impl ToTokens) -> Self {
        SourceTokens(node.to_token_stream())
    }

    pub fn mentions_register(&self) -> bool {
        any_ident(self.0.clone(), &|ident| {
            Register::from_ident(ident).is_some()
        })
    }

    pub fn mentions_name(&self, name: &str) -> bool {
        any_ident(self.0.clone(), &|ident| ident == name)
    }

    /// The source on one line, as error messages quote it.
    pub fn to_text(&self) -> String {
        SPACINGS
            .iter()
            .fold(self.0.to_string(), |text, (spaced, tight)| {
                text.replace(spaced, tight)
            })
    }
}

fn any_ident(tokens: TokenStream, wanted: &dyn Fn(&Ident) -> bool) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => wanted(&ident),
        TokenTree::Group(group) => any_ident(group.stream(), wanted),
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn names_are_found_inside_groups() {
        let tokens = SourceTokens::from_node(quote!(f(1, [a + osr])));
        assert!(tokens.mentions_register());
        assert!(tokens.mentions_name("a"));
        assert!(!tokens.mentions_name("b"));
    }

    #[test]
    fn text_reads_like_the_source() {
        let tokens = SourceTokens::from_node(quote!(set(pins, 1).delay(3);));
        assert_eq!(tokens.to_text(), "set(pins, 1).delay(3);");
    }
}
