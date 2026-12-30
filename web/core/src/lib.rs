//! The logic of the browser simulator, compiled to `wasm32-unknown-unknown`:
//! the assembler, the host that talks SPI to the chip, the board around it,
//! the test bench, the protocol decoders and devices, the console, and the
//! example setups. The page keeps the DOM and the drawing.
//!
//! The chip itself is the Verilator model in `web/sim`, a second wasm
//! module: its C API comes in as imports (see `chip.rs`). Nothing here
//! models the chip.
//!
//! The page calls one function, [`fw_call`], with a JSON request
//! `{"op": ..}` and reads a JSON answer: see [`call`] for the operations.

use ferisc::Program;
use ferisc::asm::Listing;
use ferisc::config::Pins;
use ferisc::isa::Instr;
use serde_json::{Value, json};

mod blink;
pub mod board;
pub mod chip;
pub mod contract;
pub mod decode;
pub mod devices;
mod examples;
pub mod host;
pub mod models;
pub mod test;
pub mod timing;
pub mod words;

/// A built program as the page takes it: words, settings, register values
/// for these pins and clock divider, labels and listing. The build server
/// (`web/server`) prints the same from a program that rustc built.
pub fn built(program: &Program, clkdiv: u16, pins: Pins) -> Value {
    let r = program.registers(clkdiv, pins);
    let mut labels: Vec<(&String, &u8)> = program.labels.iter().collect();
    labels.sort_by_key(|&(name, address)| (*address, name.clone()));
    json!({
        "ok": true,
        "words": program.instructions,
        "origin": program.origin,
        "side_count": program.side_count,
        "wrap_bottom": program.wrap_bottom,
        "wrap_top": program.wrap_top,
        "labels": labels.iter().map(|(name, address)| json!({"name": name, "address": address})).collect::<Vec<_>>(),
        "registers": {
            "clkdiv": r.clkdiv, "execctrl": r.execctrl, "shiftctrl": r.shiftctrl,
            "pinctrl": r.pinctrl, "codectrl": r.codectrl, "crcpoly": r.crcpoly,
        },
        "listing": Listing::from_program(program).to_string(),
        "timing": contract::timing(program),
    })
}

fn pins_of(v: &Value) -> Pins {
    let pin = |key: &str| v[key].as_u64().unwrap_or(0) as u8;
    Pins {
        out_base: pin("out_base"),
        set_base: pin("set_base"),
        side_base: pin("side_base"),
        in_base: pin("in_base"),
        jmp_pin: pin("jmp_pin"),
    }
}

/// Assembles the program of a state machine setup `{program, clkdiv,
/// pins}`: [`built`], or `{ok: false, errors: [{line, column, message}]}`.
pub fn assemble(s: &Value) -> Value {
    match Listing::from_text(s["program"].as_str().unwrap_or("")).assemble() {
        Ok(program) => built(&program, s["clkdiv"].as_u64().unwrap_or(0) as u16, pins_of(&s["pins"])),
        Err(e) => json!({"ok": false, "errors": [{"line": e.line, "column": 0, "message": e.message}]}),
    }
}

/// One instruction for `EXEC`, for a program with `side_count` side-set bits.
pub fn instruction(text: &str, side_count: u32) -> Result<u32, String> {
    match Listing::from_text(format!(".side_set {side_count}\n{text}")).assemble() {
        Ok(program) if program.len() == 1 => Ok(u32::from(program.instructions[0])),
        Ok(_) => Err("expected exactly one instruction".into()),
        Err(e) => Err(e.message),
    }
}

/// The text of an instruction word, as listings print it.
pub fn disassemble(word: u16, side_count: u8) -> String {
    match Instr::from_word(word, side_count) {
        Some(instr) => instr.to_string(),
        None => format!("; reserved {word:#06x}"),
    }
}

/// A decoder or device setup `{type, ..}` with the defaults of its catalog
/// entry for the parameters it leaves out (a row defaults to GPIO 8).
pub fn filled(catalog: &Value, setup: &Value) -> Value {
    let mut out = setup.clone();
    let entry = catalog.as_array().into_iter().flatten().find(|e| e["type"] == setup["type"]);
    for q in entry.and_then(|e| e["params"].as_array()).into_iter().flatten() {
        let key = q["key"].as_str().unwrap_or("");
        if out[key].is_null() {
            out[key] = if q["value"].is_null() { json!(8) } else { q["value"].clone() };
        }
    }
    out
}

/// One request of the page on a board.
///
/// | `op` | request | answer |
/// | --- | --- | --- |
/// | `examples` | | the example setups |
/// | `catalog` | | `{decoders, devices, help, no_server}`: what the page offers |
/// | `assemble` | `sm` | [`assemble`] |
/// | `disassemble` | `word`, `side` | text |
/// | `run` | `config` | [`test::run`]: load, stimulus, run, checks |
/// | `console` | `text`, `breakpoint` | [`board::Answer`] |
/// | `tx` | `sm`, `text` | console lines |
/// | `rx` | `sm` | console lines |
/// | `decode` | `setup`, `begin`, `end` | frames |
/// | `play` | `device` | cycles the device sends for |
/// | `late` | `built` | `{listing, address}` of the program one step late where a pin moves, or `{error}` |
pub fn call<C: chip::Chip>(board: &mut board::Board<C>, req: &Value) -> Value {
    let sm = req["sm"].as_u64().unwrap_or(0) as u8 & 3;
    match req["op"].as_str().unwrap_or("") {
        "examples" => examples::all(),
        "catalog" => json!({"decoders": decode::catalog(), "devices": devices::catalog(), "help": board::HELP, "no_server": board::NO_SERVER}),
        "assemble" => assemble(&req["sm"]),
        "disassemble" => json!(disassemble(req["word"].as_u64().unwrap_or(0) as u16, req["side"].as_u64().unwrap_or(0) as u8)),
        "run" => test::run(board, &req["config"]),
        "console" => {
            let bp = req["breakpoint"].as_array().map(|b| (b[0].as_u64().unwrap_or(0) as u8, b[1].as_u64().unwrap_or(0) as u8));
            json!(board.console(req["text"].as_str().unwrap_or(""), bp))
        }
        "tx" => json!(board.push_tx(sm, &words::parse(req["text"].as_str().unwrap_or("")))),
        "rx" => json!(board.read_rx(sm)),
        "decode" => {
            let (begin, end) = (req["begin"].as_u64().unwrap_or(0), req["end"].as_u64().unwrap_or(0));
            json!(decode::decode(&decode::Snapshot::new(&board.chip, begin, end), &req["setup"], begin, end))
        }
        "play" => json!(devices::play(&mut board.chip, &req["device"], 2)),
        "late" => match contract::late(&req["built"]) {
            Ok((listing, address)) => json!({"listing": listing, "address": address}),
            Err(e) => json!({"error": e}),
        },
        other => json!({"error": format!("unknown op {other}")}),
    }
}

#[cfg(target_arch = "wasm32")]
mod abi {
    use std::cell::RefCell;

    thread_local! {
        static BOARD: RefCell<crate::board::Board<crate::chip::Wasm>> = RefCell::new(crate::board::Board::new(crate::chip::Wasm));
        static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    /// Memory for `len` bytes of request, for the page to fill.
    #[unsafe(no_mangle)]
    pub extern "C" fn fw_alloc(len: usize) -> *mut u8 {
        let mut buffer = Vec::<u8>::with_capacity(len.max(1));
        let ptr = buffer.as_mut_ptr();
        std::mem::forget(buffer);
        ptr
    }

    /// Runs the JSON request at `ptr` (from [`fw_alloc`], freed here); the
    /// answer is JSON at [`fw_out_ptr`], [`fw_out_len`] bytes long.
    ///
    /// # Safety
    /// `ptr` and `len` come from [`fw_alloc`] and hold UTF-8.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn fw_call(ptr: *mut u8, len: usize) {
        let request = unsafe { Vec::from_raw_parts(ptr, len, len.max(1)) };
        let request = serde_json::from_slice(&request).unwrap_or_default();
        let answer = BOARD.with(|b| crate::call(&mut b.borrow_mut(), &request));
        OUT.with(|out| *out.borrow_mut() = answer.to_string().into_bytes());
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn fw_out_ptr() -> *const u8 {
        OUT.with(|out| out.borrow().as_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn fw_out_len() -> usize {
        OUT.with(|out| out.borrow().len())
    }
}
