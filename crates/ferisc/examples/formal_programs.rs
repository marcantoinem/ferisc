//! Writes the inputs of the per-program timing proofs (`make
//! formal-programs`): for each library program, at the parameters its tests
//! use, a Verilog header with its words, its settings and the control flow
//! `Program::control_flow` gives (`formal/program.sv` includes it).
//!
//! `cargo run -p ferisc --example formal_programs -- <directory>`
use ferisc::Program;
use ferisc::programs::*;
use ferisc::timing::FlowStep;
use std::fmt::Write;

fn programs() -> Vec<(&'static str, Program)> {
    vec![
        ("ac97_link", ac97::link()),
        ("arinc429_tx", arinc429::tx(30)),
        ("aud_trace", aud::trace(4, 8)),
        ("biss_read", biss::read(18, 4)),
        ("bmc_rx", bmc::rx(8)),
        ("caliper_tx", caliper::tx(4, 6)),
        ("can_tx", can::tx()),
        ("can_rx", can::rx(1)),
        ("can_fd_tx", can_fd::tx(20)),
        ("can_fd_rx", can_fd::rx(20, 0)),
        ("can_fd_checker", can_fd::checker(20, true, 0)),
        ("cec_initiator", cec::initiator()),
        ("clock_square", clock::square(3, 5)),
        ("clock_burst", clock::burst(3, 5)),
        ("dali_tx", dali::tx(8, 16)),
        ("dali_rx", dali::rx(8, 16)),
        ("dcc_tx", dcc::tx()),
        ("dht_read", dht::read(18)),
        ("dmx512_tx", dmx512::tx()),
        ("dmx512_rx", dmx512::rx()),
        ("dshot_tx", dshot::tx()),
        ("dsi_tx", dsi::tx(8, true)),
        ("ethernet_tx", ethernet::tx()),
        ("ethernet_rx", ethernet::rx(1, 2)),
        ("flexray_tx", flexray::tx(6, 8)),
        ("flexray_rx", flexray::rx(6)),
        ("hd44780_write", hd44780::write()),
        ("hdlc_tx", hdlc::tx()),
        ("hx711_read", hx711::read(25, 4, 4)),
        ("i2c_controller", i2c::controller(2)),
        ("i2c_monitor", i2c::monitor(0, 2)),
        ("i2c_target", i2c::target(0x42, 0)),
        ("i2s_tx", i2s::tx(16)),
        ("i2s_rx", i2s::rx(16)),
        ("iec_controller", iec::controller(8)),
        ("ir_tx", ir::tx(4, 6)),
        ("iso14443a_reader_tx", iso14443a::reader_tx(8)),
        ("iso7816_reader", iso7816::reader(24)),
        ("j1850_tx", j1850::tx()),
        ("j1850_rx", j1850::rx()),
        ("joybus_host", joybus::host()),
        ("jtag_probe", jtag::probe(2, 2)),
        ("lin_tx", lin::tx(8)),
        ("manchester_tx", manchester::tx(8)),
        ("manchester_rx", manchester::rx(8)),
        ("maple_host_tx", maple::host_tx(8)),
        ("mdio_controller", mdio::controller(4)),
        ("microwire_master", microwire::master(4)),
        ("mil1553_tx", mil1553::tx(3)),
        ("mil1553_rx", mil1553::rx(3)),
        ("nec_rx", nec::rx()),
        ("nes_read", nes::read(8, 6)),
        ("onewire_controller", onewire::controller()),
        ("ook_encoder", ook::encoder(8)),
        ("parallel_out", parallel::out(8, 4)),
        ("parallel_capture", parallel::capture(8, 4, None)),
        ("parallel_i8080", parallel::i8080()),
        ("pdi_programmer", pdi::programmer(4)),
        ("pdm_mic", pdm::mic()),
        ("pdm_out", pdm::out()),
        ("pjdl_tx", pjdl::tx()),
        ("ppm_tx", ppm::tx(false)),
        ("ps2_rx", ps2::rx()),
        ("ps2_host_tx", ps2::host_tx()),
        ("pulse_high_width", pulse::high_width()),
        ("pulse_ranger", pulse::ranger(10)),
        ("pulse_levels", pulse::levels()),
        ("pulse_period", pulse::period()),
        ("pwm_out", pwm::out()),
        ("qspi_read", qspi::read()),
        ("quadrature_counter", quadrature::counter()),
        ("rfid_field", rfid::field(4)),
        ("rs485_tx", rs485::tx(8, 8)),
        ("sbus_rx", sbus::rx(4)),
        ("sbus_tx", sbus::tx()),
        ("sd_bus", sd::bus()),
        ("sda2506_writer", sda2506::writer(4, 2)),
        ("sdi12_tx", sdi12::tx(8)),
        ("sdi12_rx", sdi12::rx(8, 4)),
        ("sdq_tx", sdq::tx(16)),
        ("sensing_sigma_delta", sensing::sigma_delta()),
        ("sensing_touch", sensing::touch()),
        ("sensing_keypad", sensing::keypad(4, 4, 8)),
        ("sent_tx", sent::tx()),
        ("shift_register_out", shift_register::out(8)),
        ("shift_register_input", shift_register::input(8)),
        ("spdif_tx", spdif::tx()),
        ("spi_master", spi::master(2, 2, 8)),
        ("spi_target", spi::target(8)),
        ("spi_select", spi::select()),
        ("spi_master_mode", spi::master_mode(3, 3, 2, 16)),
        ("ssi_read", ssi::read(13, 4)),
        ("st7735_write", st7735::write(4)),
        ("stepper_steps", stepper::steps(4)),
        ("swd_probe", swd::probe(2, 2)),
        ("tdm_tx", tdm::tx(4, 16)),
        ("timed_stamp_edges", timed::stamp_edges()),
        ("timed_pulse_at", timed::pulse_at(3)),
        ("timed_pins_at", timed::pins_at(4)),
        ("timed_uart_tx_at", timed::uart_tx_at(8)),
        ("uart_tx", uart::tx(8)),
        ("uart_rx", uart::rx(8, 4)),
        ("uart_tx_frame", uart::tx_frame(8, 8, 2)),
        ("uart_rx_frame", uart::rx_frame(8, 9, 4)),
        ("usb_rx", usb::rx(5, 5)),
        ("usb_half_duplex", usb::half_duplex(5, 1, 5)),
        ("wiegand_rx", wiegand::rx(26)),
        ("wiegand_tx", wiegand::tx(26, 8, 0)),
        ("ws2812_tx", ws2812::tx(3, 4, 3)),
        ("ws2812_tx_rgbw", ws2812::tx_rgbw(3, 4, 3)),
        ("xy2_tx", xy2::tx(15)),
        ("z80_bus", z80::bus(4)),
    ]
}

/// `case` arms of a function of the address that is 1 on `addresses`.
fn set(name: &str, addresses: impl IntoIterator<Item = usize>) -> String {
    let list: Vec<String> = addresses.into_iter().map(|a| format!("8'd{a}")).collect();
    let mut s = format!("function automatic {name}(input [7:0] a);\n    case (a)\n");
    if !list.is_empty() {
        writeln!(s, "        {}: {name} = 1'b1;", list.join(", ")).unwrap();
    }
    s + &format!("        default: {name} = 1'b0;\n    endcase\nendfunction\n")
}

fn header(name: &str, program: &Program) -> String {
    assert_eq!(program.origin, 0, "{name}: library programs start at 0");
    let flow: Vec<FlowStep> = program.control_flow().collect();
    // Reachable from the entry, the only place a restart goes.
    let mut reach = vec![false; flow.len()];
    let mut todo = vec![0usize];
    let mut any = false;
    while let Some(a) = todo.pop() {
        if a >= flow.len() || std::mem::replace(&mut reach[a], true) {
            continue;
        }
        match &flow[a].next {
            Some(next) => todo.extend(next),
            None => any = true,
        }
    }
    if any {
        // A jump through `pc` can land anywhere in the program.
        reach.iter_mut().for_each(|r| *r = true);
    }
    let c = &program.config;
    let mut s = format!("// {name}: generated by `cargo run -p ferisc --example formal_programs`.\n");
    writeln!(s, "localparam [7:0] P_LEN = 8'd{};", program.instructions.len()).unwrap();
    writeln!(s, "localparam [7:0] P_WRAP_BOTTOM = 8'd{};", program.wrap_bottom).unwrap();
    writeln!(s, "localparam [7:0] P_WRAP_TOP = 8'd{};", program.wrap_top).unwrap();
    writeln!(s, "localparam [2:0] P_SIDE_COUNT = 3'd{};", program.side_count).unwrap();
    writeln!(s, "localparam P_TX_CODE = 1'b{};", u8::from(c.coder.tx)).unwrap();
    writeln!(s, "localparam P_RX_CODE = 1'b{};", u8::from(c.coder.rx)).unwrap();
    let sh = &c.shift;
    writeln!(s, "localparam P_AUTOPUSH = 1'b{};", u8::from(sh.autopush)).unwrap();
    writeln!(s, "localparam P_AUTOPULL = 1'b{};", u8::from(sh.autopull)).unwrap();
    writeln!(s, "localparam P_IN_RIGHT = 1'b{};", u8::from(sh.in_right)).unwrap();
    writeln!(s, "localparam P_OUT_RIGHT = 1'b{};", u8::from(sh.out_right)).unwrap();
    writeln!(s, "localparam [5:0] P_PUSH_THRESH = 6'd{};", sh.push_threshold).unwrap();
    writeln!(s, "localparam [5:0] P_PULL_THRESH = 6'd{};", sh.pull_threshold).unwrap();
    let writers = flow.iter().enumerate().filter(|(a, f)| reach[*a] && f.changes_pins).count();
    writeln!(s, "localparam P_HAS_WRITER = 1'b{};", u8::from(writers > 0)).unwrap();
    writeln!(s, "localparam P_HAS_COMPUTED = 1'b{};", u8::from(any)).unwrap();
    s += "function automatic [15:0] rom(input [7:0] a);\n    case (a)\n";
    for (a, w) in program.instructions.iter().enumerate() {
        writeln!(s, "        8'd{a}: rom = 16'h{w:04x};").unwrap();
    }
    s += "        default: rom = 16'h0000;\n    endcase\nendfunction\n";
    s += &set("reach", (0..flow.len()).filter(|&a| reach[a]));
    s += &set("writer", (0..flow.len()).filter(|&a| flow[a].changes_pins));
    s += &set("computed", (0..flow.len()).filter(|&a| flow[a].next.is_none()));
    s += "function automatic succ(input [7:0] a, input [7:0] b);\n    case (a)\n";
    for (a, step) in flow.iter().enumerate() {
        match &step.next {
            Some(next) if next.is_empty() => writeln!(s, "        8'd{a}: succ = 1'b0;").unwrap(),
            Some(next) => {
                let terms: Vec<String> = next.iter().map(|n| format!("b == 8'd{n}")).collect();
                writeln!(s, "        8'd{a}: succ = {};", terms.join(" || ")).unwrap();
            }
            None => writeln!(s, "        8'd{a}: succ = b < P_LEN;").unwrap(),
        }
    }
    s += "        default: succ = 1'b0;\n    endcase\nendfunction\n";
    s
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "formal/programs".into());
    std::fs::create_dir_all(&dir).expect("the output directory");
    let mut names = Vec::new();
    for (name, program) in programs() {
        std::fs::write(format!("{dir}/{name}.vh"), header(name, &program)).expect("a header");
        names.push(name);
    }
    std::fs::write(format!("{dir}/list.txt"), names.join("\n") + "\n").expect("the list");
    eprintln!("{} programs written to {dir}", names.len());
}
