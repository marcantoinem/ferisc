use super::OptionValue;
use syn::parse::{Parse, ParseStream};
use syn::{Error, Expr, Ident, Token};

/// Every option.
const NAMES: [&str; 8] = [
    "side_set",
    "out_count",
    "set_count",
    "jmp_irq",
    "wait_timeout",
    "shift",
    "coder",
    "timing",
];

/// Options that a bare name turns on.
const FLAG_NAMES: [&str; 1] = ["wait_timeout"];

/// Options of a program, each at most once.
#[derive(Default)]
pub struct ProgramOptions(
    /// Arrival Usage: in the order given. Keyed Usage: by name, among a few.
    Vec<(Ident, OptionValue)>,
);

impl ProgramOptions {
    pub fn is_name(ident: &Ident) -> bool {
        NAMES.iter().any(|name| ident == name)
    }

    pub fn is_flag_name(ident: &Ident) -> bool {
        FLAG_NAMES.iter().any(|name| ident == name)
    }

    /// Reads what follows the name of an option: `= value` or `(fields)`.
    pub fn parse_option(&mut self, name: Ident, input: ParseStream) -> syn::Result<()> {
        if !Self::is_name(&name) {
            let names = NAMES.join(", ");
            return Err(Error::new(
                name.span(),
                format!("unknown option `{name}`, expected one of {names}"),
            ));
        }
        if self.names().any(|seen| *seen == name) {
            return Err(Error::new(name.span(), format!("`{name}` is given twice")));
        }
        let value = OptionValue::from_input(&name, Self::is_flag_name(&name), input)?;
        self.0.push((name, value));
        Ok(())
    }

    pub fn names(&self) -> impl Iterator<Item = &Ident> {
        self.0.iter().map(|(name, _)| name)
    }

    pub fn option_named(&self, name: &str) -> Option<&OptionValue> {
        let found = self.0.iter().find(|(option, _)| option == name);
        found.map(|(_, value)| value)
    }

    /// The value of an option written `name = value`.
    pub fn value_named(&self, name: &str) -> Option<&Expr> {
        match self.option_named(name) {
            Some(OptionValue::Value(value)) => Some(value),
            _ => None,
        }
    }
}

/// `#[program]`, `#[program(side_set = 1, out_count = 1, shift(autopull))]`.
impl Parse for ProgramOptions {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut options = ProgramOptions::default();
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            options.parse_option(name, input)?;
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refusal(text: &str) -> String {
        match syn::parse_str::<ProgramOptions>(text) {
            Ok(_) => panic!("`{text}` is accepted"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn options_keep_their_order() {
        let options: ProgramOptions =
            syn::parse_str("wait_timeout, side_set = 1, shift(autopull)").expect("options");
        let names: Vec<_> = options.names().map(ToString::to_string).collect();
        assert_eq!(names, ["wait_timeout", "side_set", "shift"]);
        assert!(options.value_named("wait_timeout").is_some());
        assert!(options.value_named("shift").is_none());
    }

    #[test]
    fn an_unknown_name_is_refused() {
        assert!(refusal("sideset = 1").starts_with("unknown option `sideset`"));
        assert!(refusal("shift(foo)").starts_with("`shift` has no field `foo`"));
    }

    #[test]
    fn an_option_is_given_once() {
        assert_eq!(
            refusal("side_set = 1, side_set = 2"),
            "`side_set` is given twice"
        );
    }

    #[test]
    fn a_value_is_required() {
        assert_eq!(refusal("side_set(1)"), "write `side_set = value`");
        assert_eq!(
            refusal("shift(push_threshold)"),
            "give `push_threshold` a value: `push_threshold = n`"
        );
    }
}
