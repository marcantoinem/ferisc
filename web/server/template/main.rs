// Written by ferisc-web-server: builds the program the page asked for and
// prints it as the page takes it (ferisc_web::BuildAnswer). The page's
// source is src/program.rs, unchanged, with `__ferisc_build` appended.
pub use ::ferisc::*;

mod program;

fn main() {
    let a: Vec<u32> = std::env::args().skip(1).map(|s| s.parse().unwrap_or(0)).collect();
    let pins = ::ferisc::config::Pins {
        out_base: a[1] as u8,
        set_base: a[2] as u8,
        side_base: a[3] as u8,
        in_base: a[4] as u8,
        jmp_pin: a[5] as u8,
    };
    let program = program::__ferisc_build();
    print!("{}", ::ferisc_web::BuildAnswer::from_program(&program, a[0] as u16, pins));
}
