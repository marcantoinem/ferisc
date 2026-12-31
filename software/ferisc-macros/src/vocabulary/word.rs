//! A name in a program that the language may define.

use super::Register;
use syn::{Expr, ExprCall, ExprMethodCall, Ident};

/// Instructions and conditions, documented in `ferisc::builtins`.
const BUILTINS: [&str; 18] = [
    "shift_out",
    "shift_in",
    "set",
    "pull",
    "push",
    "wait",
    "irq_set",
    "irq_clear",
    "nop",
    "reverse",
    "pin",
    "gpio",
    "irq",
    "deadline",
    "dec",
    "jmp_pin",
    "osr_empty",
    "place",
];

/// Methods (and attributes) of `ferisc::builtins::Step`.
const STEP_METHODS: [&str; 5] = ["side", "delay", "if_full", "if_empty", "noblock"];

#[derive(Debug, Clone, Copy)]
pub struct Word<'a> {
    pub ident: &'a Ident,
}

impl<'a> Word<'a> {
    /// The function a call names, when it is a bare name.
    pub fn from_call(call: &'a ExprCall) -> Option<Self> {
        match &*call.func {
            Expr::Path(path) if path.qself.is_none() => {
                path.path.get_ident().map(|ident| Word { ident })
            }
            _ => None,
        }
    }

    pub fn from_method(call: &'a ExprMethodCall) -> Self {
        Word {
            ident: &call.method,
        }
    }

    /// An instruction or a condition of the language.
    pub fn is_builtin(self) -> bool {
        BUILTINS.iter().any(|name| self.ident == name)
    }

    pub fn is_register(self) -> bool {
        Register::from_ident(self.ident).is_some()
    }

    /// A method of an instruction, such as `delay`.
    pub fn is_step_method(self) -> bool {
        STEP_METHODS.iter().any(|name| self.ident == name)
    }

    /// A method of an instruction that takes a value.
    pub fn is_valued_step_method(self) -> bool {
        self.ident == "side" || self.ident == "delay"
    }
}
