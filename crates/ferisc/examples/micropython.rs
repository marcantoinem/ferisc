//! Writes `host/programs.py`, the programs of the MicroPython host:
//! `cargo run -p ferisc --example micropython > host/programs.py`.
use ferisc::micropython;

fn main() {
    println!("# Written by `cargo run -p ferisc --example micropython`: do not edit.");
    print!("{}", micropython::module(&micropython::standard()));
}
