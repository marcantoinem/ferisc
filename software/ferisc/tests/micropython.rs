//! The checked-in programs of the MicroPython host are those of the crate.
use ferisc::micropython::Module;

#[track_caller]
fn up_to_date(name: &str, command: &str, module: &Module) {
    let path = format!("{}/../../firmware/{name}", env!("CARGO_MANIFEST_DIR"));
    let file = std::fs::read_to_string(path).unwrap();
    let (_, body) = file.split_once('\n').unwrap();
    assert!(body == module.to_string(), "run `{command} > ../firmware/{name}`");
}

#[test]
fn host_programs_are_up_to_date() {
    up_to_date("programs.py", "cargo run -p ferisc --example micropython", &Module::standard());
}

#[test]
fn host_listeners_are_up_to_date() {
    up_to_date("listeners.py", "cargo run -p ferisc --example micropython listeners", &Module::listeners());
}
