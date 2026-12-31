//! Library programs through the text assembler and back.
use ferisc::asm::Listing;
use ferisc::programs::*;

#[test]
fn listings_assemble_back() {
    for program in [
        uart::tx(8),
        uart::rx(8, 0),
        spi::master(2, 2, 8),
        can::rx(1),
        ethernet::tx(),
        ethernet::rx(1, 0),
        i2c::controller(2),
        i2c::target(0x42, 0),
        ws2812::tx(3, 4, 3),
        ps2::rx(),
        quadrature::counter(),
        usb::half_duplex(10, 3, 2),
        mil1553::rx(10),
    ] {
        let text = Listing::from_program(&program).to_string();
        let back = Listing::from_text(text.as_str())
            .assemble()
            .unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(back.instructions, program.instructions, "{text}");
        assert_eq!(back.config, program.config, "{text}");
        assert_eq!(back.side_count, program.side_count, "{text}");
        assert_eq!(
            (back.wrap_bottom, back.wrap_top),
            (program.wrap_bottom, program.wrap_top),
            "{text}"
        );
    }
}
