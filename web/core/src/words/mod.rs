//! Words from text, as the console, the devices and the checks take them:
//! numbers (`66`, `-1`, `0x41`, `0b1010`, `_` allowed) and strings (`'hi'`,
//! `"hi"`: one word per character).

mod number;
mod word_scanner;
#[allow(clippy::module_inception)] // `Words` is what the module is about
mod words;

pub use number::Number;
pub use words::Words;
