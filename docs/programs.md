# Protocol programs

ferisc has no protocol logic: every protocol below is a program of
`ferisc::programs` (`crates/ferisc/src/programs/`, one module per protocol,
written with the Rust frontend of [frontend.md](frontend.md)). There are 108
programs in 106 modules, covering the 126 protocols and device families of the
tables, and 4 more in `timed` that put [the shared clock](#on-the-shared-clock)
to use. A program is a Rust function: its parameters (bit period, pins,
polarity, IRQ flag...) are evaluated when it is built, so one function
serves every rate and wiring.

Every row has a whole-chip test that drives the pads through the host SPI
port against a model of the other side: a device, a bus decoder,
or a second program on the same chip. Many are also checked by
[sigrok's decoders](#independent-decoders), and all by
[timing contracts](#timing-contracts).

- **Words**: size in instruction words, out of 256 per state machine. A
  program must keep each loop in one 32-word page, since `jmp` stays in its
  page ([isa.md](isa.md#jmp-cond-addr)).
- **SMs**: state machines used. The chip has four, each with its own
  memory, so four programs run at once (for example a USB device next to a
  10BASE-T node).
- Helpers named in the Programs column (`midi`, `modbus`, `crsf`...) are
  host-side Rust functions that build or check frames for a generic program.

## Catalog

The tests live in `crates/ferisc-harness/tests/protocols/`, one module per family below:
`cargo test --test protocols serial::` runs one family,
`cargo test --test protocols dmx512` the tests of one protocol.

### Serial links (UART family) and fieldbuses

Tests: `crates/ferisc-harness/tests/protocols/serial.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| UART 8N1 | `uart::tx`, `uart::rx` | 1 each | 6, 9 | TX, RX | UART decoder, generated line |
| UART, any frame (7E1, 8E1, 8N2, 9-bit, ...) | `uart::tx_frame`, `uart::rx_frame` | 1 each | 7, 9 | TX, RX; parity computed by the host (`with_parity`, `check_parity`) | 8E2 looped back, UART decoder |
| RS-485 with driver enable (Modbus RTU) | `rs485::tx` | 1 | 12 | DI, DE (side-set) | frames back to back and alone, DE timing |
| Modbus RTU | `rs485::tx`, `uart::rx_frame` (helpers `modbus`) | 1 each | 12, 9 | DI, DE; RO | 8E1 request and response looped back, CRC-16 |
| LIN | `lin::tx` (+ `uart::rx`) | 1 (+ 1) | 6 | TXD (RXD) of a LIN transceiver | break (as a framing error), sync, PID, enhanced checksum, looped back |
| DMX512 | `dmx512::tx` | 1 | 14 | to an RS-485 driver | break, mark after break, 8N2 slots |
| DMX512 receiver | `dmx512::rx` | 1 | 10 | from an RS-485 receiver | two packets from `dmx512::tx`: break marker, start code, slots |
| MIDI | `uart::tx`, `uart::rx` (helpers `midi`) | 1 each | 6, 9 | TX, RX | channel messages looped back, running status |
| S.BUS (RC receivers) | `sbus::tx`, `sbus::rx` | 1 each | 6, 10 | inverted line | 25-byte frame looped back, 16 channels |
| CRSF (ExpressLRS) | `uart::tx`, `uart::rx` (helpers `crsf`) | 1 each | 6, 9 | TX, RX | RC channels frame at exactly 420,000 baud (fractional divider), CRC-8 |
| SDI-12 | `sdi12::tx`, `sdi12::rx` | 1 each | 10, 10 | data line (GPIO 0 to 7) | sensor model: break, "0M!", answer after the line is released |
| ISO 7816 T=0 smart card | `iso7816::reader` (+ `clock::square` for CLK) | 1 (+ 1) | 32 | I/O open drain (GPIO 0 to 7); CLK | card model at 372 clocks per etu: SELECT, procedure byte, data, status 90 00; the reader signals a parity error and the card repeats, the card rejects a data byte and the reader repeats it |
| NMEA 0183 (GPS, marine) | `uart::tx`, `uart::rx` (helpers `nmea`) | 1 each | 6, 9 | TX, RX | GGA and RMC sentences at 4800 baud, the reference checksum (*47) |
| SAE J1708 / J1587 | `uart::tx`, `uart::rx` (helpers `j1708`) | 1 each | 6, 9 | to and from an RS-485 transceiver | road speed message, checksum |
| IO-Link (COM2, M-sequence type 0) | `uart::tx_frame`, `uart::rx_frame` (helpers `iolink`) | 1 each | 7, 9 | C/Q through an IO-Link PHY | 8E1 master request and device answer, 6-bit CKT/CKS checksums |
| ARM SWO / ITM trace (UART mode) | `uart::rx` (helpers `itm`) | 1 | 9 | SWO | sync, printf bytes on port 0, 16- and 32-bit stimulus packets at 2 Mbaud |
| Dynamixel Protocol 2.0 servos | `uart::tx`, `uart::rx` (helpers `dynamixel`) | 1 each | 6, 9 | data line (through a tri-state buffer) | the manual's ping packet, byte stuffing, CRC-16 at 1 Mbaud |
| FlySky i-BUS | `uart::tx`, `uart::rx` (helpers `ibus`) | 1 each | 6, 9 | TX, RX | 14 channels at 115,200 baud, checksum |
| K-line (ISO 14230 KWP2000, ISO 9141) | `uart::tx`, `uart::rx` (helpers `kline`) | 1 each | 6, 9 | to an L9637 transceiver | 25 ms fast init, StartCommunication (C1 33 F1 81 66) and its answer at 10,400 baud |
| PROFIBUS DP (FDL) | `uart::tx_frame`, `uart::rx_frame` (helpers `profibus`) | 1 each | 7, 9 | RS-485 | SD2 telegram 8E1, FCS |
| M-Bus (meter reading) | `uart::tx_frame`, `uart::rx_frame` (helpers `mbus`) | 1 each | 7, 9 | through an M-Bus level converter | REQ_UD2 short frame and RSP_UD long frame at 2400 baud 8E1 |
| DMX512 RDM | `dmx512::tx`, `dmx512::rx` (helpers `rdm`) | 1 each | 14, 10 | RS-485 | GET DEVICE_INFO and its response after breaks, checksum |
| ARINC 429 | `arinc429::tx` (+ `parallel::capture`) | 1 (+ 1) | 12 | HI-A, HI-B to a line driver | 100 kbit/s words decoded from the line receiver: labels, parity, 4 null bits between words |

### Synchronous buses: SPI, I2C and relatives

Tests: `crates/ferisc-harness/tests/protocols/buses.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| SPI mode 0 | `spi::master` | 1 | 2 | MOSI, SCK (side-set), MISO | MOSI looped back to MISO |
| SPI modes 0 to 3 | `spi::master_mode` | 1 | 6 | MOSI, SCK (side-set), MISO | device model in each mode, both directions |
| SPI mode 0 target (slave) | `spi::target`, `spi::select` | 1, or 2 to release MISO | 12, 4 | MOSI, SCK, CS inputs; MISO (GPIO 0 to 7 with `select`) | master model, another target on the bus, up to SCK = clk / 12 |
| Quad SPI flash read (0x6B) | `qspi::read` | 1 | 16 | IO0 to IO3 (GPIO 0 to 7), SCK and CS (side-set) | flash model: command, address, dummy clocks, nibbles |
| Microwire EEPROM (93C46) | `spi::master_mode` (helpers `microwire`) | 1 | 6 | DI, SK (side-set), DO | 93C46 model: start bit, READ, dummy 0, 16 bits |
| I2C controller | `i2c::controller` | 1 | 29 | SDA, SCL open drain (GPIO 0 to 7) | bus decoder, clock stretching |
| I2C target | `i2c::monitor`, `i2c::target` | 2 | 9, 54 | SDA, SCL open drain | the controller on the same bus |
| SMBus with PEC | `i2c::controller` (helpers `smbus`) | 1 | 29 | SDA, SCL open drain | device model: Write Word, Read Word with PEC, absent device |
| MDIO (clause 22, 45) | `mdio::controller` | 1 | 11 | MDIO open drain (GPIO 0 to 7), MDC (side-set) | PHY model: identifier, write then read back, absent PHY |
| TM1637 LED display | `i2c::controller` (bytes reversed by `tm1637::*`) | 1 | 29 | DIO, CLK open drain (GPIO 0 to 7) | driver model: commands, ACKs |
| SD card, native SD bus (1 bit) | `sd::bus` (helpers `sd`: CRC7, CRC16, commands, responses) | 1 | 32 | CMD (GPIO 0 to 7), DAT0, CLK (side-set) | card model: CMD0, CMD8, ACMD41, CMD2 (136-bit R2), CMD3, CMD7, CMD17 with a 512-byte block and its CRC16; CLK 7.5 MHz (up to 15) |
| SD card, SPI mode | `spi::master_mode` (helpers `sd`) | 1 | 6 | MOSI, SCK (side-set), MISO; CS by the host | card model: CMD0, CMD8, CMD55 + ACMD41, CMD58, CMD17, start token, 512-byte block and CRC16 |
| NES and SNES gamepads | `nes::read` | 1 | 8 | CLOCK and LATCH (side-set), DATA | 4021 model: 8 and 16 buttons, latch pulse |
| PlayStation controller | `spi::master_mode` (helpers `psx`) | 1 | 6 | COMMAND, CLK (side-set), DATA | pad model in SPI mode 3, LSB first: poll, ID 0x41 0x5A, buttons |
| SpaceWire (data-strobe) | `parallel::out` (host coder `spacewire`) | 1 | 1 | D, S | D xor S changes every bit; NULL, FCT, data, EOP, EEP with parity decoded back |

### Links that use the line coder

Tests: `crates/ferisc-harness/tests/protocols/line_coded.rs` (10BASE-T: `crates/ferisc-harness/tests/ethernet.rs`).

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| CAN | `can::tx`, `can::rx` | 2 | 13, 20 | TX, RX | the two on one bus, corrupted frame |
| CAN FD (ISO, up to 64 bytes, no bit rate switch) | `can_fd::tx`, `can_fd::rx`, `can_fd::checker` twice | 4 (receiver: 3) | 11, 48, 25 | TX; RX; ACK pins ANDed into the TXD | 11 frames of 0 to 64 bytes on one bus: dynamic stuff bits, stuff count, fixed stuff bits, CRC-17 and CRC-21 in the line coder, ACK; a frame with a bad CRC left unacknowledged |
| FlexRay (10 Mbit/s, one channel) | `flexray::tx`, `flexray::rx` | 1 each | 25, 19 | TxD, TxEN; RxD | transceiver model: static frames, header CRC-11, frame CRC-24 in the line coder, byte start sequences, exact bit timing, a corrupted frame |
| USB low speed | `usb::rx`, `usb::half_duplex` | 2 | 16, 20 | D-, D+ (GPIO 0 to 7 to share the pair) | TX looped back to RX; host model: control transfer; next to Ethernet |
| USB full speed (12 Mbit/s) | `usb::rx`, `usb::half_duplex` | 2 | 16, 20 | D-, D+ (GPIO 0 to 7) | host model: control read (SETUP, IN, status) at 5 clocks per bit, answers in one quad burst; the model waits for them, while a real host allows only 7.5 bit times (a host SPI round trip is longer) |
| HDLC | `hdlc::tx` | 1 | 16 | TX | flags, stuffing, CRC-16 |
| MIL-STD-1553B | `mil1553::tx`, `mil1553::rx` | 1 each (2 per bus) | 27, 29 | TX-/TX+ to a bus driver; receiver's positive and negative outputs | 1553 encoding; generated bus (1 % slow, parity error); buses A and B at once |
| 10BASE-T | `ethernet::tx`, `ethernet::rx` | 2 | 32, 19 | TD+/TD-, comparator | 802.3 encoding |
| 10BASE-T bridge, 2 ports | `ethernet::tx`, `ethernet::rx` twice | 4 | 32, 19 | two pairs, two comparators | the host forwards frames both ways (`crates/ferisc-harness/tests/ethernet.rs`) |
| Manchester stream (RFID, radio modules) | `manchester::tx`, `manchester::rx` | 1 each | 3, 5 | output; input (and `jmp_pin`) | payload looped back with the sender 3 % slow (clock recovery) |
| USB Power Delivery | `spdif::tx` (host coder `usb_pd::encode`), `bmc::rx` | 1 each | 1, 18 | CC line (through a PHY or level shifter) | Source_Capabilities, GoodCRC, SOP' Request, Hard Reset looped back; 4b5b, CRC-32, the line decoded on its own |
| EM4100 125 kHz RFID | `manchester::rx` (+ `manchester::tx` as a tag; helpers `em4100`) | 1 (+ 1) | 5 (3) | demodulated envelope | frames of two tags with row and column parities, the tag 2 % slow |
| Qi wireless power packets | `bmc::rx` (+ `spdif::tx` as a receiver; helpers `qi`) | 1 (+ 1) | 18 (1) | demodulator output | signal strength, control error and received power packets: 11-bit bytes, checksum |

### Single-wire and pulse-coded devices

Tests: `crates/ferisc-harness/tests/protocols/pulse_coded.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| 1-Wire controller | `onewire::controller` | 1 | 26 | one open-drain pin | DS18B20-like device: READ ROM, CRC-8 |
| DHT11 / DHT22 | `dht::read` | 1 | 23 | one open-drain pin (GPIO 0 to 7) | DHT22 model: start pulse, response, 40 bits, checksum |
| WS2812 LEDs | `ws2812::tx` | 1 | 4 | side-set | pulse widths |
| SK6812 RGBW LEDs | `ws2812::tx_rgbw` | 1 | 4 | data (side-set) | pulse widths decoded into 32-bit colours |
| PS/2 device to host | `ps2::rx` | 1 | 24 | DATA, CLK inputs | keyboard frames, parity error, frames cut short by the device or the host |
| PS/2 host to device | `ps2::host_tx` | 1 | 13 | DATA, CLK open drain (GPIO 0 to 7) | keyboard model: request to send, bits, parity, ACK |
| HDMI CEC initiator | `cec::initiator` | 1 | 13 | CEC line open drain (GPIO 0 to 7) | TV model: start bit, blocks, ACK, unacknowledged poll |
| DALI | `dali::tx`, `dali::rx` | 1 each | 13, 6 | bus interface out and in | 16-bit forward and 8-bit backward frames on the wire and looped back |
| Wiegand | `wiegand::tx`, `wiegand::rx` | 1 each | 9, 11 | D0, D1 | 26-bit H10301 frames looped back, pulses on the wire |
| DShot (drone ESCs) | `dshot::tx` | 1 | 4 | side-set | bit widths and periods, checksums |
| SENT (SAE J2716) | `sent::tx` | 1 | 10 | output | synchronisation pulse and nibble periods |
| DCC (model railway) | `dcc::tx` | 1 | 9 | two opposite outputs to an H-bridge | half-bit widths of a speed and an idle packet |
| RC PPM, pulse trains | `ppm::tx` | 1 | 6 | output | pulse widths and positions of two frames |
| SAE J1850 VPW (OBD-II) | `j1850::tx`, `j1850::rx` | 1 each | 17, 30 | TX to a bus driver; RX | frames looped back with exact 64/128/200 us symbols, CRC-8; receiver against generated waveforms at the limits of the tolerances |
| N64 and GameCube controllers (joybus) | `joybus::host` | 1 | 15 | data line open drain (GPIO 0 to 7) | controller model: N64 info and state, GameCube poll (24-bit command, 8-byte answer) |
| Morse code (CW keying) | `parallel::out` (helpers `morse`) | 1 | 1 | key output | text keyed, timed by `pulse::levels` and decoded back |

### Audio and time codes

Tests: `crates/ferisc-harness/tests/protocols/audio.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| I2S | `i2s::tx` | 1 | 8 | data, BCLK and LRCLK (side-set) | I2S receiver model |
| I2S receiver (clock master) | `i2s::rx` | 1 | 11 | data in, BCLK and LRCLK (side-set) | I2S ADC model |
| TDM (DSP mode) | `tdm::tx` | 1 | 10 | data, BCLK and FSYNC (side-set) | receiver model: 4 slots of 16 bits |
| PDM microphone, PDM output | `pdm::mic`, `pdm::out` | 1 each | 2, 1 | clock (side-set) and data in; data out | microphone model; bit stream |
| S/PDIF, AES3 out | `spdif::tx` (host biphase-mark coder `spdif::encode`) | 1 | 1 | output | decoder: preambles B/M/W, samples, parity, channel status |
| SMPTE linear timecode (LTC) | `spdif::tx` (host coder `ltc::encode`) | 1 | 1 | output | biphase-mark decoder: timecodes, sync word, polarity bit |
| IRIG-B time code | `spdif::tx` (host coder `irig::encode`) | 1 | 1 | output | pulse widths decoded into times |
| DCF77 time signal | `pulse::levels` (helpers `dcf77`; `parallel::out` plays the signal) | 1 (+ 1) | 11 (1) | receiver module output | three minutes across New Year and summer time decoded, a minute with a parity error |

### Infrared

Tests: `crates/ferisc-harness/tests/protocols/infrared.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| NEC infrared | `nec::rx` | 1 | 31 | IR receiver output | frames, repeat codes, glitch, distorted pulses, a frame cut short |
| Infrared remote TX (NEC, RC5, SIRC) | `ir::tx` | 1 | 5 | IR LED (carrier on OUT) | bursts and spaces of each frame; demodulator model into `pulse::levels` |
| Pulse timing (IR receivers, logic analyser) | `pulse::levels` | 1 | 11 | input (and `jmp_pin`) | every run of an IR envelope |
| RC6 (mode 0), JVC and Samsung remotes | `ir::tx` (host coders `ir::rc6`, `ir::jvc`, `ir::samsung`) | 1 | 5 | IR LED | each frame through a demodulator model and `pulse::levels`, decoded back (`ir::decode_rc6`, `ir::decode_pulse_distance`) |
| 433 MHz OOK remotes (EV1527) | `parallel::out` (helpers `ook`) | 1 | 1 | to a transmitter module | codes repeated with their sync, timed by `pulse::levels` and decoded |

### Debug probes

Tests: `crates/ferisc-harness/tests/protocols/debug_probes.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| JTAG | `jtag::probe` | 1 | 6 | TDI, TMS, TCK (side-set), TDO | TAP controller: IDCODE, IR, user register |
| SWD | `swd::probe` | 1 | 15 | SWDIO (GPIO 0 to 7), SWCLK (side-set) | SW-DP: line reset, IDCODE, CTRL/STAT |

### Displays, LEDs and shift registers

Tests: `crates/ferisc-harness/tests/protocols/displays.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| APA102 / SK9822 LEDs, MAX7219 | `spi::master`, `shift_register::out` (helpers `apa102`, `max7219`) | 1 each | 2, 5 | data and clock (and LOAD) | frames and registers decoded |
| HD44780 LCD (4-bit) | `hd44780::write` | 1 | 6 | D4 to D7, RS, E (side-set) | controller model: init into 4-bit mode, commands, text, waits |
| 8080 display bus | `parallel::i8080` | 1 | 4 | D0 to D7, D/C, /WR (side-set) | transfers latched on /WR |
| 74HC595, 74HC165 chains | `shift_register::out`, `shift_register::input` | 1 each | 5, 6 | data, clock and latch or load (side-set) | models of both chips |

### Sensors and converters

Tests: `crates/ferisc-harness/tests/protocols/sensors.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| SSI absolute encoders | `ssi::read` | 1 | 7 | CLK (side-set), DATA in | 13-bit Gray code encoder model with monoflop |
| BiSS-C encoders | `biss::read` | 1 | 15 | MA (side-set), SLO in | encoder model: ack, start, CDS, 18-bit position, error and warning, CRC-6 |
| HX711 load cell ADC | `hx711::read` | 1 | 8 to 12 | PD_SCK (side-set), DOUT | ADC model: ready, 24 bits, 25 and 27 pulses |
| MAX31855 thermocouple | `spi::master_mode` (helper `max31855::decode`) | 1 | 6 | SCK (side-set), SO | chip model: the datasheet's temperatures, open thermocouple fault |
| MAX6675 thermocouple | `spi::master_mode` (helpers `max6675`) | 1 | 6 | SCK (side-set), SO | chip model: 25.25 C, 1023 C, open thermocouple |
| Sigma-delta ADC, touch key, key matrix | `sensing::sigma_delta`, `sensing::touch`, `sensing::keypad` | 1 each | 3, 10, 12 | comparator and RC; electrode; rows (GPIO 0 to 7) and columns | RC models: density, discharge time with and without a finger; 4x4 matrix |
| Pulse width, HC-SR04 ranger | `pulse::high_width`, `pulse::ranger` | 1 each | 8, 10 | input (and `jmp_pin`); trigger on SET | widths from 7 to 1,001 clocks; sensor model |

### Motion, timing and instruments

Tests: `crates/ferisc-harness/tests/protocols/motion.rs`.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| PWM, RC servo | `pwm::out` | 1 | 11 | SET pin | high and low times at 5 levels, 0 %, change on the fly |
| Clock, pulse bursts (stepper STEP) | `clock::square`, `clock::burst` | 1 each | 2, 6 | side-set | periods, pulse counts, one word per burst |
| Quadrature encoder | `quadrature::counter` | 1 | 66 (page 0 sets up, table at 32) | A, B inputs | steps both ways across 0, restart |
| Quadrature encoder simulator | `parallel::out` (helper `quadrature::pattern`) | 1 | 1 | A, B | `quadrature::counter` on another SM: positions after each move |
| Frequency counter | `pulse::period` | 1 | 10 | input | the PPM line: every period to the step |
| Pattern generator, logic analyser | `parallel::out`, `parallel::capture` | 1 each | 1, 2 | up to 32 OUT / IN pins | stepper half steps looped back, trigger on a pin |
| XY2-100 laser galvo | `xy2::tx` | 1 | 2 | SYNC, X, Y, CLOCK (side-set) | scanner model: 2 MHz clock, 20-bit frames, control bits, parity |

### On the shared clock

The four state machines read one 32-bit clock of system clock cycles
(`TIME`, [isa.md](isa.md#wait-polarity-source-index)): `isr = time` stamps
an event, `wait(deadline())` acts when the clock reaches Y, and a deadline
met late raises `FDEBUG[4 + sm]`. These programs run with `CLKDIV` 0, to
the cycle (with a divider, within one step); the host reads the clock at
`TIME` (`now()` in [the MicroPython driver](demo-board.md#the-shared-clock)).
Tests: `crates/ferisc-harness/tests/shared_clock.rs`.

| Use | Program | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| Timestamps of every edge: a logic analyser that sends times, not samples; widths, periods, delays between two pins | `timed::stamp_edges` | 1 | 6 | input | edges 3 to 3,984 cycles apart, every difference to the cycle |
| A pulse at a set time: trigger a sensor, a camera, a scope; several SMs fire in the same cycle | `timed::pulse_at` | 1 | 5 | SET pin | `stamp_edges` on the same pin: each pulse the same delay after its time, its width exact; a time already past flagged late |
| Pins set on a schedule: chip selects, enables, any waveform at exact times | `timed::pins_at` | 1 | 5 | up to 16 OUT pins | two SMs, same times: pins change in the same cycle, at the times given |
| A UART byte that starts at a set time: time slots, a reply at an exact delay, two buses with a known offset | `timed::uart_tx_at` | 1 | 9 | TX | `uart::rx` reads the bytes and `stamp_edges` times each start bit: to the cycle at `CLKDIV` 0, within one step at 1 Mbaud |

Stimulus and answer on one clock: `pulse_at` on one state machine and
`stamp_edges` on another give the delay of a device's answer to the cycle
(16.7 ns), whatever the host and its link do meanwhile; `demo.clock()` on
the demo board does it with no wire.

### Written for sigrok's decoders

Tests: `crates/ferisc-harness/tests/sigrok.rs`. Protocols chosen because sigrok ships a decoder
for them, written after the RTL freeze; each test is judged by that
decoder (and by a device model where there is a reply).

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| Sega Maple Bus (Dreamcast pads, VMU) | `maple::host_tx` (helpers `maple::frame`) | 1 | 31 | SDCKA, SDCKB | three frames: header, data words, checksum, start and end patterns (`maple_bus`) |
| AC'97 AC-link | `ac97::link` (helpers `ac97::frames`, `slots_in`) | 1 | 2 | BIT_CLK (side-set), SDATA_OUT, SYNC, SDATA_IN | register read and write, PCM slots out; a codec model's tag, register reply and PCM in, read by the chip and by `ac97` |
| Renesas AUD branch trace | `aud::trace` | 1 | 12 | AUDCK (side-set), AUDATA0 to 3, AUDSYNC | 32-bit branch addresses (`aud`) |
| Commodore serial IEC bus | `iec::controller` (helpers `iec::command`, `data`, `transfer`) | 1 | 23 | ATN, CLK, DATA through open-collector drivers; DATA in | disk drive model: LISTEN, OPEN, a file name with EOI, data, CLOSE, UNLISTEN (`ieee488` in IEC mode) |
| ISO/IEC 14443-A reader (modified Miller) | `iso14443a::reader_tx` (helpers `frame_bits`, `short_frame_bits`) | 1 | 31 | carrier key | REQA, ANTICOLLISION and HLTA frames with parity (`miller`) |
| ST7735 / ST7789 TFT displays | `st7735::write` | 1 | 11 | SCK and CS (side-set), MOSI, D/C | init commands, window, pixels (`st7735`) |
| Stepper drivers (STEP/DIR) | `stepper::steps` (helper `stepper::segment`) | 1 | 7 | STEP (side-set), DIR | a speed ramp and a move back: speeds and positions (`stepper_motor`) |
| DSI lighting bus | `dsi::tx` | 1 | 13 | bus interface | 8-bit levels, both polarities (`dsi`) |
| PT2262 and EV1527 remote encoders | `ook::encoder` (helpers `ook::pt2262_words`, `ev1527_frame_words`) | 1 | 17 | to a transmitter module | a tri-state and a 24-bit code with their sync, each sent twice (`rc_encode`) |

### Held-out round (drawn at random, written after the RTL freeze)

Tests: `crates/ferisc-harness/tests/heldout.rs`. Protocols drawn from a sealed pool
([heldout/](../heldout/README.md)); every test is judged by sigrok's decoder.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| PJDL (PJON single wire), mode 1 | `pjdl::tx` (helper `pjdl::frame`) | 1 | 19 | the bus line | two frames: initializer, bytes (`pjdl`) |
| Atmel AVR PDI | `pdi::programmer` (helpers `pdi::frame`, `sts`, `stcs`, `NVM_KEY`) | 1 | 7 | PDI_DATA, PDI_CLK (side-set, never stops) | KEY with the NVM key, STCS reset, STS (`avr_pdi`) |
| TI SDQ | `sdq::tx` (+ `sdq::break_instructions` by EXEC) | 1 | 4 | the line | break and 6 bytes at 98.4 kbit/s (`sdq`) |
| SDA 2506 serial EEPROM | `sda2506::writer` (helpers `write`, `erase`) | 1 | 11 | CLK (side-set), DATA, CE | two writes and an erase (`sda2506`) |
| T55x7 RFID write | `rfid::field` (helpers `t55xx_write`, `t55xx_bursts`) | 1 | 6 | antenna driver (125 kHz carrier) | standard write of block 3 (`t55xx`) |
| EM4305 RFID write | `rfid::field` (helpers `em4305_write`, `em4305_bursts`) | 1 | 6 | antenna driver | write word, parities (`em4305`) |
| Gray-code absolute encoder | `parallel::out` (helpers `graycode`) | 1 | 1 | 4 or 8 code lines | two turns forward, one back (`graycode`) |
| Digital caliper | `caliper::tx` (helper `caliper::reading`) | 1 | 4 | CLK (side-set), DATA | mm, negative and inch readings (`caliper`) |

### Held-out round 2

Tests: `crates/ferisc-harness/tests/heldout2.rs`. A second draw from a new sealed pool
([heldout/round2/](../heldout/round2/README.md)); every test is judged by
sigrok's decoder.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| DS28EA00 1-Wire thermometer | `onewire::controller` | 1 | 26 | one open-drain pin | Read and Match ROM, Convert T polled, scratchpad write and read with CRC, power mode (`ds28ea00`) |
| AVR in-system programming | `spi::master` (helpers `avr_isp`) | 1 | 2 | MOSI, SCK (side-set), MISO | ATmega328P: programming enable, signature, fuses, chip erase, page load and write, flash and EEPROM reads (`avr_isp`) |
| 24xx I2C EEPROM | `i2c::controller` | 1 | 29 | SDA, SCL (open drain) | M24C02: byte and page writes, ACK polling, random, sequential and current-address reads (`eeprom24xx`) |
| SIPI over LFAST | `parallel::out` (helpers `lfast::frame`, `lfast::sipi`) | 1 | 1 | the LFAST data line | writes, reads, answers, trigger, ID read, a bad CRC (`lfast`, `sipi`) |
| STM32 JTAG debug port | `jtag::probe` (helpers `jtag::scan`, `jtag::reset`, `jtag::arm_dp`) | 1 | 6 | TDI, TMS, TCK (side-set), TDO | STM32F103 two-TAP chain: IDCODE, DP power-up, AP IDR, memory write and read (`jtag_stm32`) |
| Xicor X2444M NOVRAM | `microwire::master` (helpers `x2444m`) | 1 | 8 | DI, SK and CS (side-set), DO | recall, write enable, writes, reads, store, sleep (`x2444m`) |
| Z80 bus cycles | `z80::bus` (helper `z80::cycle`) | 1 | 7 | D0 to D7, /M1, /RD, /WR, /MREQ, /IORQ | opcode fetches, memory and I/O reads and writes of 6 instructions (`z80`) |
| 93xx Microwire EEPROM | `microwire::master` (helpers `microwire::word`, `erase`, `write_disable`) | 1 | 8 | DI, SK and CS (side-set), DO | 93C46: write enable, writes, reads, erase, write disable, a refused write (`eeprom93xx`) |

## Independent decoders

The tests above check each program against models written for ferisc. The
tests can also record the pads and hand them to sigrok's protocol decoders
(libsigrokdecode, through `sigrok-cli` in `nix develop .#sim`), which share
no code or assumptions with ferisc: a capture's sample rate is chosen so
that the test's step rate becomes the protocol's real rate, so the decoders
also check the timing. The tests compare the decoders' annotations (bytes,
fields, ACKs, CRC and parity verdicts, warnings) with what was sent, or for
a receiver with what the program returned. `crates/ferisc-harness/tests/sigrok.rs` holds the tests
written for sigrok; many tests of `crates/ferisc-harness/tests/protocols/` also decode their pins
(`Harness::capture` and `Sigrok` of `crates/ferisc-harness`).

**Read by sigrok: 78 of the 108 programs.** 13 more are read by other outside judges, and 15 measuring or reading programs are checked against outside measurements of their pins (both below): 106 in all.

| Decoder | Programs | Where |
| --- | --- | --- |
| `uart` | `uart::{tx, rx, tx_frame, rx_frame}` (8N1, 8E1, 8E2), `rs485::tx`, `sdi12::{tx, rx}` (7E1 inverted, break), `dmx512::{tx, rx}` (+ `dmx512`, RDM start code), `sbus::{tx, rx}` (+ `sbus_futaba`), MIDI, Modbus RTU, CRSF, NMEA 0183, J1708, IO-Link, Dynamixel, i-BUS, K-line, PROFIBUS, M-Bus | sigrok.rs, serial |
| `arm_itm` | SWO trace over `uart::tx_frame` (stimulus ports) | serial |
| `spi` | `spi::{master, master_mode}` (4 modes), `spi::{target, select}` (MISO only while CS is low), `shift_register::{out, input}`, APA102, MAX7219 (+ `max72xx`), Microwire, MAX31855, MAX6675, PlayStation pad (mode 3, LSB first) | sigrok.rs, buses, displays, sensors |
| `i2c` | `i2c::{controller, target, monitor}`, SMBus with PEC | sigrok.rs, buses |
| `can` | `can::{tx, rx}`, `can_fd::{tx, rx, checker}` | sigrok.rs |
| `onewire_link`, `onewire_network` | `onewire::controller` (READ ROM and its CRC) | sigrok.rs |
| `usb_signalling`, `usb_packet` | `usb::{rx, half_duplex}` (low and full speed) | sigrok.rs |
| `usb_power_delivery` | `spdif::tx` as a BMC encoder, `bmc::rx` | sigrok.rs, line_coded |
| `flexray` | `flexray::{tx, rx}` (header and frame CRC, a bad CRC seen as bad) | sigrok.rs, line_coded |
| `sdcard_sd`, `sdcard_spi` | `sd::bus`, SD over `spi::master_mode` | sigrok.rs |
| `sae_j1850_vpw` | `j1850::{tx, rx}` | sigrok.rs, pulse_coded |
| `jtag`, `swd` | `jtag::probe`, `swd::probe` | sigrok.rs, debug_probes |
| `mdio` | `mdio::controller` | sigrok.rs |
| `i2s`, `tdm_audio` | `i2s::{tx, rx}`, `tdm::tx` | sigrok.rs, audio |
| `rgb_led_ws281x` | `ws2812::{tx, tx_rgbw}` | sigrok.rs |
| `spdif` | `spdif::tx` | sigrok.rs |
| `cec` | `cec::initiator` (with a TV's ACKs) | sigrok.rs |
| `dali` | `dali::{tx, rx}` | sigrok.rs, pulse_coded |
| `wiegand` | `wiegand::{tx, rx}` | sigrok.rs, pulse_coded |
| `ir_nec`, `ir_rc5`, `ir_sirc`, `ir_rc6` | `ir::tx` (through a receiver model), `nec::rx` | sigrok.rs, infrared |
| `nes_gamepad` | `nes::read` (NES, SNES as two NES bytes) | buses |
| `xy2-100` | `xy2::tx` (both axes, parity) | motion |
| `em4100` | `manchester::tx` as a tag | line_coded |
| `qi` | `spdif::tx` as a bi-phase encoder (packets, checksums) | line_coded |
| `dcf77` | `parallel::out` keying the time code (a bad hour parity seen as bad) | audio |
| `morse` | `parallel::out` keying Morse | pulse_coded |
| `lin` | `lin::tx` | sigrok.rs |
| `ps2` | `ps2::rx` (parity errors included) | pulse_coded |
| `am230x` | `dht::read` (DHT22) | pulse_coded |
| `parallel` | `hd44780::write` (4-bit bus, RS) | displays |
| `pwm` | `pwm::out`, `clock::{square, burst}` | motion |
| `pjdl`, `avr_pdi`, `sdq`, `sda2506`, `t55xx`, `em4305`, `graycode`, `caliper` | `pjdl::tx`, `pdi::programmer`, `sdq::tx`, `sda2506::writer`, `rfid::field`, `parallel::out` (Gray codes), `caliper::tx` | heldout.rs |
| `ds28ea00`, `avr_isp`, `eeprom24xx`, `sipi` (on `lfast`), `jtag_stm32`, `x2444m`, `z80`, `eeprom93xx` | `onewire::controller`, `spi::master`, `i2c::controller`, `parallel::out`, `jtag::probe`, `microwire::master`, `z80::bus` | heldout2.rs |
| `maple_bus`, `ac97`, `aud`, `ieee488` (IEC), `miller`, `st7735`, `stepper_motor`, `dsi`, `rc_encode` | `maple::host_tx`, `ac97::link` (both directions), `aud::trace`, `iec::controller`, `iso14443a::reader_tx`, `st7735::write`, `stepper::steps`, `dsi::tx`, `ook::encoder` (PT2262, EV1527) | sigrok.rs |

**Read by another outside judge: 13 more programs.** sigrok ships no
decoder for these. Wireshark's `tshark` reads the 10BASE-T frames; the
others are read by community sigrok decoders, which
`scripts/outside_decoders.sh` fetches at pinned commits (the tests run it
when `target/outside-decoders` is missing; they are other people's code,
run as test tools, not copied into this repository). Each test also sends
a bad frame where the program lets the host make one, and checks that the
judge sees it as bad.

| Judge | Programs | What it checks | Where |
| --- | --- | --- | --- |
| `tshark` (Wireshark 4.6) | `ethernet::{tx, rx}` | Ethernet FCS, IPv4 and UDP checksums, addresses, payload; a flipped bit seen as bad | ethernet.rs |
| `dshot` (hyp0dermik-code) | `dshot::tx` | DShot600 throttle, telemetry bit, CRC; a bad CRC seen as invalid | outside_judges.rs |
| `dcc` (littleyoda) | `dcc::tx` | NMRA DCC preamble, addresses, speed instructions, error byte | outside_judges.rs |
| `sent` (DSView) | `sent::tx` | SAE J2716 calibration pulse, status, data, CRC at a 3 us tick; a bad CRC seen as an error | outside_judges.rs |
| `ppm` (Matvik) | `ppm::tx` | channel times, frames, sync gap | outside_judges.rs |
| `mil1553` (jmussman) | `mil1553::{tx, rx}` | MIL-STD-1553 syncs, words, parity, command fields at 1 Mbit/s | outside_judges.rs |
| `joybus` (loopj) | `joybus::host` | N64 and GameCube commands, the controller's answers | outside_judges.rs |
| `hdlc` (BwanaFr) | `hdlc::tx` | flags, bytes after unstuffing, CRC-16 (clock recovered by the test) | outside_judges.rs |
| `iso7816` (DSView) | `iso7816::reader` | T=0 characters at 372 card clocks an etu, parity, the command | outside_judges.rs |
| `arinc429` (FrancescoTalotta) | `arinc429::tx` | label, SDI, data, SSM, odd parity; a parity error seen | outside_judges.rs |
| `hx711` (tuhde) | `hx711::read` | 24-bit readings, the next channel and gain from the pulse count, power-down pulses | outside_judges.rs |
| `spacewire` (DSView) | SpaceWire over `parallel::out` (already counted above) | data-strobe characters, control codes, parity | outside_judges.rs |

**Measuring and reading programs against sigrok: 15 more.** These
programs turn what they see on their pins into numbers or words, so no
protocol decoder reads them directly. Here sigrok records the same pins and
measures or decodes them with its own tools, and the program's numbers must
agree with sigrok's, not only with the test's device model
(`crates/ferisc-harness/tests/protocols/judged.rs`, and `crates/ferisc-harness/tests/outside_judges.rs` for the
community decoders):

| Judge | Programs | What it checks |
| --- | --- | --- |
| `timing` (sigrok, sample counts) | `pulse::{high_width, ranger, levels, period}` | every width, echo, run and period the program returns is within its documented bounds of sigrok's count on the input pin |
| `timing` (sigrok) | `sensing::sigma_delta`, `sensing::touch` | the program's bit density against the comparator's duty cycle measured by sigrok; each discharge time against sigrok's width of the released, still-high electrode |
| `parallel` (sigrok) | `sensing::keypad`, `parallel::i8080` | the keys from the settled row and column pads; every byte and D/C level latched on the rising edge of /WR (data and D/C in two runs: this `parallel` fails on words over 8 bits) |
| `uart` (sigrok) | `parallel::capture` | the samples the chip returns, written as a capture file, read as the UART text that was sent |
| `spi` (sigrok, mode 2) | `ssi::read` | the 13-bit Gray code on the wire after the latching edge, word for word the program's |
| `em4100` (sigrok) | `manchester::rx` | the tags the reader decodes are, in order, the tags sigrok reads on the same line |
| `qspi` (DSView) | `qspi::read` | command 0x6B, 24-bit address, dummy cycles and every data byte |
| `ps2` (DSView) | `ps2::host_tx` | request to send, bytes, parity, stop bit, the device's ACK |
| `pdm` (ashley-b, SciPy) | `pdm::{mic, out}` | the bits at each clock edge are the bits the program read or played, at the levels encoded |

The DSView and PDM decoders need small compatibility fixes to load in this
libsigrokdecode (colour codes in annotation tuples, row ids, a bit mask
read as a tuple, NumPy 2 scalars); `scripts/outside_decoders.sh` makes
them with `sed` and says why, without changing what they decode. The PDM
decoder's own amplitude output is not used: with this SciPy it filters
each block of 10 bits alone, so its values do not follow the level.

So **106 of the 108 programs** are read or measured by an outside
implementation: 89 by sigrok's own decoders, 17 by Wireshark or pinned
community decoders.

**Not read by an outside judge: 2 programs.** `quadrature::counter` (no
quadrature decoder in sigrok or DSView) and `biss::read` (no BiSS decoder;
`spi` cannot read it: the last bit is read at the end of a high half of
MA, with no clock edge after it). They rest on the models of
`crates/ferisc-harness/tests/protocols/` and on their timing contracts. Among the protocols on programs that sigrok does read, JVC and Samsung IR (the `ir_irmp` decoder needs a library that the sim
shell lacks) have no decoder of their own.

## Timing contracts

`Timing::from_program` reads a compiled program and walks every path
through its code, without running it, from each event of its timing to the
next one: an output or pin direction write, a side-set change, an input
sample. A `wait` is where the outside world sets the time, so measures
start at its completion and never cross it; FIFOs are taken not to stall,
and both ways of every branch are followed. The result is the set of step
counts between events, plus whether a loop without events (a delay counted
by X or Y) or a jump through `pc` makes timing depend on data.
`crates/ferisc-harness/tests/timing_contracts.rs` holds a contract for each of the protocol
programs: for those whose timing follows from their parameters (UART, LIN,
SDI-12 and RS-485 bit times and sample points, Manchester, BMC and DALI
half bits, I2C quarters, WS2812 phases, SPI and clock phases...) the
contract is that formula, checked for every parameter value the program
accepts, and for the others the exact set as it is. A branch one step longer than its twin or a
forgotten delay adds an interval, and the test fails (it checks this on
two broken programs). Each program also carries its contract in
`#[program(timing(..))]`, and the macro runs the same walk while compiling:
a path outside the contract is a compile error at its statement
([frontend.md](frontend.md#timing-contracts)). The loader uses the same walk:
`Contract::certify` (and `Harness::load_certified`) refuses a program
whose paths break its `Contract`, with the path of each violation. The
steps it counts are the hardware's: `formal/timing.sby`
proves for any program that pins change only when an instruction issues,
that the next instruction issues exactly 1 + delay steps after one
completes, and that only a `wait`, the line coder's bit clock or a FIFO
(which sets the FDEBUG stall flag) can hold one back.

## Patterns

Some patterns recur, and show how far the instruction set goes without new
hardware:

- Open drain (I2C, 1-Wire, SWD): the output value stays 0 and `set pindirs`
  or `out pindirs` pulls the line low; a 1 bit releases it, so data is
  inverted with `mov osr, ~osr` before `out pindirs`.
- One word per transfer that carries its own framing bits (the I2C
  controller's START and STOP flags, the 1-Wire reset flag, the SWD read
  or write command), so the host never has to wait for the line.
- Several state machines on one bus that signal each other through IRQ
  flags: the I2C target's monitor raises START, which the target waits
  for at idle and tests between bits with `jmp pin` and `jmp_irq`; the USB
  receiver polls the end of packet flag of `usb::half_duplex` the same way.
- Half duplex on one state machine: `usb::half_duplex` watches the line
  for the end of packet while its TX FIFO is empty (`mov x, ~status`), and
  when the host queues a packet it takes the pair with `set pindirs`,
  sends it and lets go. With `usb::rx` it is a whole low-speed device on
  two state machines, so a chip runs it next to 10BASE-T (tested in
  `crates/ferisc-harness/tests/ethernet.rs`): every state machine has its own line coder.
- MIL-STD-1553: the sync, 1.5 bits positive then 1.5 negative, breaks the
  Manchester code on purpose, so it goes out as raw `set pins` levels; the
  receiver finds it as a level held longer than any data bit can hold it.
  The odd parity bit is a 1-bit CRC (polynomial x + 1, `crc_poly` 0x8000),
  computed by the line coder on both sides. Buses A and B run at once.
- Two Ethernet ports: two receivers follow two partners' clocks at once,
  so the chip is a 2-port bridge, the host storing and forwarding frames.
  A receiver and a transmitter at full rate together need 20 Mbit/s plus
  the SPI commands, the dummy cycles and the status polls. With SCK at the
  speed of the system clock (240 Mbit/s raw in quad mode) the bridge keeps
  up with both lines at full rate, frames one 802.3 gap apart; with SCK at
  clk / 8 (30 Mbit/s) it holds at about 60 % of the line's capacity
  (`two_port_bridge` in `crates/ferisc-harness/tests/ethernet.rs`).
- Computed jumps: the quadrature counter jumps through a 16-entry table
  with `mov pc, isr`, indexed by the previous and the new pin state. The
  frontend's `place(32)` puts the table at address 32, after set-up code
  on page 0 that the state machine runs into at every start.
- Timeouts as loops: long delays are `jmp x--` loops of `nop [31]` (the
  1-Wire reset pulse is 500 us at 1 MHz).
- Bounded waits: the PS/2 and NEC receivers run with `wait_timeout`. X is
  set to 31 before a `wait` for the next clock edge or burst, and `jmp !x`
  after it drops a frame that stopped half way, so the next frame is not
  read out of step. A wait that has no limit (the line idle between
  frames) is the same `wait` in a loop that repeats while X ends at 0.
