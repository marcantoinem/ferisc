//! Prints the listing and size of every program in `ferisc::programs`.
use ferisc::programs::*;
fn main() {
    let programs = [
        ("uart::tx(8)", uart::tx(8)),
        ("uart::rx(8, 0)", uart::rx(8, 0)),
        ("spi::master(2, 2, 8)", spi::master(2, 2, 8)),
        ("spi::target(8)", spi::target(8)),
        ("spi::select()", spi::select()),
        ("can::tx()", can::tx()),
        ("can::rx(1)", can::rx(1)),
        ("hdlc::tx()", hdlc::tx()),
        ("ethernet::tx()", ethernet::tx()),
        ("ethernet::rx(1, 0)", ethernet::rx(1, 0)),
        ("i2c::controller(2)", i2c::controller(2)),
        ("i2c::monitor(0, 2)", i2c::monitor(0, 2)),
        ("i2c::target(0x42, 0)", i2c::target(0x42, 0)),
        ("ws2812::tx(3, 4, 3)", ws2812::tx(3, 4, 3)),
        ("onewire::controller()", onewire::controller()),
        ("ps2::rx()", ps2::rx()),
        ("nec::rx()", nec::rx()),
        ("dmx512::tx()", dmx512::tx()),
        ("i2s::tx(16)", i2s::tx(16)),
        ("jtag::probe(2, 2)", jtag::probe(2, 2)),
        ("swd::probe(2, 2)", swd::probe(2, 2)),
        ("quadrature::counter()", quadrature::counter()),
        ("usb::rx(10, 2)", usb::rx(10, 2)),
        ("usb::half_duplex(10, 3, 2)", usb::half_duplex(10, 3, 2)),
        ("mil1553::tx(10)", mil1553::tx(10)),
        ("mil1553::rx(10)", mil1553::rx(10)),
    ];
    for (name, program) in programs {
        println!("== {name}: {} words\n{program}", program.len());
    }
}
