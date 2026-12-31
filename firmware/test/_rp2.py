"""The RP2350 side of test_host.py: a PIO block, as MicroPython's rp2 shows it.

StateMachine runs the machine code of a PIO program on the pads of the
simulated chip, with the timing of the RP2350 at SYS_HZ: outputs change after
the instruction, inputs are seen two system clocks late (input synchroniser),
and MISO_DELAY_PS stands for the pads and the multiplexer of Tiny Tapeout on
the way out and back. Only what firmware/ferisc.py uses is there; anything else
raises.
"""

from collections import deque

import cocotb
from cocotb.simtime import get_sim_time
from cocotb.task import resume
from cocotb.triggers import Event, Timer, ValueChange

from machine import Pin

SYS_HZ = 120_000_000
MISO_DELAY_PS = 20_000

M32 = 0xFFFFFFFF


class Board:
    """The wires between the RP2350 and the chip, set up by the test."""

    def __init__(self, dut):
        self.dut = dut
        self.ui_in = 0
        self.max_sck_hz = 0
        # (time from which the PIO sees it, uo_out)
        self.uo_out = deque([(0, 0)])
        cocotb.start_soon(self._watch())

    async def _watch(self):
        late = MISO_DELAY_PS + 2 * round(1e12 / SYS_HZ)
        while True:
            await ValueChange(self.dut.uo_out)
            value = self.dut.uo_out.value
            value = int(value) if value.is_resolvable else 0
            self.uo_out.append((get_sim_time("ps") + late, value))

    # GPIO numbers of the demo board (ttboard/pins/gpio_map_dbv3.py).
    def drive(self, gpio, level):
        bit = 1 << (gpio - Pin.UI_IN0)
        assert bit in (1, 2, 4), f"GPIO {gpio} is not a pin of the SPI link"
        self.ui_in = self.ui_in & ~bit | (bit if level else 0)

    def update(self):
        self.dut.ui_in.value = self.ui_in

    def sample(self, gpio):
        now = get_sim_time("ps")
        while len(self.uo_out) > 1 and self.uo_out[1][0] <= now:
            self.uo_out.popleft()
        return self.uo_out[0][1] >> (gpio - Pin.UO_OUT0) & 1


board = None
# The state machines, for a test that starts a second link.
running = []


class PIO:
    IN_LOW, IN_HIGH, OUT_LOW, OUT_HIGH = 0, 1, 2, 3
    SHIFT_LEFT, SHIFT_RIGHT = 0, 1
    JOIN_NONE, JOIN_TX, JOIN_RX = 0, 1, 2
    _bases = {}

    def __init__(self, block):
        assert block in (0, 1, 2)
        self.block = block

    def gpio_base(self, base=None):
        if base is not None:
            assert base.id in (0, 16)
            self._bases[self.block] = base
        return self._bases.get(self.block, Pin(0))


class StateMachine:
    def __init__(self, sm_id, program, freq, sideset_base, out_base, in_base):
        words, _, _, _, execctrl, shiftctrl, out_init, _, side_init, _ = program
        window = PIO(sm_id // 4).gpio_base().id
        for pin in (sideset_base, out_base, in_base):
            assert window <= pin.id < window + 32, "pin outside of the PIO's window"
        # Shift left, autopush and autopull at 32 bits, no FIFO join, side-set
        # on every instruction.
        assert shiftctrl == 0b11 << 16 and not execctrl >> 29
        self.words = list(words)
        self.wrap_bottom = execctrl >> 7 & 31
        self.wrap_top = execctrl >> 12 & 31
        self.side, self.out, self.miso = sideset_base.id, out_base.id, in_base.id
        self.side_count = len(side_init)
        # As in rp2_pio.c: the divider is truncated to 1/256.
        divider = SYS_HZ * 256 // freq
        assert divider >= 256, "freq out of range"
        self.cycle_ps = divider / 256 * 1e12 / SYS_HZ
        self.tx, self.rx = deque(), deque()
        self.changed = Event()
        for i, init in enumerate(side_init):
            board.drive(self.side + i, init == PIO.OUT_HIGH)
        board.drive(self.out, out_init == PIO.OUT_HIGH)

    def active(self, on):
        assert on

        @resume
        async def start():
            board.update()
            running.append(cocotb.start_soon(self._run()))

        start()

    @resume
    async def _put(self, words):
        for word in words:
            while len(self.tx) >= 4:
                await Timer(100, "ns")
            self.tx.append(word)
            self.changed.set()

    def put(self, value):
        self._put([value & M32] if isinstance(value, int) else list(value))

    @resume
    async def _get(self, count):
        words = []
        while len(words) < count:
            while not self.rx:
                await Timer(100, "ns")
            words.append(self.rx.popleft())
            self.changed.set()
        return words

    def get(self, buffer):
        buffer[:] = type(buffer)("I", self._get(len(buffer)))

    async def _run(self):
        pc = x = y = isr = isr_count = osr = 0
        osr_count = 32
        start, cycles = get_sim_time("ps"), 0
        while True:
            word = self.words[pc]
            op, arg, low = word >> 13, word >> 5 & 7, word & 31
            side = word >> (13 - self.side_count) & ((1 << self.side_count) - 1)
            delay = word >> 8 & ((1 << (5 - self.side_count)) - 1)
            for i in range(self.side_count):
                board.drive(self.side + i, side >> i & 1)
            bits = low or 32
            stalled, following = False, self.wrap_bottom if pc == self.wrap_top else pc + 1
            refill = osr_count >= 32 and bool(self.tx)
            if op == 0:
                if arg == 0:
                    taken = True
                elif arg == 1:
                    taken = x == 0
                elif arg == 2:
                    taken, x = x != 0, (x - 1) & M32
                elif arg == 4:
                    taken, y = y != 0, (y - 1) & M32
                else:
                    raise NotImplementedError(hex(word))
                following = low if taken else following
            elif op == 2 and arg == 0 and bits == 1:
                if isr_count == 31 and len(self.rx) >= 4:
                    stalled = True
                else:
                    isr = (isr << 1 | board.sample(self.miso)) & M32
                    isr_count += 1
                    if isr_count == 32:
                        self.rx.append(isr)
                        isr = isr_count = 0
            elif op == 3 and arg in (0, 1, 2):
                if osr_count >= 32:
                    stalled = True
                else:
                    value = osr >> (32 - bits)
                    osr = osr << bits & M32
                    osr_count = min(32, osr_count + bits)
                    if arg == 0:
                        board.drive(self.out, value & 1)
                    elif arg == 1:
                        x = value
                    else:
                        y = value
            elif word & 0xE0FF == 0x80A0:
                # With autopull, a pull waits for the OSR to be full.
                stalled = osr_count >= 32 and not refill
            elif word & 0xE0FF == 0xA042:
                pass
            elif op == 7 and arg == 1:
                x = low
            else:
                raise NotImplementedError(hex(word))
            if refill:
                osr, osr_count = self.tx.popleft(), 0
            board.update()
            if stalled:
                # Same as executing the instruction again every cycle.
                if not (self.tx if op != 2 else len(self.rx) < 4):
                    self.changed.clear()
                    await self.changed.wait()
                    cycles = int((get_sim_time("ps") - start) / self.cycle_ps)
                cycles += 1
            else:
                pc = following
                cycles += 1 + delay
            await Timer(max(1, round(start + cycles * self.cycle_ps - get_sim_time("ps"))), "ps")
