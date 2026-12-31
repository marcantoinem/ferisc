//! The operand fields of an instruction word.

use std::fmt;

macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $code:literal => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            /// In the order of their codes.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// Field value in the instruction word.
            pub const fn to_code(self) -> u16 {
                match self { $($name::$variant => $code),+ }
            }

            /// `None` for a reserved code.
            pub fn from_code(code: u16) -> Option<Self> {
                match code { $($code => Some($name::$variant),)+ _ => None }
            }

            /// Assembler spelling.
            pub const fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            /// `None` for a name the assembler does not know in this role.
            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($text => Some($name::$variant),)+ _ => None }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

codes!(
    /// Condition of a `jmp`.
    Cond {
        Always = 0 => "",
        XZero = 1 => "!x",
        XDec = 2 => "x--",
        YZero = 3 => "!y",
        YDec = 4 => "y--",
        XNotY = 5 => "x!=y",
        Pin = 6 => "pin",
        OsrNotEmpty = 7 => "!osre",
    }
);

codes!(
    /// What a `wait` watches.
    WaitSource {
        Gpio = 0 => "gpio",
        Pin = 1 => "pin",
        Irq = 2 => "irq",
        // The shared clock has reached the deadline in Y.
        Time = 3 => "time",
    }
);

codes!(
    /// Source of an `in`.
    InSource {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
    }
);

codes!(
    /// Destination of an `out`.
    OutDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Pindirs = 4 => "pindirs",
        Pc = 5 => "pc",
        Isr = 6 => "isr",
    }
);

codes!(
    /// Destination of a `mov`.
    MovDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Crc = 3 => "crc",
        Pc = 5 => "pc",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
    }
);

codes!(
    /// Operation applied by a `mov` to its source.
    MovOp {
        None = 0 => "",
        Invert = 1 => "~",
        Reverse = 2 => "::",
    }
);

codes!(
    /// Source of a `mov`.
    MovSource {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Null = 3 => "null",
        Crc = 4 => "crc",
        Status = 5 => "status",
        Isr = 6 => "isr",
        Osr = 7 => "osr",
        // The shared clock: source 3 with operation 3, so it takes no
        // other operation.
        Time = 27 => "time",
    }
);

codes!(
    /// Destination of a `set`.
    SetDest {
        Pins = 0 => "pins",
        X = 1 => "x",
        Y = 2 => "y",
        Pindirs = 4 => "pindirs",
    }
);
