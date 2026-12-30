# Written by `cargo run -p ferisc --example micropython`: do not edit.
from ferisc import Program

# uart::tx(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.
uart_tx = Program(
    (
        0x80A0, 0xE600, 0xE027, 0x6601, 0x0043, 0xE601,
    ),
    origin=0,
    execctrl=0x500,
    shiftctrl=0xC,
    pinctrl=0x2010,
    codectrl=0x0,
    crcpoly=0x0,
)

# uart::rx(8, 0): 8N1, 8 steps per bit. in_ = jmp = RX; the byte is word >> 24.
# IRQ flag 0 is a framing error.
uart_rx = Program(
    (
        0x2020, 0xEA27, 0x4001, 0x0642, 0x00C8, 0xC000, 0x20A0, 0x0000,
        0x8020,
    ),
    origin=0,
    execctrl=0x800,
    shiftctrl=0xC,
    pinctrl=0x0,
    codectrl=0x0,
    crcpoly=0x0,
)

# spi::master(2, 2, 8): mode 0, 4 steps per bit. out = MOSI, side = SCK, in_ = MISO.
# Send byte << 24, receive the byte.
spi_master = Program(
    (
        0x6101, 0x5101,
    ),
    origin=0,
    execctrl=0x100,
    shiftctrl=0x80803,
    pinctrl=0x100010,
    codectrl=0x0,
    crcpoly=0x0,
)

# i2c::controller(2): 100 kHz with 1 MHz steps. set = in_ = SDA (GPIO 0 to 7), SCL is
# the next GPIO; run SET_PINS_0 and SET_PINDIRS_0 first. Words: i2c::word in the crate.
i2c_controller = Program(
    (
        0x80A0, 0x6021, 0x0028, 0xE182, 0xE080, 0x21A1, 0xE181, 0xE183,
        0xE048, 0x6021, 0x0031, 0xE182, 0xE080, 0x21A1, 0x4101, 0xE182,
        0x0016, 0xE183, 0xE081, 0x21A1, 0x4101, 0xE183, 0x0089, 0x6021,
        0x0020, 0xE183, 0xE081, 0x21A1, 0xE180,
    ),
    origin=0,
    execctrl=0x1C00,
    shiftctrl=0x901,
    pinctrl=0x4000,
    codectrl=0x0,
    crcpoly=0x0,
)

# onewire::controller(): 1 MHz steps. set = out = in_ = the bus (GPIO 0 to 7); run
# SET_PINS_0 and SET_PINDIRS_0 first. Words: onewire::reset and onewire::byte in the crate.
onewire_controller = Program(
    (
        0x80A0, 0xA0EF, 0x6021, 0x002D, 0xE047, 0xE581, 0x6881, 0x5F01,
        0xAC42, 0xE480, 0x0085, 0x4078, 0x0019, 0xE081, 0xE02F, 0xBC42,
        0x014F, 0xFF80, 0xBF42, 0xA442, 0x4001, 0x407F, 0xE02D, 0xBE42,
        0x0057, 0x8020,
    ),
    origin=0,
    execctrl=0x1900,
    shiftctrl=0xC,
    pinctrl=0x2010,
    codectrl=0x0,
    crcpoly=0x0,
)

# ws2812::tx(3, 4, 3): 8 MHz steps. side = the data line. One LED per word:
# green << 24 | red << 16 | blue << 8.
ws2812_tx = Program(
    (
        0x6221, 0x1223, 0x1300, 0xA342,
    ),
    origin=0,
    execctrl=0x300,
    shiftctrl=0x180006,
    pinctrl=0x100000,
    codectrl=0x0,
    crcpoly=0x0,
)

# dmx512::tx(): 1 MHz steps. out = set = TX; run SET_PINS_1 first. Send the number of
# slots - 1, then the slots, start code first.
dmx512_tx = Program(
    (
        0x80A0, 0x6020, 0xE000, 0xE043, 0xBF42, 0x0084, 0xEB01, 0x80A0,
        0xE200, 0xE047, 0x6001, 0x028A, 0xE501, 0x0047,
    ),
    origin=0,
    execctrl=0xD00,
    shiftctrl=0xC,
    pinctrl=0x2010,
    codectrl=0x0,
    crcpoly=0x0,
)

# nec::rx(): 128000 / 9 = 14222 Hz steps. in_ = jmp = the receiver's output. One word
# per frame: address, its inverse, command, its inverse, from bit 0.
nec_rx = Program(
    (
        0xE03F, 0x2020, 0x0020, 0x0005, 0x0000, 0xBF42, 0xBF42, 0x00C0,
        0xBF42, 0xAE42, 0xE03F, 0x3FA0, 0xA342, 0x00D0, 0xA0CB, 0x001E,
        0xE05F, 0xEE3F, 0x2020, 0x0020, 0xE03F, 0x2BA0, 0x4001, 0x00DA,
        0x0094, 0x001E, 0x2020, 0x0020, 0x0094, 0x001E, 0x8020,
    ),
    origin=0,
    execctrl=0x201E00,
    shiftctrl=0xC,
    pinctrl=0x0,
    codectrl=0x0,
    crcpoly=0x0,
)

# quadrature::counter(): full speed (60 MHz steps). in_ = A, B is the next GPIO. Send
# any word, receive the position + 0x80000000.
quadrature_counter = Program(
    (
        0xE041, 0xA052, 0x4002, 0xA0E6, 0xA042, 0xA042, 0xA042, 0xA042,
        0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042,
        0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042,
        0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042, 0xA042,
        0x0015, 0x0012, 0x0010, 0x0015, 0x0010, 0x0015, 0x0015, 0x0012,
        0x0012, 0x0015, 0x0015, 0x0010, 0x0015, 0x0010, 0x0012, 0x0015,
        0x0095, 0x0015, 0xA04A, 0x0094, 0xA04A, 0xA02D, 0x003C, 0xA027,
        0x80A0, 0xA0E1, 0xA0C2, 0x8020, 0xE022, 0xA0C1, 0x40E2, 0x4002,
        0xA0E6, 0xA0A6,
    ),
    origin=0,
    execctrl=0x4100,
    shiftctrl=0x8,
    pinctrl=0x0,
    codectrl=0x0,
    crcpoly=0x0,
)

# can::tx(): 10 steps per bit. out = set = TX, in_ = RX. Words: can.rs in the crate.
can_tx = Program(
    (
        0xFF01, 0x7F20, 0x6001, 0x0042, 0xA0E4, 0xE02E, 0x6001, 0x0046,
        0xE001, 0xE501, 0x4001, 0x9F20, 0x7F60,
    ),
    origin=0,
    execctrl=0xC00,
    shiftctrl=0x2,
    pinctrl=0x2010,
    codectrl=0x951,
    crcpoly=0x8B320000,
)

# can::rx(1): 10 steps per bit. in_ = RX, out = set = TX. IRQ flag 1 is a CRC error.
can_rx = Program(
    (
        0xE001, 0xA063, 0x2420, 0xE032, 0x4001, 0x0044, 0xA0E6, 0x6044,
        0xE02E, 0x4001, 0x0049, 0xE027, 0x0089, 0xE001, 0x8020, 0xA024,
        0x0133, 0xDE01, 0x0000, 0xA803,
    ),
    origin=0,
    execctrl=0x1300,
    shiftctrl=0x9,
    pinctrl=0x2010,
    codectrl=0x952,
    crcpoly=0x8B320000,
)

# timed::stamp_edges(): CLKDIV 0. in_ = the pin. One word per edge, the shared clock
# when it was seen: rising, falling, rising, ...
stamp_edges = Program(
    (
        0x20A0, 0xA0DB, 0x8020, 0x2020, 0xA0DB, 0x8020,
    ),
    origin=0,
    execctrl=0x500,
    shiftctrl=0xC,
    pinctrl=0x0,
    codectrl=0x0,
    crcpoly=0x0,
)

# timed::pulse_at(3): CLKDIV 0. set = the pin; run SET_PINDIRS_1 first. Send a time
# (Ferisc.now() + n): a 3-cycle pulse then.
pulse_at = Program(
    (
        0x80A0, 0xA047, 0x20E0, 0xE201, 0xE000,
    ),
    origin=0,
    execctrl=0x400,
    shiftctrl=0xC,
    pinctrl=0x2000,
    codectrl=0x0,
    crcpoly=0x0,
)

# timed::pins_at(4): CLKDIV 0. out = the first of 4 pins; run SET_PINDIRS for them.
# Send a time, then the values the pins take at that time.
pins_at = Program(
    (
        0x80A0, 0xA047, 0x80A0, 0x20E0, 0x6004,
    ),
    origin=0,
    execctrl=0x400,
    shiftctrl=0xC,
    pinctrl=0x40,
    codectrl=0x0,
    crcpoly=0x0,
)

# timed::uart_tx_at(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.
# Send a time, then the byte that starts at that time (within one step).
uart_tx_at = Program(
    (
        0x80A0, 0xA047, 0x80A0, 0x20E0, 0xE600, 0xE027, 0x6601, 0x0046,
        0xE601,
    ),
    origin=0,
    execctrl=0x800,
    shiftctrl=0xC,
    pinctrl=0x2010,
    codectrl=0x0,
    crcpoly=0x0,
)
