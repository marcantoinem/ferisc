//! The input of `code!`.

use super::ProgramOptions;
use syn::parse::{Parse, ParseStream};
use syn::{Block, Ident, Stmt, Token, token};

/// Body of `code!`: options as statements (`side_set = 1;`,
/// `shift(autopull);`), then the program.
pub struct InlineProgram {
    pub options: ProgramOptions,
    pub stmts: Vec<Stmt>,
}

impl InlineProgram {
    /// An option starts here, rather than the program.
    fn is_option_next(input: ParseStream) -> syn::Result<bool> {
        if !input.peek(Ident) {
            return Ok(false);
        }
        let name: Ident = input.fork().parse()?;
        let assigned = input.peek2(Token![=]) && !input.peek2(Token![==]);
        let fields =
            input.peek2(token::Paren) && ["shift", "coder", "timing"].iter().any(|n| name == n);
        let flag = input.peek2(Token![;]) && ProgramOptions::is_flag_name(&name);
        Ok(ProgramOptions::is_name(&name) && (assigned || fields || flag))
    }
}

impl Parse for InlineProgram {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut options = ProgramOptions::default();
        while Self::is_option_next(input)? {
            let name = input.parse()?;
            options.parse_option(name, input)?;
            input.parse::<Token![;]>()?;
        }
        Ok(InlineProgram {
            options,
            stmts: Block::parse_within(input)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_starts_after_the_options() {
        let text = "side_set = 1; wait_timeout; shift(autopull); x = 3; set(pins, 1);";
        let program: InlineProgram = syn::parse_str(text).expect("a program");
        assert_eq!(program.options.names().count(), 3);
        assert_eq!(program.stmts.len(), 2);
    }
}
