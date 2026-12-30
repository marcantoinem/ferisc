//! The options written with fields.

use syn::{Error, Ident};

/// Fields that an option such as `shift(..)` takes.
#[derive(Debug, Clone, Copy)]
pub struct FieldSet {
    /// Fields that may stand alone, meaning `true`.
    pub flags: &'static [&'static str],
    pub values: &'static [&'static str],
}

impl FieldSet {
    /// Fields of `ferisc::config::Shift`.
    const SHIFT: FieldSet = FieldSet {
        flags: &["autopush", "autopull", "in_right", "out_right"],
        values: &["push_threshold", "pull_threshold", "tx_link"],
    };
    /// Fields of `ferisc::config::Coder`.
    const CODER: FieldSet = FieldSet {
        flags: &[
            "tx",
            "rx",
            "nrzi",
            "stuff_ones",
            "resync",
            "manchester",
            "crc32",
        ],
        values: &["stuff_len", "bit_steps", "crc_poly", "crc_poly32"],
    };
    /// Fields of the program's timing contract.
    const TIMING: FieldSet = FieldSet {
        flags: &["data_dependent", "computed_jump"],
        values: &["steps", "after_wait"],
    };

    /// The fields of `option`, if it takes any.
    pub fn from_option(option: &Ident) -> Option<Self> {
        match option.to_string().as_str() {
            "shift" => Some(Self::SHIFT),
            "coder" => Some(Self::CODER),
            "timing" => Some(Self::TIMING),
            _ => None,
        }
    }

    /// Checks a `field` of `option`, written with a value or alone.
    pub fn check(self, option: &Ident, field: &Ident, has_value: bool) -> syn::Result<()> {
        let is_flag = self.flags.iter().any(|name| field == name);
        let is_value = self.values.iter().any(|name| field == name);
        if !is_flag && !is_value {
            let names = [self.flags, self.values].concat().join(", ");
            return Err(Error::new(
                field.span(),
                format!("`{option}` has no field `{field}`, expected one of {names}"),
            ));
        }
        if !is_flag && !has_value {
            return Err(Error::new(
                field.span(),
                format!("give `{field}` a value: `{field} = n`"),
            ));
        }
        Ok(())
    }
}
