//! What an option is given.

use super::field_set::FieldSet;
use syn::parse::ParseStream;
use syn::{Error, Expr, Ident, Token, parenthesized, token};

pub enum OptionValue {
    /// `name = value`
    Value(Expr),
    /// `shift(out_right, autopull, pull_threshold = 8)`: the default with
    /// these fields changed, a bare flag meaning `true`.
    Fields(Vec<(Ident, Option<Expr>)>),
}

impl OptionValue {
    /// Reads what follows the name of `option`; `is_flag` lets the name stand
    /// alone.
    pub fn from_input(option: &Ident, is_flag: bool, input: ParseStream) -> syn::Result<Self> {
        if input.peek(token::Paren) {
            return Self::fields(option, input);
        }
        if is_flag && !input.peek(Token![=]) {
            return Ok(OptionValue::Value(syn::parse_quote!(true)));
        }
        input.parse::<Token![=]>()?;
        Ok(OptionValue::Value(input.parse()?))
    }
}

impl OptionValue {
    fn fields(option: &Ident, input: ParseStream) -> syn::Result<Self> {
        let Some(known) = FieldSet::from_option(option) else {
            return Err(Error::new(
                option.span(),
                format!("write `{option} = value`"),
            ));
        };
        let content;
        parenthesized!(content in input);
        let mut fields = Vec::new();
        while !content.is_empty() {
            let field: Ident = content.parse()?;
            let value = Self::field_value(&content)?;
            known.check(option, &field, value.is_some())?;
            fields.push((field, value));
            if !content.is_empty() {
                content.parse::<Token![,]>()?;
            }
        }
        Ok(OptionValue::Fields(fields))
    }

    fn field_value(content: ParseStream) -> syn::Result<Option<Expr>> {
        match content.parse::<Option<Token![=]>>()? {
            Some(_) => content.parse().map(Some),
            None => Ok(None),
        }
    }
}
