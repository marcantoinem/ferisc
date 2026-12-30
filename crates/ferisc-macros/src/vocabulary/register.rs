//! State machine registers.

use proc_macro2::Ident;
use quote::format_ident;

/// A name that stands for a register of the state machine, and so cannot
/// name a build-time value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Register {
    X,
    Y,
    Pins,
    Pindirs,
    Pc,
    Null,
    Crc,
    Status,
    Time,
    Isr,
    Osr,
}

impl Register {
    const ALL: [Register; 11] = [
        Register::X,
        Register::Y,
        Register::Pins,
        Register::Pindirs,
        Register::Pc,
        Register::Null,
        Register::Crc,
        Register::Status,
        Register::Time,
        Register::Isr,
        Register::Osr,
    ];

    pub fn from_ident(ident: &Ident) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|register| ident == register.as_str())
    }

    /// The name in a program.
    pub fn as_str(self) -> &'static str {
        match self {
            Register::X => "x",
            Register::Y => "y",
            Register::Pins => "pins",
            Register::Pindirs => "pindirs",
            Register::Pc => "pc",
            Register::Null => "null",
            Register::Crc => "crc",
            Register::Status => "status",
            Register::Time => "time",
            Register::Isr => "isr",
            Register::Osr => "osr",
        }
    }

    /// The name of its variant in the enums of `ferisc::isa`.
    pub fn to_variant(self) -> Ident {
        format_ident!("{self:?}")
    }
}
