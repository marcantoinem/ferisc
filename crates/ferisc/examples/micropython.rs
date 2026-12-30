//! Writes the programs of the MicroPython host:
//! `cargo run -p ferisc --example micropython > host/programs.py` and
//! `cargo run -p ferisc --example micropython listeners > host/listeners.py`.
use ferisc::micropython::Module;

fn main() {
    let (command, module) = match std::env::args().nth(1).as_deref() {
        None => ("cargo run -p ferisc --example micropython", Module::standard()),
        Some("listeners") => ("cargo run -p ferisc --example micropython listeners", Module::listeners()),
        Some(other) => panic!("no set of programs named {other}"),
    };
    println!("# Written by `{command}`: do not edit.");
    print!("{module}");
}
