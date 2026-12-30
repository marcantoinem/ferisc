//! Writes the programs of the MicroPython host:
//! `cargo run -p ferisc --example micropython > host/programs.py` and
//! `cargo run -p ferisc --example micropython listeners > host/listeners.py`.
use ferisc::micropython;

fn main() {
    let (command, programs) = match std::env::args().nth(1).as_deref() {
        None => ("cargo run -p ferisc --example micropython", micropython::standard()),
        Some("listeners") => ("cargo run -p ferisc --example micropython listeners", micropython::listeners()),
        Some(other) => panic!("no set of programs named {other}"),
    };
    println!("# Written by `{command}`: do not edit.");
    print!("{}", micropython::module(&programs));
}
