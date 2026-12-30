//! The options of a settings directive.

use super::number::Number;

/// `name` or `name=value`.
#[derive(Debug, Clone, Copy)]
pub struct DirectiveOption<'a> {
    pub name: &'a str,
    pub value: Option<&'a str>,
}

impl<'a> DirectiveOption<'a> {
    pub fn from_word(word: &'a str) -> Self {
        match word.split_once('=') {
            Some((name, value)) => DirectiveOption {
                name: name.trim(),
                value: Some(value.trim()),
            },
            None => DirectiveOption {
                name: word,
                value: None,
            },
        }
    }

    /// The value of a flag: a bare name sets it.
    pub fn to_flag(self) -> Result<bool, String> {
        match self.value {
            None | Some("true" | "1") => Ok(true),
            Some("false" | "0") => Ok(false),
            Some(other) => Err(format!("expected true or false, got `{other}`")),
        }
    }

    pub fn to_number(self) -> Result<Number, String> {
        let name = self.name;
        let value = self
            .value
            .ok_or_else(|| format!("`{name}` takes a value: `{name}=n`"))?;
        Number::from_text(value)
    }

    /// The value when it is 0 to `max`.
    pub fn at_most(self, max: u8) -> Result<u8, String> {
        self.to_number()?.at_most(max, self.name)
    }
}
