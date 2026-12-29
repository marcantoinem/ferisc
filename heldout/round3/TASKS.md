# Round 3 task sheets

## What every hand-in is

One Rust file per task, `handin/src/<name>.rs` in your folder, built by
`cargo build` from the folder's root. It holds a `#[program]` of your own
with a `timing(..)` contract (see `docs/frontend.md`), and these items:

```rust
use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
pub const CLKDIV: u32 = 0;
/// The pin bases of the state machine.
pub fn pins() -> Pins { /* ... */ }
/// The program, built.
pub fn program() -> Program { /* ... */ }
/// Instructions the host runs on the state machine with EXEC, in order,
/// after configuring it and before enabling it (`instr!(...)`); may be empty.
pub fn init() -> Vec<u16> { /* ... */ }
// ...and the host functions the task names.
```

The library's programs in `crates/ferisc/src/programs/` may be read as
examples; they may not be called or copied whole. Your program must be your
own.

## How it is run

- The chip runs at 60 MHz. Your program is loaded alone on state machine 0;
  the other three state machines are off. The host configures state machine
  0 with your program's settings (`Program::registers`) and your `pins()`,
  runs `init()` through `EXEC` (at full speed), writes your `CLKDIV`, then
  enables it.
- The host then queues the words your host functions build into TX FIFO 0,
  each as soon as the FIFO has room, and reads RX FIFO 0 whenever it holds
  something. The host talks to the chip over SPI: each access takes a few
  hundred system clocks, so the host can never answer within a bit time.
- GPIOs: as in `docs/host-interface.md` and `docs/architecture.md`. GPIO 0
  to 7 are bidirectional (an open-drain line is a GPIO whose direction you
  set, with its output value left at 0, and a pull-up on the board); GPIO 8
  and up are outputs `uo_out` and inputs `ui_in` (output n and input n are
  two different pads). The task sheet names the pins; anything not named is
  not yours.
- Times are at the pins. Nominal values are what to aim for; the ranges are
  what the other side accepts.
- The judge records the pins and checks them with a decoder or a device
  model that answers on the pins, and checks what your host functions get
  back. It was written before you started; you will not see it.


## The tasks

Host functions are plain Rust functions in the same file; the judge calls
them with the arguments shown and queues the words they return, in order.
"RX word" means one word the program pushes into RX FIFO 0.

### ieee488: IEEE-488 (GPIB) talker

Pins: DIO1 to DIO8 on GPIO 0 to 7, driven by the chip (outputs); DAV on
output GPIO 8, EOI on output GPIO 9; NRFD on input GPIO 8, NDAC on input
GPIO 9. All signals are active low: a 1 on DIO is a low level, DAV, EOI,
NRFD and NDAC are asserted when low. DIO and EOI are not asserted, and DAV is
high, while the program has no byte to send.

Host word: bits 7:0 the byte, bit 8 = 1 if EOI goes with this byte.

For each byte (three-wire handshake):
- Wait until NRFD is high (all listeners ready) and NDAC is low (the
  previous byte is no longer being accepted).
- Put the byte on DIO and EOI as asked; at least 2 us later take DAV low.
- Wait until NDAC goes high (accepted), then take DAV high.
- DIO and EOI stay valid until DAV is high, and may change only after that.
- The listener may take any time (from 0 to milliseconds) for each step.

No RX words.

### kansas_city: Kansas City standard cassette, 300 baud

Pin: the tone on output GPIO 8, a square wave.

- A 0 bit is 4 cycles of 1200 Hz (each half 416.67 us), a 1 bit is 8 cycles of
  2400 Hz (each half 208.33 us); every half within 1 %. Bits follow each
  other with no gap and no partial cycle.
- A byte: a start bit 0, the 8 data bits least significant first, two stop
  bits 1.
- Host word: the byte to send, in bits 7:0.
- From the start, and whenever no word is waiting, send 1 bits (mark tone);
  never stop the tone. A byte may wait up to 12 bit times for its turn.

No RX words.

### c64_tape: Commodore 64 tape encoding

Pin: the cassette write line on output GPIO 8.

- A pulse is the line low for half its length, then high for the other
  half. Lengths: short S 352 us, medium M 512 us, long L 672 us, each within
  2 %. The reader times one falling edge to the next.
- Bit 0 = S then M; bit 1 = M then S. A byte = L then M (byte marker), the 8
  data bits least significant first, then a parity bit: 1 XOR all 8 data
  bits. End-of-data marker = L then S. Leader = a run of S pulses.
- Host function `block(data: &[u8]) -> Vec<u32>`: the words that write one
  block: a leader of at least 64 S pulses, the countdown bytes 0x89, 0x88,
  ... 0x81, the data bytes, a checksum byte (XOR of the data bytes), and the
  end-of-data marker. The word format is yours.
- While no word is waiting, write nothing (line high).

No RX words.

### adb: Apple Desktop Bus host

Pin: the ADB line on GPIO 0, open drain with a pull-up.

- Bit cell 100 us (97 to 103): a 0 is low for 65 us then high for 35 us, a 1
  is low for 35 us then high for 65 us (each within 3 us).
- A command: Attention (low 800 us, 780 to 820), Sync (high 65 us, 60 to
  70), the command byte most significant bit first, a stop bit 0.
  Command byte = address (4 bits) << 4 | command << 2 | register:
  Talk = 0b11, Listen = 0b10.
- After a Talk, a device may answer: its start bit (a 1) begins 160 to
  240 us after the end of the low part of the host's stop bit; then 16 data
  bits most significant first, then a stop bit 0, in the cells above (device
  cells may be anywhere from 90 to 110 us, lows 30 to 70 us). If nothing goes
  low within 300 us after the stop bit, no device answered.
- After a Listen, the host itself sends, 200 us (160 to 240) after the end of
  the low part of its stop bit: a start bit 1, 16 data bits most significant
  first, a stop bit 0.
- Leave the line high at least 400 us between transactions.
- Host functions: `talk(command: u8) -> Vec<u32>` and `listen(command: u8,
  data: u16) -> Vec<u32>`, the words of one transaction; `answer(rx: &[u32])
  -> Option<u16>`, from the RX words of a Talk, the device's 16 bits or
  `None` if no device answered. Word formats are yours. The judge reads all
  the RX words of a transaction before it pushes the next one (a Listen may
  push RX words; they are ignored).

### updi: Microchip UPDI programmer

Pin: UPDI on GPIO 0, open drain with a pull-up.

- UART frames, 8E2: a start bit 0, 8 data bits least significant first, an
  even parity bit, two stop bits 1. 100 kbit/s, every bit 10 us within 1.5 %.
- BREAK: the line low for 1 ms (0.9 to 1.5), then high for at least 20 us.
- Host functions: `command(break_first: bool, bytes: &[u8], receive: usize)
  -> Vec<u32>`, the words that send a BREAK if asked, then `bytes`, then
  receive `receive` bytes (0 to 4) from the device;
  and `received(rx: &[u32]) -> Vec<Option<u8>>`, the received bytes of that
  command from its RX words, `None` for a byte whose parity bit or a stop bit
  was wrong. Word formats are yours. The judge reads all the RX words of a
  command before it pushes the next one.
- The device starts each byte 2 to 128 bit times after the end of your last
  stop bit or of its previous byte (it may send immediately after the 2
  bits). Do not drive the line from the end of your last stop bit until the
  device's last byte is over.

### rgb_led_spi: WS2801 LED strip

Pins: DATA on output GPIO 8, CLK on output GPIO 9 (low when idle).

- Per LED, 24 bits: red, green, blue, each most significant bit first. DATA
  changes while CLK is low; the LED samples it on the rising edge of CLK.
  CLK between 400 kHz and 2 MHz, every half at least 250 ns.
- A frame is the LEDs of the strip in order; after the last bit of a frame,
  CLK stays low for at least 500 us (latch) before the next frame starts.
- Host word: bits 23:0 0xRRGGBB for the next LED, bit 24 = 1 if it is the
  last LED of the frame.

No RX words.

### lanc: Sony LANC controller

Pin: the LANC line on GPIO 0, open drain with a pull-up.

- The camera paces the bus. A frame is 8 bytes; each byte starts with a start
  bit that the camera drives low for 104 us (100 to 108), followed by 8 data
  bits of 104 us each, least significant first, then the line is left high
  until the next byte's start bit (the camera leaves 200 to 400 us between
  bytes). After byte 7 the line stays high for at least 5 ms: the next start
  bit begins a new frame.
- Data bits are inverted: a low level is a 1. Bytes 0 and 1 are written by
  the controller (you): during their data bits, pull the line low for each 1
  bit, from no later than 10 us after the bit starts to no earlier than 10 us
  before it ends; never pull it low at any other time. Bytes 2 to 7 are
  written by the camera.
- Host word: bits 7:0 byte 0, bits 15:8 byte 1, a command to write in the
  next whole frame (the first frame whose start bit comes after you took the
  word). In frames without a command, write nothing.
- RX word after each frame in which you wrote a command: bytes 4, 5, 6, 7 of
  that frame, byte 4 in bits 7:0.

### centronics: IEEE 1284 compatibility mode host

Pins: D0 to D7 on GPIO 0 to 7 (outputs), nStrobe on output GPIO 8 (high when
idle); Busy on input GPIO 8, nAck on input GPIO 9.

- Host word: one byte (bits 7:0).
- Start a byte only while Busy is low and nAck is high, and not before the
  previous byte was acknowledged (nAck pulsed low).
- Data valid at least 1 us before nStrobe falls and until at least 1 us after
  it rises; nStrobe low for 1 to 5 us.
- The printer raises Busy up to 500 ns after nStrobe falls, keeps it high as
  long as it needs, and pulses nAck low for about 5 us around the end of
  Busy.

No RX words.

### seven_segment: multiplexed 4-digit display

Pins: segments a, b, c, d, e, f, g, dp on GPIO 0 to 7 (outputs, 1 = lit);
digit selects 0 to 3 on outputs GPIO 8 to 11 (1 = digit on).

- Host word: 4 segment bytes, byte k (bits 8k+7:8k) for digit k, bit 0 =
  segment a ... bit 7 = dp.
- Show digits 0, 1, 2, 3, 0, 1, ... in turn, forever: for each, put its
  segments out, then turn its select on for 1 ms (0.95 to 1.05), then off.
  At most one select is on at any time, the segments do not change while a
  select is on, and all selects stay off for at least 10 us (at most 50 us)
  between two digits.
- Before the first word, keep every select off. After a word arrives, show it
  from the next digit 0 on, until another word arrives.

No RX words.

### mfm: MFM floppy write data

Pin: write data on output GPIO 8, low when idle.

- 500 kbit/s double density: each data bit is two 1 us cells, a clock cell
  then a data cell. The data cell is the data bit; the clock cell is 1 only if
  the previous data bit and this one are both 0.
- Every cell that is 1 is a pulse: the line high for 250 ns (200 to 400) from
  the start of the cell. Cells follow each other on a 1 us grid (each pulse
  within 50 ns of its place) with no gap once writing has started.
- Host word: bits 7:0 a byte, most significant bit first; or bit 8 = 1: the
  sync mark A1 written with a missing clock, the 16 cells 0x4489.
- Once the first word is written, if no word is waiting when a byte ends,
  write the byte 0x4E (gap filler) and go on.

No RX words.

### hdq: TI HDQ battery gauge host

Pin: HDQ on GPIO 0, open drain with a pull-up.

- Break: low for 190 to 400 us, then high for 40 to 100 us.
- Command: 7 address bits least significant first, then the R/W bit (1 =
  write). A bit starts with a falling edge every 190 to 300 us: low for 32 to
  50 us is a 1, low for 86 to 145 us is a 0.
- Read: the gauge starts its answer 190 to 950 us after the falling edge of
  the R/W bit: 8 bits, least significant first, 190 to 250 us apart, low for
  32 to 50 us for a 1 and 80 to 145 us for a 0. RX word: the byte.
- Write: after the command, 8 data bits least significant first, in the same
  bit form as the command. No RX word.
- Leave the line high at least 250 us before the next break.
- Host word: bits 6:0 the address, bit 7 = 1 for a write, bits 15:8 the data
  of a write. Every command starts with a break.

### arm_tpiu: ARM TPIU formatted trace over SWO

Pin: SWO on output GPIO 8, UART 8N1, 1 Mbit/s (1 us bits, within 1 %), high
when idle.

- TPIU formatter frames, 16 bytes each, as in the ARM CoreSight TPIU
  specification (ID changes, the auxiliary byte with the low data bits).
- Host function `frames(data: &[(u8, u8)]) -> Vec<u32>`: the words that send
  the trace bytes `data`, each a (trace source ID 1 to 0x6F, byte) pair, in
  formatted frames. The format of the words is yours.
- At start, and whenever no word is waiting between frames, send full
  synchronisation packets (0xFF 0xFF 0xFF 0x7F); a frame starts only after at
  least one sync packet. Frames are never broken by sync packets.
- Once the first byte is sent, the line is never idle for more than 5 us
  between two bytes (trace tools start a frame over after a pause).

No RX words.

### cjtag: IEEE 1149.7 compact JTAG, OScan1 probe

Pins: TCKC on output GPIO 8, TMSC on GPIO 0 (open drain with a pull-up;
the target drives it during TDO bits).

- TCKC: every half period at least 500 ns.
- Escape: with TCKC high, toggle TMSC 6 times (edges at least 200 ns apart),
  then take TCKC low. Activation that follows: 12 TCKC cycles carrying, on
  TMSC (driven by you, changed while TCKC is low, sampled by the target on the
  rising edge of TCKC), the bits 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0 in this
  order (OAC, EC, CP). From the next TCKC cycle on, the target is in OScan1.
- OScan1: each JTAG cycle takes three TCKC cycles: nTDI (TMSC = the inverse
  of TDI, driven by you), TMS (driven by you), TDO (driven by the target:
  release TMSC from the falling edge that starts this TCKC cycle until the
  falling edge that ends it; sample it on its rising edge).
- Host functions: `activate() -> Vec<u32>` (escape and activation),
  `scan(pairs: &[(bool, bool)]) -> Vec<u32>` (one JTAG cycle per (TMS, TDI)
  pair, up to 64 pairs), and `tdo(rx: &[u32], n: usize) -> Vec<bool>` (the n
  TDO bits of a scan of n pairs, from the RX words it pushed, in order).
  Word formats are yours. The judge pushes `activate()` once, then several
  scans, reading the RX words of each scan before the next.

### adns5020: Avago ADNS-5020 serial port host

Pins: SCLK on output GPIO 8 (high when idle), NCS on output GPIO 9 (low
selects the sensor), SDIO on GPIO 0 (open drain with a pull-up).

- Bytes most significant bit first; the sender changes SDIO after a falling
  edge of SCLK, the receiver samples on the rising edge. SCLK at most 1 MHz
  (every half at least 500 ns).
- Write: address byte with bit 7 = 1, then the data byte.
- Read: address byte with bit 7 = 0; release SDIO after the last address bit;
  wait at least 4 us after the last rising edge of the address before the
  first falling edge of the data byte, which the sensor then drives.
- After a write, wait at least 30 us before the next command; after a read,
  at least 1 us. Take NCS low before the first command and keep it low.
- Host word: bit 15 = 1 for a write, bits 14:8 the address, bits 7:0 the data
  of a write. RX word for each read: the byte.

### j1850_pwm: SAE J1850 PWM transmitter

Pins: BUS+ on output GPIO 8 (high = active), BUS- on output GPIO 9 (low =
active); they always switch together.

- Bit time 24 us (23 to 25), measured from the start of one active phase to
  the next. A 1: active for 8 us (7 to 9). A 0: active for 16 us (15 to 17).
- Start of frame: active for 32 us (31 to 33), bit time 48 us (47 to 49).
- Bytes most significant bit first. A frame: SOF, the bytes, a CRC byte,
  then passive for at least 72 us before the next SOF.
- CRC: CRC-8, polynomial 0x1D, initial value 0xFF, final value inverted,
  over all the bytes of the frame, most significant bit first.
- Host function `frame(bytes: &[u8]) -> Vec<u32>`: the words of one frame
  (CRC added). The word format is yours.

No RX words.

### sht1x: Sensirion SHT1x measurement host

Pins: SCK on output GPIO 8, DATA on GPIO 0 (open drain with a pull-up).

- SCK every half at least 1 us. DATA changes only while SCK is low, except
  for the transmission start, and is sampled on the rising edge of SCK.
- Transmission start: DATA low while SCK is high, SCK low, SCK high, DATA
  high while SCK is high, SCK low.
- Then the command byte, most significant bit first; on the 9th clock the
  sensor pulls DATA low (ACK). Release DATA from the falling edge after the
  8th bit.
- Measurement: the sensor pulls DATA low when it is done, from 1 ms to 320
  ms later. Then read three bytes (MSB, LSB, CRC) most significant bit
  first; after the MSB and the LSB pull DATA low on the 9th clock (ACK);
  after the CRC leave it high (no ACK). Leave SCK low at the end.
- Host word: the command byte. RX word: MSB << 16 | LSB << 8 | CRC.

### sle44xx: SLE 4442 memory card reader

Pins: RST on output GPIO 8, CLK on output GPIO 9, I/O on GPIO 0 (open drain
with a pull-up). CLK every half at least 10 us.

- Answer to reset: RST high, a CLK pulse while RST is high, RST low; the card
  then puts out the 32 ATR bits on I/O, least significant first: the first
  bit right after RST falls, each next one after a falling edge of CLK; read
  each bit while CLK is high. 32 CLK pulses in all after RST falls.
- Command: start (I/O falls while CLK is high), 24 bits (control, address,
  data, each least significant first; I/O changes while CLK is low), stop
  (I/O rises while CLK is high).
- Read main memory (control 0x30): the card then puts out the bytes from the
  address to 255, least significant bit first, one bit per CLK pulse as in the
  ATR (the first bit after the first falling edge of CLK after the stop),
  then one more CLK pulse ends it.
- Read protection memory (control 0x34): the same, 32 bits.
- Host functions: `atr() -> Vec<u32>`, `read_main(address: u8) ->
  Vec<u32>`, `read_protection() -> Vec<u32>`, and `bytes(rx: &[u32]) ->
  Vec<u8>` (the bytes read by one of these, from its RX words, in order:
  4 for the ATR and the protection memory, 256 - address for the main
  memory). Word formats are yours.

### unio: Microchip UNI/O EEPROM read

Pin: SCIO on GPIO 0, open drain with a pull-up.

- Bit period 20 us (19 to 21), Manchester: a 0 falls in the middle of the bit,
  a 1 rises in the middle (the line may change at the start of a bit to set
  this up).
- Standby pulse: high for at least 600 us. Start header: low for 5 to 10 us,
  then the byte 0x55, then MAK = 1, then NoSAK (nobody drives the bit).
- Every byte: 8 bits, most significant first, then the master's MAK bit (1 =
  more to come, 0 = last byte), then the slave's SAK bit (the slave sends a
  1; release the line for it and check it).
- Read: standby pulse, start header, device address 0xA0, command 0x03,
  address high byte, address low byte, then the data bytes, which the slave
  sends (release the line for their 8 bits) and you acknowledge: MAK = 1
  after each but the last, MAK = 0 after the last.
- Host functions: `read(address: u16, count: u8) -> Vec<u32>`, the words of
  one read of `count` bytes (1 to 16) from `address`; and `bytes(rx: &[u32])
  -> Option<Vec<u8>>`, the bytes of that read from its RX words, or `None` if
  any SAK of the transaction was missing. Word formats are yours; the judge
  gives `bytes` all the RX words of one read once it is over.
