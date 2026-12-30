//! What an expression is worth while compiling.

use super::give_up::{Eval, GiveUp};
use ferisc_core::builder::Label;
use std::fmt::Debug;
use syn::{BinOp, Type, UnOp};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i128),
    Bool(bool),
    Label(Label),
    /// A variant of a `ferisc::isa` enum, by enum and variant name.
    Variant(String, String),
    Str(String),
    /// An array (`[a, b]`) or a tuple.
    List(Vec<Value>),
    Unit,
    Unknown,
}

impl Value {
    /// An integer, unknown when the operation that gave it overflowed.
    pub fn from_checked(n: Option<i128>) -> Self {
        n.map_or(Value::Unknown, Value::Int)
    }

    /// `n` wrapped to the integer type `ty`, unknown for another type.
    pub fn from_wrapped(n: i128, ty: &Type) -> Self {
        let Type::Path(path) = ty else {
            return Value::Unknown;
        };
        let name = path.path.get_ident().map(ToString::to_string);
        Self::from_checked(name.and_then(|name| Self::wrapped(n, &name)))
    }

    /// `n` wrapped to the integer type of this name, `None` for other types.
    pub fn wrapped(n: i128, ty: &str) -> Option<i128> {
        Some(match ty {
            "u8" => n as u8 as i128,
            "u16" => n as u16 as i128,
            "u32" => n as u32 as i128,
            "u64" | "usize" => n as u64 as i128,
            "i8" => n as i8 as i128,
            "i16" => n as i16 as i128,
            "i32" => n as i32 as i128,
            "i64" | "isize" => n as i64 as i128,
            "i128" => n,
            _ => return None,
        })
    }

    pub fn to_int(&self) -> Eval<i128> {
        match self {
            Value::Int(n) => Ok(*n),
            _ => Err(GiveUp),
        }
    }

    pub fn to_bool(&self) -> Eval<bool> {
        match self {
            Value::Bool(b) => Ok(*b),
            _ => Err(GiveUp),
        }
    }

    pub fn to_label(&self) -> Eval<Label> {
        match self {
            Value::Label(label) => Ok(*label),
            _ => Err(GiveUp),
        }
    }

    pub fn as_str(&self) -> Eval<&str> {
        match self {
            Value::Str(text) => Ok(text),
            _ => Err(GiveUp),
        }
    }

    pub fn into_list(self) -> Eval<Vec<Value>> {
        match self {
            Value::List(items) => Ok(items),
            _ => Err(GiveUp),
        }
    }

    /// An operand of an instruction, `stand_in` when it is unknown.
    pub fn to_operand(&self, stand_in: i64) -> Eval<i64> {
        match self {
            Value::Int(n) => i64::try_from(*n).map_err(|_| GiveUp),
            Value::Bool(b) => Ok(i64::from(*b)),
            Value::Unknown => Ok(stand_in),
            _ => Err(GiveUp),
        }
    }

    /// The variant this names in `all`, those of the `ferisc::isa` enum
    /// `isa_enum`.
    pub fn to_variant<T: Copy + Debug>(&self, all: &[T], isa_enum: &str) -> Eval<T> {
        let Value::Variant(name, variant) = self else {
            return Err(GiveUp);
        };
        let mut all = all.iter().filter(|_| name == isa_enum);
        let found = all.find(|value| format!("{value:?}") == *variant);
        found.copied().ok_or(GiveUp)
    }

    /// A `bool` as the number a timing contract sees.
    pub fn to_number(&self) -> Self {
        match self {
            Value::Bool(b) => Value::Int(i128::from(*b)),
            other => other.clone(),
        }
    }

    /// `self as ty`.
    pub fn cast(self, ty: &Type) -> Self {
        match (self, ty) {
            (Value::Int(n), _) => Self::from_wrapped(n, ty),
            (Value::Bool(b), Type::Path(_)) => Value::Int(i128::from(b)),
            _ => Value::Unknown,
        }
    }

    /// `-self` or `!self`.
    pub fn unary(self, op: &UnOp) -> Self {
        match (op, self) {
            (UnOp::Neg(_), Value::Int(n)) => Self::from_checked(n.checked_neg()),
            (UnOp::Not(_), Value::Bool(b)) => Value::Bool(!b),
            _ => Value::Unknown,
        }
    }

    /// The result of `self op ..` when it does not depend on the right side:
    /// `&&` and `||` stop early, like Rust.
    pub fn short_circuit(&self, op: &BinOp) -> Option<Self> {
        match (op, self) {
            (BinOp::And(_), Value::Bool(false)) => Some(Value::Bool(false)),
            (BinOp::Or(_), Value::Bool(true)) => Some(Value::Bool(true)),
            (BinOp::And(_) | BinOp::Or(_), Value::Unknown) => Some(Value::Unknown),
            _ => None,
        }
    }

    /// `self op right`.
    pub fn binary(self, op: &BinOp, right: Self) -> Self {
        match (self, right) {
            (Value::Int(a), Value::Int(b)) => Self::int_binary(op, a, b),
            (Value::Bool(a), Value::Bool(b)) => Self::bool_binary(op, a, b),
            _ => Value::Unknown,
        }
    }

    /// `self.method(arg)`, for the integer methods that the `assert!`s of
    /// programs use.
    pub fn integer_method(self, method: &str, arg: Option<Self>) -> Self {
        match (method, self, arg) {
            ("is_multiple_of", Value::Int(n), Some(Value::Int(0))) => Value::Bool(n == 0),
            ("is_multiple_of", Value::Int(n), Some(Value::Int(k))) => Value::Bool(n % k == 0),
            ("is_power_of_two", Value::Int(n), None) => Value::Bool(n > 0 && n & (n - 1) == 0),
            // Only for the positive values programs take.
            ("trailing_zeros", Value::Int(n), None) if n > 0 => {
                Value::Int(i128::from(n.trailing_zeros()))
            }
            ("count_ones", Value::Int(n), None) if n >= 0 => Value::Int(i128::from(n.count_ones())),
            ("min", Value::Int(a), Some(Value::Int(b))) => Value::Int(a.min(b)),
            ("max", Value::Int(a), Some(Value::Int(b))) => Value::Int(a.max(b)),
            _ => Value::Unknown,
        }
    }
}

impl Value {
    fn int_binary(op: &BinOp, a: i128, b: i128) -> Self {
        let shift = u32::try_from(b).ok().filter(|&b| b < i128::BITS);
        match op {
            BinOp::Add(_) => Self::from_checked(a.checked_add(b)),
            BinOp::Sub(_) => Self::from_checked(a.checked_sub(b)),
            BinOp::Mul(_) => Self::from_checked(a.checked_mul(b)),
            BinOp::Div(_) => Self::from_checked(a.checked_div(b)),
            BinOp::Rem(_) => Self::from_checked(a.checked_rem(b)),
            BinOp::Shl(_) => Self::from_checked(shift.and_then(|b| a.checked_shl(b))),
            BinOp::Shr(_) => Self::from_checked(shift.and_then(|b| a.checked_shr(b))),
            BinOp::BitAnd(_) => Value::Int(a & b),
            BinOp::BitOr(_) => Value::Int(a | b),
            BinOp::BitXor(_) => Value::Int(a ^ b),
            BinOp::Eq(_) => Value::Bool(a == b),
            BinOp::Ne(_) => Value::Bool(a != b),
            BinOp::Lt(_) => Value::Bool(a < b),
            BinOp::Le(_) => Value::Bool(a <= b),
            BinOp::Gt(_) => Value::Bool(a > b),
            BinOp::Ge(_) => Value::Bool(a >= b),
            _ => Value::Unknown,
        }
    }

    fn bool_binary(op: &BinOp, a: bool, b: bool) -> Self {
        match op {
            BinOp::And(_) | BinOp::BitAnd(_) => Value::Bool(a & b),
            BinOp::Or(_) | BinOp::BitOr(_) => Value::Bool(a | b),
            BinOp::BitXor(_) | BinOp::Ne(_) => Value::Bool(a != b),
            BinOp::Eq(_) => Value::Bool(a == b),
            _ => Value::Unknown,
        }
    }
}
