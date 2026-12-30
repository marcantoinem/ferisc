"""ferisc driver for the RP2350 of the Tiny Tapeout demo board (MicroPython).

    import ferisc, programs
    chip = ferisc.connect()                      # selects ferisc, clocks it at 60 MHz
    chip.load(0, programs.uart_tx)
    chip.setup(0, programs.uart_tx, 8 * 115_200, out=8, set=8, run=[ferisc.SET_PINS_1])
    chip.start(0)
    chip.put(0, b"hello")                        # on uo[0], one byte per word

The registers and the SPI protocol are in docs/host-interface.md, how to
install this file in docs/demo-board.md.
"""

import time
from array import array

import rp2
from machine import Pin

PROJECT = "tt_um_marcantoinem_ferisc"
CLOCK_HZ = 60_000_000
ID_VALUE = 0x4652000C
FIFO_DEPTH = 8

# Registers. Those of state machine n are at + n, or at + 4 * n for CLKDIV
# to PINCTRL.
CTRL = 0x20
FSTAT = 0x21
IRQ = 0x22
IRQ_FORCE = 0x23
PADOUT = 0x24
PADIN = 0x25
ID = 0x26
FDEBUG = 0x27
TXF = 0x28
RXF = 0x2C
CLKDIV = 0x30
EXECCTRL = 0x31
SHIFTCTRL = 0x32
PINCTRL = 0x33
PC = 0x40
EXEC = 0x44
CODECTRL = 0x48
IMEM_PAGE = 0x4C
HOST_CFG = 0x4D
TIME = 0x4E
CRCPOLY = 0x50

# Instructions that a host runs before starting a program (setup's `run`).
SET_PINS_0 = 0xE000
SET_PINS_1 = 0xE001
SET_PINDIRS_0 = 0xE080
SET_PINDIRS_1 = 0xE081


class FeriscError(Exception):
    pass


class Program:
    """A program and its state machine settings, on pins 0.

    programs.py holds these, written by the Rust frontend
    (`cargo run -p ferisc --example micropython`).
    """

    def __init__(self, words, origin, execctrl, shiftctrl, pinctrl, codectrl, crcpoly):
        self.words = words
        self.origin = origin
        self.execctrl = execctrl
        self.shiftctrl = shiftctrl
        self.pinctrl = pinctrl
        self.codectrl = codectrl
        self.crcpoly = crcpoly

    def wired(self, offsets):
        """The same program for other wiring: `offsets` maps the offsets from
        the IN base that its `wait pin` instructions name to the real ones
        (modulo 16)."""
        words = []
        for word in self.words:
            if word & 0xE060 == 0x2020 and word & 31 in offsets:
                word = word & ~31 | offsets[word & 31] % 16
            words.append(word)
        return Program(words, self.origin, self.execctrl, self.shiftctrl, self.pinctrl, self.codectrl, self.crcpoly)


def clock_divider(clk_hz, step_hz):
    """CLKDIV for one step at step_hz: whole cycles - 1, and 1/256 cycles."""
    period = (clk_hz * 256 + step_hz // 2) // step_hz
    whole = period >> 8
    if not 1 <= whole <= 65536:
        raise ValueError("no clock divider for {} Hz steps".format(step_hz))
    return (whole - 1) | (period & 255) << 16


# The SPI master, 4 cycles per SCK period. The RP2350's own SPI blocks do not
# reach these pins (SCK, CS and MOSI are ui[0..2], MISO is uo[7]), and
# machine.SoftSPI reads MISO after the rising edge of SCK, when ferisc already
# sends the next bit. Here MISO is read in the last cycle before the edge.
#
# Side-set: bit 0 is SCK, bit 1 is CS. A transaction is one word in the TX
# FIFO, the command byte, a bit that says write, and the number of data bits
# minus 1 (23 bits), then the words to write. SCK waits low when a FIFO is
# not ready.
@rp2.asm_pio(
    sideset_init=(rp2.PIO.OUT_LOW, rp2.PIO.OUT_HIGH),
    out_init=rp2.PIO.OUT_LOW,
    out_shiftdir=rp2.PIO.SHIFT_LEFT,
    in_shiftdir=rp2.PIO.SHIFT_LEFT,
    autopull=True,
    autopush=True,
    pull_thresh=32,
    push_thresh=32,
)
def _spi():
    wrap_target()
    # CS high for 9 cycles or more: over 4 system clocks at SCK = clk / 2.
    pull().side(0b10)[7]
    set(x, 7).side(0b10)
    label("command")
    out(pins, 1).side(0b00)[1]
    jmp(x_dec, "command").side(0b01)[1]
    out(x, 1).side(0b00)
    out(y, 23).side(0b00)
    jmp(not_x, "read").side(0b00)
    label("write")
    out(pins, 1).side(0b00)[1]
    jmp(y_dec, "write").side(0b01)[1]
    jmp("done").side(0b00)
    label("read")
    set(x, 7).side(0b00)
    label("dummy")
    nop().side(0b00)[1]
    jmp(x_dec, "dummy").side(0b01)[1]
    label("bit")
    nop().side(0b00)
    in_(pins, 1).side(0b00)
    jmp(y_dec, "bit").side(0b01)[1]
    label("done")
    nop().side(0b00)
    wrap()


class PioLink:
    """SPI transactions through a PIO state machine.

    `sck` is the GPIO of SCK; CS and MOSI are the next two. All pins must be
    GPIO 16 to 47 (one PIO block sees 32 GPIOs in a row).
    """

    def __init__(self, sck, miso, sck_hz, sm_id=8):
        pio = rp2.PIO(sm_id // 4)
        if pio.gpio_base() != Pin(16):
            pio.gpio_base(Pin(16))
        self.sm = rp2.StateMachine(
            sm_id,
            _spi,
            freq=4 * sck_hz,
            sideset_base=Pin(sck),
            out_base=Pin(sck + 2),
            in_base=Pin(miso),
        )
        self.sm.active(1)

    def write(self, addr, words):
        header = (0x80 | addr) << 24 | 1 << 23 | (32 * len(words) - 1)
        self.sm.put(array("I", [header] + list(words)))

    def read(self, addr, count):
        words = array("I", [0] * count)
        self.sm.put(addr << 24 | (32 * count - 1))
        self.sm.get(words)
        return words


class Ferisc:
    def __init__(self, link, clk_hz=CLOCK_HZ):
        self.link = link
        self.clk_hz = clk_hz

    # ---- registers

    def write(self, addr, *words):
        """Writes words from `addr` up (a FIFO address stays the same).

        Returns once the words are queued. Any read that follows waits for
        them to be sent.
        """
        self.link.write(addr, words)

    def read(self, addr):
        return self.link.read(addr, 1)[0]

    def read_burst(self, addr, count):
        return self.link.read(addr, count)

    def check_link(self, rounds=16):
        """Number of wrong bits after writing and reading back patterns.

        Uses the CRCPOLY registers, and puts their values back: use it to
        find out how fast SCK can go on a board.
        """
        saved = self.read_burst(CRCPOLY, 4)
        wrong = 0
        seed = 0x12345678
        for _ in range(rounds):
            sent = []
            for _ in range(4):
                seed = (seed * 1664525 + 1013904223) & 0xFFFFFFFF
                sent.append(seed)
            self.write(CRCPOLY, *sent)
            for a, b in zip(sent, self.read_burst(CRCPOLY, 4)):
                wrong += bin(a ^ b).count("1")
        self.write(CRCPOLY, *saved)
        return wrong

    # ---- the shared clock

    def now(self):
        """The clock the four state machines share: system clock cycles since
        reset, modulo 2^32 (16.7 ns each at 60 MHz)."""
        return self.read(TIME)

    def cycles(self, seconds):
        """`seconds` in cycles of the shared clock, to add to now()."""
        return round(seconds * self.clk_hz)

    def late(self, *sms):
        """The state machines among `sms` (all if none) whose last waits for a
        time completed a step or more after it, and clears their flags."""
        mask = _mask(sms or range(4))
        flags = self.read(FDEBUG) >> 4 & mask
        if flags:
            self.write(FDEBUG, flags << 4)
        return [sm for sm in range(4) if flags >> sm & 1]

    # ---- state machines

    def stop(self, *sms):
        """Stops state machines, clears their state and empties their FIFOs."""
        mask = _mask(sms)
        self.write(CTRL, self.read(CTRL) & ~mask & 15 | mask << 4)

    def start(self, *sms):
        """Starts state machines, all in the same clock cycle."""
        self.write(CTRL, self.read(CTRL) & 15 | _mask(sms))

    def load(self, sm, program):
        """Stops `sm` and writes the program to its memory, then checks it."""
        self.stop(sm)
        address = program.origin
        words = program.words
        while words:
            offset = address % 32
            chunk = words[: 32 - offset]
            self.write(IMEM_PAGE, 1 << (4 + sm) | address // 32)
            self.write(offset, *chunk)
            if list(self.read_burst(offset, len(chunk))) != list(chunk):
                raise FeriscError("program memory reads back wrong: SCK too fast?")
            address += len(chunk)
            words = words[len(chunk) :]
        self.write(IMEM_PAGE, 0xF0)

    def setup(self, sm, program, step_hz, out=0, set=0, side=0, in_=0, jmp=0, run=()):
        """Stops `sm` and writes its registers for `program`.

        `out`, `set`, `side`, `in_` and `jmp` are the first GPIO of each pin
        group (0 to 7 is uio[n], 8 to 14 is uo[n - 8] as an output, 8 to 12
        is ui[n - 5] as an input). `step_hz` is the rate of the program's
        steps. `run` lists instructions to run once, for the idle level of
        the pins.
        """
        if program.execctrl >> 20 & 1:
            jmp = 0  # the program tests an IRQ flag, already in execctrl
        divider = clock_divider(self.clk_hz, step_hz)
        self.stop(sm)
        # At full speed for `run`, so that each instruction is done before
        # the next one arrives.
        self.write(
            CLKDIV + 4 * sm,
            0,
            program.execctrl | jmp << 16,
            program.shiftctrl,
            program.pinctrl | out | set << 9 | side << 16 | in_ << 24,
        )
        self.write(CODECTRL + sm, program.codectrl)
        self.write(CRCPOLY + sm, program.crcpoly)
        for instruction in run:
            self.exec(sm, instruction)
        self.write(CLKDIV + 4 * sm, divider)

    def exec(self, sm, instruction):
        """Runs one instruction on `sm`, even when it is stopped."""
        self.write(EXEC + sm, instruction)

    # ---- data

    def put(self, sm, data, timeout_ms=1000):
        """Sends words (an int, or any sequence such as bytes) to `sm`.

        Waits while the TX FIFO is full, `timeout_ms` at most for each word.
        """
        if isinstance(data, int):
            data = [data]
        sent = 0
        start = time.ticks_ms()
        while sent < len(data):
            flags = self.read(FSTAT)
            if flags >> (24 + sm) & 1:
                burst = FIFO_DEPTH
            elif not flags >> (16 + sm) & 1:
                burst = 1
            else:
                _check_timeout(start, timeout_ms, "TX FIFO full", sm)
                continue
            self.write(TXF + sm, *data[sent : sent + burst])
            sent += burst
            start = time.ticks_ms()

    def get(self, sm, count, timeout_ms=1000):
        """Receives `count` words from `sm`, as a list.

        Waits while the RX FIFO is empty, `timeout_ms` at most for each word.
        """
        words = []
        start = time.ticks_ms()
        while len(words) < count:
            flags = self.read(FSTAT)
            if flags >> sm & 1:
                burst = min(FIFO_DEPTH, count - len(words))
            elif not flags >> (8 + sm) & 1:
                burst = 1
            else:
                _check_timeout(start, timeout_ms, "RX FIFO empty", sm)
                continue
            words.extend(self.read_burst(RXF + sm, burst))
            start = time.ticks_ms()
        return words


def _mask(sms):
    mask = 0
    for sm in sms:
        mask |= 1 << sm
    return mask


def _check_timeout(start, timeout_ms, what, sm):
    if time.ticks_diff(time.ticks_ms(), start) > timeout_ms:
        raise FeriscError("timeout: {} on state machine {}".format(what, sm))


def connect(sck_hz=10_000_000, clk_hz=CLOCK_HZ):
    """Selects ferisc on the demo board, clocks and resets it, checks its ID.

    The Tiny Tapeout SDK keeps the other pins: `tt.uio_in`, `tt.ui_in[3]` to
    `[7]` and `tt.uo_out` work as usual. Changing `tt.mode` afterwards takes
    the SPI pins away: call connect() again. The first three DIP switches of
    the inputs must be off.
    """
    from ttboard.demoboard import DemoBoard
    from ttboard.mode import RPMode
    from ttboard.pins.gpio_map import GPIOMap

    if 2 * sck_hz > clk_hz:
        raise ValueError("SCK must be at most half the clock of ferisc")
    tt = DemoBoard.get()
    if not tt.shuttle.has(PROJECT):
        raise FeriscError("no {} on this chip".format(PROJECT))
    if tt.mode != RPMode.ASIC_RP_CONTROL:
        tt.mode = RPMode.ASIC_RP_CONTROL
    tt.shuttle.get(PROJECT).enable()
    # Before the link: the SDK may change the RP2350's own clock here, from
    # which the PIO divides SCK.
    if tt.auto_clocking_freq != clk_hz:
        tt.clock_project_PWM(clk_hz)
    link = PioLink(GPIOMap.UI_IN0, GPIOMap.UO_OUT7, sck_hz)
    tt.reset_project(True)
    time.sleep_ms(1)
    tt.reset_project(False)
    time.sleep_ms(1)
    chip = Ferisc(link, clk_hz)
    found = chip.read(ID)
    if found != ID_VALUE:
        raise FeriscError("ID reads 0x{:08X}, expected 0x{:08X}".format(found, ID_VALUE))
    return chip
