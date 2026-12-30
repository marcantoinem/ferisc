"""A spare copy of a program, on the demo board (docs/spare-copy.md).

    pair = spare.Pair(chip, 0, 1, feeder=2)
    pair.load(programs.uart_tx, 8 * 115_200, out=8, set=8, run=[ferisc.SET_PINS_1])
    pair.start()
    pair.put(b"a long message")
    pair.retire(0)       # at any moment: the message goes on without a gap
    pair.rejoin()        # loads state machine 0 again, back in step

Two state machines run the program in the same clock cycles and drive the
same pins, so the pins do not show it when one of them stops.
"""

import time

import ferisc

# pull / mov isr, osr / push: the feeder passes words on to both copies.
RELAY = ferisc.Program((0x80A0, 0xA0C7, 0x8020), 0, 0x200, 0xC, 0, 0, 0)


class Pair:
    """State machines `main` and `spare` run the same program in step.

    With `feeder`, a third state machine hands each word to both copies, which
    any message longer than the 8 words of a TX FIFO needs. Without it, the
    program must wait for its words (`pull`, or `out` with autopull).
    """

    def __init__(self, chip, main, spare, feeder=None):
        if len({main, spare, feeder}) != 3:
            raise ValueError("the state machines must differ")
        self.chip = chip
        self.sms = (main, spare)
        self.feeder = feeder
        self.alive = [main, spare]
        self.settings = None

    def _control(self, enable, restart=()):
        """One write to CTRL; the other state machines go on."""
        others = self.chip.read(ferisc.CTRL) & 15 & ~ferisc._mask(self.sms)
        self.chip.write(ferisc.CTRL, others | ferisc._mask(enable) | ferisc._mask(restart) << 4)

    def _setup(self, sm, run):
        program, step_hz, pins = self.settings
        if program.origin:
            raise ValueError("a copy starts at address 0")
        self.chip.load(sm, program)
        self.chip.setup(sm, program, step_hz, run=run, **pins)

    def _link(self, sm, on):
        if self.feeder is not None:
            link = 1 << 4 | self.feeder << 5 if on else 0
            self.chip.write(ferisc.SHIFTCTRL + 4 * sm, self.settings[0].shiftctrl | link)

    def load(self, program, step_hz, run=(), **pins):
        """Loads both copies, stopped and in step (arguments of `setup`)."""
        self.settings = (program, step_hz, pins)
        for sm in self.sms:
            self._setup(sm, run)
            self._link(sm, True)
        if self.feeder is not None:
            self.chip.load(self.feeder, RELAY)
            self.chip.setup(self.feeder, RELAY, self.chip.clk_hz)
            self.chip.start(self.feeder)
        self.alive = list(self.sms)
        self._control((), restart=self.sms)

    def start(self):
        """Starts both copies in the same clock cycle."""
        self._control(self.alive)

    def wait_idle(self, timeout_ms=1000):
        """Waits until the copies that run wait for a word."""
        stalled = ferisc._mask(self.alive) << 24
        start = time.ticks_ms()
        while True:
            self.chip.write(ferisc.FDEBUG, stalled)
            time.sleep_ms(1)
            queued = False
            if self.feeder is not None:
                empty = 0x01000100 << self.feeder
                queued = self.chip.read(ferisc.FSTAT) & empty != empty
            if not queued and self.chip.read(ferisc.FDEBUG) & stalled == stalled:
                return
            ferisc._check_timeout(start, timeout_ms, "no end of message", self.alive[0])

    def put(self, data):
        """Sends words (an int, or any sequence such as bytes)."""
        if isinstance(data, int):
            data = [data]
        if self.feeder is not None:
            self.chip.put(self.feeder, data)
            return
        # The two FIFOs are written one after the other: the copies must be
        # waiting, and stopped meanwhile, or they would start apart.
        running = self.chip.read(ferisc.CTRL) & ferisc._mask(self.alive)
        for i in range(0, len(data), ferisc.FIFO_DEPTH):
            if running:
                self.wait_idle()
                self._control(())
            for sm in self.alive:
                self.chip.write(ferisc.TXF + sm, *data[i : i + ferisc.FIFO_DEPTH])
            if running:
                self._control(self.alive)

    def get(self, count):
        """Receives `count` words from each copy that runs and compares them."""
        words = [self.chip.get(sm, count) for sm in self.alive]
        if words[0] != words[-1]:
            raise ferisc.FeriscError("the copies returned different words")
        return words[0]

    def in_step(self):
        """False once a copy hangs: its FIFO flags leave the other's."""
        flags = self.chip.read(ferisc.FSTAT)
        a, b = [flags >> sm & 0x01010101 for sm in self.sms]
        return len(self.alive) < 2 or a == b

    def retire(self, sm):
        """Stops one copy, at any moment. The other goes on alone."""
        if sm not in self.alive or len(self.alive) < 2:
            raise ValueError("state machine {} is not a copy with a spare".format(sm))
        self.alive.remove(sm)
        self._control(self.alive)
        # Its full TX FIFO would hold back the feeder.
        self._link(sm, False)

    def rejoin(self):
        """Loads the retired copy again, and puts it back in step the next
        time the other one waits for a word."""
        back = [sm for sm in self.sms if sm not in self.alive]
        if not back:
            return
        self._setup(back[0], ())
        self.wait_idle()
        self._link(back[0], True)
        self.alive = list(self.sms)
        self._control(self.sms, restart=self.sms)
