//! The checked-in programs of the MicroPython host are those of the crate.
use ferisc::micropython;

#[test]
fn host_programs_are_up_to_date() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../host/programs.py");
    let file = std::fs::read_to_string(path).unwrap();
    let (_, body) = file.split_once('\n').unwrap();
    assert!(
        body == micropython::module(&micropython::standard()),
        "run `cargo run -p ferisc --example micropython > host/programs.py`"
    );
}
