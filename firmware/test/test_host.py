"""The MicroPython host (firmware/) against the RTL of the chip.

The files the demo board runs are imported unchanged. Around them: a stand-in
for the Tiny Tapeout SDK (FakeBoard), MicroPython's own PIO assembler (rp2.py)
and a PIO that runs its output cycle by cycle on the chip's pads (_rp2.py).
"""

import sys
import time
from types import ModuleType, SimpleNamespace

import cocotb
from cocotb.clock import Clock
from cocotb.simtime import get_sim_time
from cocotb.task import bridge, resume
from cocotb.triggers import RisingEdge, FallingEdge, Timer

import _rp2


@resume
async def sleep_ms(ms):
    # 1 ms of the board is 10 us here.
    await Timer(10 * ms, "us")


@resume
async def ticks_ms():
    return int(get_sim_time("ms"))


time.sleep_ms = sleep_ms
time.ticks_ms = ticks_ms
time.ticks_diff = lambda a, b: a - b


class FakeBoard:
    """What connect() uses of ttboard.demoboard.DemoBoard."""

    def __init__(self, dut):
        self.dut = dut
        self.mode = 0
        self.auto_clocking_freq = 0
        self.enabled = False
        self.shuttle = SimpleNamespace(
            has=lambda name: name == "tt_um_marcantoinem_ferisc",
            get=lambda name: SimpleNamespace(enable=self.enable),
        )

    def enable(self):
        self.enabled = True

    def clock_project_PWM(self, hz):
        assert self.enabled
        self.auto_clocking_freq = hz

        @resume
        async def start():
            period = round(1e12 / hz / 2) * 2
            cocotb.start_soon(Clock(self.dut.clk, period, unit="ps").start())

        start()

    def reset_project(self, on):
        @resume
        async def drive():
            self.dut.rst_n.value = 0 if on else 1

        drive()


def board_modules(dut):
    """Fresh ttboard modules and wires for one test."""
    fake = FakeBoard(dut)
    for name, content in {
        "ttboard": {},
        "ttboard.demoboard": {"DemoBoard": SimpleNamespace(get=lambda: fake)},
        "ttboard.mode": {"RPMode": SimpleNamespace(ASIC_RP_CONTROL=1)},
        "ttboard.pins": {},
        "ttboard.pins.gpio_map": {"GPIOMap": SimpleNamespace(UI_IN0=17, UO_OUT7=40)},
    }.items():
        module = ModuleType(name)
        module.__dict__.update(content)
        sys.modules[name] = module
    _rp2.board = _rp2.Board(dut)
    return fake


async def uart_receiver(line, baud, received):
    bit = round(1e12 / baud)
    while True:
        await FallingEdge(line)
        await Timer(bit * 3 // 2, "ps")
        byte = 0
        for i in range(8):
            byte |= int(line.value) << i
            await Timer(bit, "ps")
        assert int(line.value) == 1, "stop bit"
        received.append(byte)


@cocotb.test()
async def demo_passes(dut):
    """demo.main() as typed on the board, and the text it sends on uo[0]."""
    import demo

    board_modules(dut)
    received = []

    # uo[0] is low from reset until the transmitter sets its idle level.
    async def listen():
        await RisingEdge(dut.uart)
        await uart_receiver(dut.uart, demo.BAUD, received)

    cocotb.start_soon(listen())
    assert await bridge(demo.main)()
    await Timer(round(11e6 * len(demo.TEXT) / demo.BAUD), "us")
    assert bytes(received) == demo.TEXT


@cocotb.test()
async def sck_speeds(dut):
    """The link at several SCK speeds, up to where the round trip fails."""
    import ferisc

    @bridge
    def wrong_bits(sck_hz):
        try:
            return ferisc.connect(sck_hz=sck_hz).check_link(4)
        except ferisc.FeriscError as error:
            assert "ID reads" in str(error)
            return None

    results = {}
    for mhz in (1, 7, 10, 15, 30):
        board_modules(dut)
        results[mhz] = await wrong_bits(mhz * 1_000_000)
        # Let go of the pads before the next link.
        for task in _rp2.running:
            task.cancel()
        _rp2.running.clear()
    dut._log.info(f"wrong bits by SCK in MHz: {results}")
    assert all(results[mhz] == 0 for mhz in (1, 7, 10, 15))
    # At 30 MHz, 8.3 ns are left for the way out and back, which takes 20 here:
    # the link must fail, or the model would not see a host that samples too early.
    assert results[30] != 0


@cocotb.test()
async def fifos_and_errors(dut):
    """More words than the FIFOs hold, timeouts, and a long program."""
    import ferisc
    import programs

    board_modules(dut)

    @bridge
    def run():
        chip = ferisc.connect()
        # pull / mov isr, osr / push: an echo, through both FIFOs.
        echo = ferisc.Program((0x80A0, 0xA0C7, 0x8020), 0, 0x200, 0xC, 0, 0, 0)
        chip.load(3, echo)
        chip.setup(3, echo, 1_000_000)
        for value in range(8):
            chip.put(3, value)
        try:
            chip.put(3, 8, timeout_ms=0)
            raise AssertionError("no timeout on a full FIFO")
        except ferisc.FeriscError:
            pass
        assert chip.read(ferisc.FSTAT) >> 19 & 1, "TX FIFO full"
        chip.start(3)
        assert chip.get(3, 8) == list(range(8))
        try:
            chip.get(3, 1, timeout_ms=0)
            raise AssertionError("no timeout on an empty FIFO")
        except ferisc.FeriscError:
            pass
        words = [0xDEAD0000 + i for i in range(14)]
        chip.put(3, words)
        assert chip.get(3, len(words)) == words
        assert chip.read(ferisc.FDEBUG) & 0x000F000F == 0, "a word was lost"
        # Over a page of program memory.
        long = programs.quadrature_counter
        assert len(long.words) > 32
        chip.load(2, long)
        assert chip.read(ferisc.IMEM_PAGE) == 0xF0
        # The program of state machine 3 is untouched.
        chip.write(ferisc.IMEM_PAGE, 0x80)
        assert tuple(chip.read_burst(0, 3)) == echo.words

    await run()


@cocotb.test()
async def spare_copy(dut):
    """spare.Pair without a feeder, and what it refuses."""
    import ferisc
    import programs
    import spare

    board_modules(dut)
    received = []

    async def listen():
        await RisingEdge(dut.uart)
        await uart_receiver(dut.uart, 1_000_000, received)

    cocotb.start_soon(listen())

    @bridge
    def run():
        chip = ferisc.connect()
        pair = spare.Pair(chip, 1, 2)
        pair.load(programs.uart_tx, 8_000_000, out=8, set=8, run=[ferisc.SET_PINS_1])
        pair.start()
        pair.put(b"first message")
        pair.retire(1)
        pair.rejoin()
        assert pair.in_step()
        pair.put(b"again")
        pair.retire(2)
        try:
            pair.retire(1)
            raise AssertionError("the last copy was stopped")
        except ValueError:
            pass
        pair.wait_idle()

    await run()
    assert bytes(received) == b"first messageagain"


@cocotb.test()
async def shared_clock(dut):
    """demo.clock: pulses at set times, stamped to the cycle; a gap too short
    for the program is flagged late."""
    import ferisc
    import demo

    board_modules(dut)

    @bridge
    def run():
        chip = ferisc.connect()
        assert demo.clock(chip, gaps=(7, 60, 6_000, 100)) == ([7, 60, 6_000, 100], False)
        measured, late = demo.clock(chip, gaps=(60, 2, 60))
        assert late and measured[0] == 60 and measured[1] > 2, measured

    await run()
