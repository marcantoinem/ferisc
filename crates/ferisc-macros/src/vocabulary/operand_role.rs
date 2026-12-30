//! Which registers an instruction takes where.

use super::{ExprView, Register};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error, Expr};

/// A place for a register in an instruction.
#[derive(Debug, Clone, Copy)]
pub struct OperandRole {
    /// Enum of `ferisc::isa` with one variant per register allowed.
    pub isa_enum: &'static str,
    pub registers: &'static [Register],
    /// The role, for error messages.
    pub description: &'static str,
}

impl OperandRole {
    pub const SET_DEST: OperandRole = OperandRole {
        isa_enum: "SetDest",
        registers: &[Register::Pins, Register::X, Register::Y, Register::Pindirs],
        description: "a `set` destination",
    };
    pub const OUT_DEST: OperandRole = OperandRole {
        isa_enum: "OutDest",
        registers: &[
            Register::Pins,
            Register::X,
            Register::Y,
            Register::Null,
            Register::Pindirs,
            Register::Pc,
            Register::Isr,
        ],
        description: "a `shift_out` destination",
    };
    pub const IN_SOURCE: OperandRole = OperandRole {
        isa_enum: "InSource",
        registers: &[
            Register::Pins,
            Register::X,
            Register::Y,
            Register::Null,
            Register::Isr,
            Register::Osr,
        ],
        description: "a `shift_in` source",
    };
    pub const MOV_DEST: OperandRole = OperandRole {
        isa_enum: "MovDest",
        registers: &[
            Register::Pins,
            Register::X,
            Register::Y,
            Register::Crc,
            Register::Pc,
            Register::Isr,
            Register::Osr,
        ],
        description: "assigned from a register",
    };
    pub const MOV_SOURCE: OperandRole = OperandRole {
        isa_enum: "MovSource",
        registers: &[
            Register::Pins,
            Register::X,
            Register::Y,
            Register::Null,
            Register::Crc,
            Register::Status,
            Register::Time,
            Register::Isr,
            Register::Osr,
        ],
        description: "a `mov` source",
    };

    /// The operand for the register that `expr` names.
    pub fn to_operand(self, expr: &Expr) -> syn::Result<TokenStream> {
        match ExprView::new(expr).register() {
            Some(register) => self.to_variant(register, expr),
            None => Err(Error::new_spanned(
                expr,
                format!("expected {}: one of {}", self.description, self.names()),
            )),
        }
    }

    /// The operand for `register`, which the source has at `at`.
    pub fn to_variant(self, register: Register, at: &Expr) -> syn::Result<TokenStream> {
        if !self.registers.contains(&register) {
            return Err(Error::new_spanned(
                at,
                format!(
                    "`{}` cannot be {}; expected one of: {}",
                    register.as_str(),
                    self.description,
                    self.names()
                ),
            ));
        }
        let isa_enum = format_ident!("{}", self.isa_enum);
        let variant = register.to_variant();
        Ok(quote!(::ferisc::isa::#isa_enum::#variant))
    }
}

impl OperandRole {
    fn names(self) -> String {
        let names: Vec<_> = self.registers.iter().map(|r| r.as_str()).collect();
        names.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn operand(expr: Expr) -> Result<String, String> {
        match OperandRole::SET_DEST.to_operand(&expr) {
            Ok(tokens) => Ok(tokens.to_string().replace(' ', "")),
            Err(error) => Err(error.to_string()),
        }
    }

    #[test]
    fn an_allowed_register_becomes_its_variant() {
        let expected = "::ferisc::isa::SetDest::Pindirs".to_string();
        assert_eq!(operand(parse_quote!(pindirs)), Ok(expected));
    }

    #[test]
    fn another_register_is_refused() {
        let expected = "`osr` cannot be a `set` destination; expected one of: pins, x, y, pindirs";
        assert_eq!(operand(parse_quote!(osr)), Err(expected.to_string()));
    }

    #[test]
    fn a_value_is_refused() {
        let expected = "expected a `set` destination: one of pins, x, y, pindirs";
        assert_eq!(operand(parse_quote!(3)), Err(expected.to_string()));
    }
}
