"""Finds out what an unknown bus is, then listens to it (MicroPython).

    import ferisc, identify
    chip = ferisc.connect()
    for bus in identify.identify(chip):    # the bus on uio[0] to uio[7], in any order
        print(bus)                         # I2C 400 kHz, SDA = uio[5], SCL = uio[2]: ...
        print(bus.items)                   # what went by while it was checked

ferisc only listens: none of the programs loaded here drives a pin.

1. `changes` records in which order the lines move, `levels` for how long.
2. From these the host makes guesses, the most likely first: protocol, role
   of each pin, rate, frame format.
3. It loads the real listener of a guess and checks what it receives on the
   live bus (CRC, parity, acknowledge, framing). A guess that fails is
   dropped for the next one; if none is left, the bus is not one of these.

Protocols: UART (7E1, 7O1, 8N1, 8E1, 8O1, 9N1), I2C, SPI (modes 0 to 3),
CAN (2.0 A and B), 1-Wire, PS/2, NEC infrared, USB low speed. How it works
and how often it is right: docs/identify.md.
"""

import time

import ferisc
import listeners

BASE = 0  # the first of the 8 GPIOs watched
STANDARD_BAUD = (
    1200, 2400, 4800, 9600, 14400, 19200, 28800, 31250, 38400, 57600, 74880, 76800, 100000, 115200,
    125000, 230400, 250000, 420000, 460800, 500000, 576000, 921600, 1000000, 1500000, 2000000, 3000000,
)
STANDARD_CAN = (10000, 20000, 33333, 50000, 83333, 100000, 125000, 250000, 500000, 800000, 1000000)


class Bus:
    """An identified bus: `protocol`, `pins` (role to GPIO), `rate` in Hz
    (None when the protocol has none), `detail`, the `evidence` that settled
    it, and the `items` received meanwhile, in order:

    UART: values. I2C: (start, byte, acknowledged). SPI: one (bytes,
    bytes or None) per transfer, for its data lines. CAN: (identifier,
    extended, remote, data). 1-Wire: (presence, bytes) per reset. PS/2:
    bytes. NEC: 32-bit frames, or "repeat". USB: packets, from the PID on.

    The chip is left with the listener of the bus (the last one of several)
    loaded and running: `bus.listener.more(chip)` returns what it hears next.
    """

    def __init__(self, protocol, pins, rate, detail, evidence, items, listener):
        self.protocol = protocol
        self.pins = pins
        self.rate = rate
        self.detail = detail
        self.evidence = evidence
        self.items = items
        self.listener = listener

    def __repr__(self):
        rate = "" if self.rate is None else " {} {}".format(*_readable(self.rate, self.protocol))
        detail = " " + self.detail if self.detail else ""
        pins = ", ".join("{} = uio[{}]".format(role, pin) for role, pin in self.pins.items())
        return "{}{}{}, {}: {}".format(self.protocol, detail, rate, pins, self.evidence)


def _readable(rate, protocol):
    unit = {"UART": "baud", "CAN": "bit/s", "USB low speed": "bit/s"}.get(protocol, "Hz")
    return round(rate), unit


# ---------------------------------------------------------------- the chip


def _run(chip, setups):
    """Loads and starts one program per state machine, all in the same cycle.

    `setups`: (program, step rate, IN base, jmp pin) for SM 0 up.
    """
    # No FIFO link may be left from the last programs: a linked FIFO keeps
    # its words when the host reads them.
    for sm in range(4):
        chip.write(ferisc.SHIFTCTRL + 4 * sm, 0)
    chip.write(ferisc.CTRL, 0xF0)  # stopped, cleared, FIFOs emptied
    for sm, (program, step_hz, in_, jmp) in enumerate(setups):
        chip.load(sm, program)
        chip.setup(sm, program, step_hz, in_=in_, jmp=jmp)
    chip.write(ferisc.IRQ, 0xFF)
    chip.write(ferisc.FDEBUG, 0xFFFFFFFF)
    chip.start(*range(len(setups)))


def _chained(chip, program, step_hz, in_, jmp):
    """One listener and three relays: 56 words before it stalls."""
    full = chip.clk_hz
    _run(
        chip,
        [
            (program, step_hz, in_, jmp),
            (listeners.relay_0, full, 0, 0),
            (listeners.relay_1, full, 0, 0),
            (listeners.relay_2, full, 0, 0),
        ],
    )


CHAIN = ((3, 56),)  # the output of _chained: state machine, words it holds


def _collect(chip, queues, listening, want, first_ms, total_ms):
    """Words from `queues` ((state machine, capacity), ...), one list each.

    Stops when the first queue has given `want` words, when nothing came in
    `first_ms`, or `total_ms` after the first word. If the host was too slow and one of the
    `listening` state machines stalled, only the words before the first gap
    are kept, and the second result is True.
    """
    words = [[] for _ in queues]
    clean = [0] * len(queues)
    mask = 0
    for sm in listening:
        mask |= 0x100 << sm
    start = time.ticks_ms()
    limit = first_ms
    stalled = False
    while True:
        if chip.read(ferisc.FDEBUG) & mask:
            # Each queue was full of good words when the first stall came,
            # and that was after the last look.
            stalled = True
            break
        clean = [len(w) for w in words]
        if _drain(chip, queues, words):
            if limit != total_ms:
                start = time.ticks_ms()
                limit = total_ms
            if len(words[0]) >= want:
                return words, False
        if time.ticks_diff(time.ticks_ms(), start) > limit:
            break
    # Stop the listeners, keep what is in the queues.
    running = 15
    for sm in listening:
        running &= ~(1 << sm)
    chip.write(ferisc.CTRL, chip.read(ferisc.CTRL) & running)
    while _drain(chip, queues, words):
        pass
    if stalled:
        words = [w[: n + capacity] for w, n, (_, capacity) in zip(words, clean, queues)]
    return words, stalled


def _drain(chip, queues, words):
    flags = chip.read(ferisc.FSTAT)
    got = False
    for (sm, _), into in zip(queues, words):
        if flags >> sm & 1:
            into.extend(chip.read_burst(ferisc.RXF + sm, ferisc.FIFO_DEPTH))
            got = True
        elif not flags >> (8 + sm) & 1:
            into.extend(chip.read_burst(ferisc.RXF + sm, 1))
            got = True
    return got


# ---------------------------------------------------------------- recording


def record_states(chip, first_ms=300, total_ms=80):
    """The levels of the 8 GPIOs, one byte each time one changed."""
    _chained(chip, listeners.changes, chip.clk_hz, BASE, 0)
    (words,), _ = _collect(chip, CHAIN, (0,), 56, first_ms, total_ms)
    states = []
    for word in words:
        for shift in (0, 8, 16, 24):
            state = word >> shift & 0xFF
            if not states or states[-1] != state:
                states.append(state)
    return states


def record_runs(chip, pin, total_ms=400, want=56):
    """How long the line stays at each level: [(level, clocks)], whole runs."""
    _chained(chip, listeners.levels, chip.clk_hz, pin, pin)
    (words,), _ = _collect(chip, CHAIN, (0,), want, 300, total_ms)
    # The middle of the range each word stands for: pulse::runs in the crate.
    runs = [(i & 1, 2 * n + (4 if i & 1 else 5)) for i, n in enumerate(words)]
    # The recording started inside the first run (the second one if it was high).
    return runs[2:]


def measure_period(chip, pin):
    """Clocks between rising edges, without the pauses: None if too few."""
    _chained(chip, listeners.period, chip.clk_hz, pin, pin)
    (words,), _ = _collect(chip, CHAIN, (0,), 48, 300, 300)
    if len(words) < 4:
        return None
    periods = sorted(2 * n + 6 for n in words)
    shortest = periods[len(periods) // 8]
    regular = [p for p in periods if p <= 1.25 * shortest]
    return sum(regular) / len(regular)


# ---------------------------------------------------------------- guesses
#
# Several lines: what the order of the changes says. A segment is one
# recording; a guess gets a score from 0 to 1.


def _bit(state, pin):
    return state >> pin & 1


def guess_i2c(segments, sda, scl):
    """START and STOP come after whole 9-bit bytes."""
    good = bad = 0
    for states in segments:
        bits = None  # since the last START; the STOP's own SCL pulse counts as one
        for before, after in zip(states, states[1:]):
            clock = _bit(before, scl), _bit(after, scl)
            data = _bit(before, sda), _bit(after, sda)
            if clock == (1, 1) and data[0] != data[1]:
                if bits is not None:
                    if bits > 9 and bits % 9 == 1:
                        good += 1
                    else:
                        bad += 1
                bits = 0 if data == (1, 0) else None
            elif clock == (0, 1) and bits is not None:
                bits += 1
    return good / (good + bad) if good else 0


def _ps2_frame(bits):
    return bits[0] == 0 and bits[10] == 1 and sum(bits[1:10]) & 1


def guess_ps2(segments, data, clock):
    """11-bit frames with a good start, parity and stop bit."""
    frames = 0
    for states in segments:
        bits = [_bit(after, data) for before, after in zip(states, states[1:]) if _bit(before, clock) > _bit(after, clock)]
        best = 0
        for offset in range(min(11, max(0, len(bits) - 10))):
            cut = [bits[i : i + 11] for i in range(offset, len(bits) - 10, 11)]
            if all(_ps2_frame(f) for f in cut):
                best = max(best, len(cut))
        if not best and len(bits) >= 21:
            return 0
        frames += best
    return 0 if frames < 2 else 0.95 if frames > 3 else 0.7


def guess_usb(segments, minus, plus):
    """A pair in opposition (J, K), with both low at the end of a packet."""
    count = [0, 0, 0, 0]
    ends = [0, 0, 0, 0]  # the state after both were low: J, D- high
    for states in segments:
        last = None
        for state in states:
            pair = _bit(state, minus) | _bit(state, plus) << 1
            count[pair] += 1
            if last == 0:
                ends[pair] += 1
            last = pair
    total = sum(count)
    if not count[2] or count[0] > total / 2 or ends[1] <= 4 * ends[2]:
        return 0
    return max(0, 0.98 - 4 * count[3] / total)


def guess_spi(segments, cs, sck, data):
    """(score, mode): SCK moves only while CS is low, 8 times (or 16, ...)."""
    good = bad = 0
    idle = [0, 0]
    after = [0, 0]  # data changes after a falling, a rising edge of SCK
    for states in segments:
        clocks = None
        edge = None
        for old, new in zip(states, states[1:]):
            selected = not _bit(old, cs)
            if _bit(old, cs) != _bit(new, cs):
                if selected:
                    if clocks is not None:
                        if clocks and clocks % 8 == 0:
                            good += 1
                        else:
                            bad += 1
                else:
                    clocks = 0
                    idle[_bit(old, sck)] += 1
                edge = None
                continue
            if _bit(old, sck) != _bit(new, sck):
                if not selected:
                    bad += 1
                edge = _bit(new, sck)
                if clocks is not None:
                    clocks += edge
            if edge is not None and selected:
                for pin in data:
                    if _bit(old, pin) != _bit(new, pin):
                        after[edge] += 1
    if not good or not sum(after):
        return 0, 0
    polarity = int(idle[1] > idle[0])
    # Data that changes after a falling edge is there to be read on a rising one.
    falling = after[1] > after[0]
    mode = polarity << 1 | int(falling != bool(polarity))
    steady = max(after) / sum(after)
    return good / (good + bad) * steady, mode


# One line: what the lengths say.


def bit_time(runs):
    """The bit period in clocks that explains the run lengths, or None.

    Only the lows have to be whole bits: a UART may pause for any time, high,
    between two bytes."""
    lengths = [n for level, n in runs if not level]
    if len(runs) < 8:
        return None
    shortest = sorted(n for _, n in runs)[len(runs) // 20]
    for divisor in (1, 2, 3):
        period = shortest / divisor
        # Refine on short runs first: their number of bits is certain.
        for limit in (3.5, 6.5, 10.5):
            near = [n for n in lengths if n < limit * period]
            bits = sum(int(n / period + 0.5) for n in near)
            if not bits:
                break
            period = sum(near) / bits
        near = [n for n in lengths if n < 10.5 * period]
        slack = 0.2 + 2 / period
        off = sum(1 for n in near if abs(n / period - int(n / period + 0.5)) > slack)
        if off <= len(near) // 20:
            return period
    return None


def uart_errors(runs, period, bits):
    """(frames, framing errors) when the runs are read as a UART line."""
    edges = []  # (time, level) at the start of each run
    idle = None
    now = 0
    for level, length in runs:
        if idle is None and edges and edges[-1][1] and now - edges[-1][0] > (bits + 2) * period:
            idle = len(edges)  # the first start bit after a pause
        edges.append((now, level))
        now += length
    if idle is not None:
        return _uart_read(edges, now, period, bits, idle)
    # Bytes back to back: a start bit is one of the first falling edges.
    best = 0, 1
    for first in range(min(2 * bits, len(edges))):
        if not edges[first][1]:
            frames, errors = _uart_read(edges, now, period, bits, first)
            if frames >= 5 and errors * best[0] < best[1] * frames:
                best = frames, errors
    return best


def _uart_read(edges, end, period, bits, first):
    frames = errors = 0
    free = 0  # when the last frame's stop bit has been read
    for i in range(first, len(edges)):
        start, level = edges[i]
        if level or start < free:
            continue
        free = start + (bits + 1.5) * period
        if free > end:
            break
        frames += 1
        k = i
        while k + 1 < len(edges) and edges[k + 1][0] <= free:
            k += 1
        errors += not edges[k][1]
    return frames, errors


def _even(runs):
    """Whether the line falls at equal intervals: a PWM signal, whose widths
    can pass for the bits of a UART."""
    if runs and runs[0][0]:
        runs = runs[1:]
    gaps = sorted(low[1] + high[1] for low, high in zip(runs[::2], runs[1::2]))
    if not gaps:
        return False
    middle = gaps[len(gaps) // 2]
    near = sum(1 for n in gaps if abs(n - middle) <= 8 + middle // 100)
    return near >= 0.9 * len(gaps)


def guess_line(runs, clk_hz):
    """Guesses for a single line, [(score, protocol, bit time, bits)]."""
    guesses = []
    us = clk_hz / 1000000
    low = [n / us for level, n in runs if not level]
    high = [n / us for level, n in runs if level]
    if len(low) < 4:
        return []
    # NEC: 9 ms leader, 562 us bursts, 562 or 1687 us spaces.
    leader = any(8000 < n < 10000 for n in low)
    burst = sum(1 for n in low if 400 < n < 720 or 8000 < n < 10000)
    space = sum(1 for n in high if 400 < n < 720 or 1400 < n < 2000 or n > 2000)
    if burst >= 0.95 * len(low) and space >= 0.95 * len(high):
        guesses.append((0.97 if leader else 0.75, "NEC", None, None))
    # 1-Wire: slots with a short or a 60 us low, 480 us resets.
    reset = any(400 < n < 1000 for n in low)
    short = sum(1 for n in low if n < 20)
    slot = sum(1 for n in low if n < 250 or 400 < n < 1000)
    periods = [a + b for a, b in zip(low, high)] if runs[0][0] == 0 else [a + b for a, b in zip(low, high[1:])]
    if short and slot == len(low) and sum(1 for p in periods if p < 55) <= len(periods) // 20:
        guesses.append((0.96 if reset and max(n for n in low if n < 400) > 40 else 0.6, "1-Wire", None, None))
    period = bit_time(runs)
    if period:
        slack = 0.35 + 2 / period
        longest = max(n for level, n in runs if not level) / period
        highs = [n / period for level, n in runs if level]
        if longest < 5 + slack and not any(5 + slack < n < 10 for n in highs):
            guesses.append((0.9, "CAN", period, None))
        if longest < 10 + slack and not _even(runs):
            for bits in (8, 9):
                frames, errors = uart_errors(runs, period, bits)
                if frames and errors <= frames // 10:
                    # Last: stop bits prove less than a CRC, and a 1-Wire bus with
                    # no reset in the recording has some too.
                    guesses.append((0.5 - 0.01 * bits + min(frames, 8) / 100, "UART", period, bits))
    return guesses


# ---------------------------------------------------------------- listeners
#
# One class per protocol: start() loads the programs, more() returns what
# they received, check() says whether it is really that protocol.


def _counted(words, more):
    """Frames of a program that ends each one with its number of bits `n`,
    `more` bits before the end: [(n, words)]."""
    frames = []
    first = 0

    def ends(k):
        return first + k < len(words) and (words[first + k] + more) // 32 + 1 == k

    while first < len(words):
        for k in range(1, 64):
            if ends(k):
                # The last bits of a frame may look like its number of bits.
                k += ends(k + 1)
                if first + k + 1 == len(words) and more:
                    return frames  # the end may be cut there: not sure
                frames.append((words[first + k], words[first : first + k]))
                first += k + 1
                break
        else:
            break
    return frames


class _Listener:
    protocol = ""
    queues = CHAIN
    listening = (0,)
    want = 40  # words that settle it
    wait_ms = 1000

    def rate(self, chip):
        return None

    detail = ""

    def words(self, chip):
        words, self.stalled = _collect(chip, self.queues, self.listening, self.want, self.wait_ms, self.wait_ms)
        return words

    def more(self, chip):
        """Listens again from now on: the next items on the bus."""
        self.start(chip)
        return self.parse(chip, self.words(chip))


class Uart(_Listener):
    protocol = "UART"

    def __init__(self, pin, period, bits):
        self.pins = {"TX": pin}
        self.pin = pin
        self.period = period
        self.bits = bits
        self.detail = "{}N1".format(bits)

    def rate(self, chip):
        return chip.clk_hz / self.period

    def start(self, chip):
        program = listeners.uart_8 if self.bits == 8 else listeners.uart_9
        _chained(chip, program, round(8 * chip.clk_hz / self.period), self.pin, self.pin)

    def parse(self, chip, words):
        self.framing_error = chip.read(ferisc.IRQ) & 1
        return [w >> (32 - self.bits) for w in words[0]]

    def check(self, items):
        n = len(items)
        if self.framing_error and not self.stalled or n < 8:
            return None
        odd = sum(bin(v).count("1") & 1 for v in items)
        data = self.bits - 1
        if odd in (0, n) and len(set(items)) > 2 and n >= 12:
            self.detail = "{}{}1".format(data, "O" if odd else "E")
            items[:] = [v & ((1 << data) - 1) for v in items]
            return "{} frames, every parity and stop bit right".format(n)
        return "{} frames, every stop bit right".format(n)


class I2c(_Listener):
    protocol = "I2C"
    queues = ((3, 40),)
    wait_ms = 500

    def __init__(self, sda, scl):
        self.pins = {"SDA": sda, "SCL": scl}

    def rate(self, chip):
        return _frequency(chip, self.pins["SCL"])

    def start(self, chip):
        sda, scl = self.pins["SDA"], self.pins["SCL"]
        full = chip.clk_hz
        _run(
            chip,
            [
                (listeners.i2c.wired({1: scl - sda}), full, sda, 0),
                (listeners.i2c_monitor, full, sda, scl),
                (listeners.relay_0, full, 0, 0),
                (listeners.relay_2, full, 0, 0),
            ],
        )

    def parse(self, chip, words):
        items = [(w >> 9 & 1, w >> 1 & 0xFF, not w & 1) for w in words[0]]
        # The first transaction was under way, or its START was the start of
        # the listening: from the second one on, every START was seen.
        starts = [i for i, item in enumerate(items) if item[0]]
        return items[starts[1] :] if len(starts) > 1 else []

    def check(self, items):
        starts = [acknowledged for start, _, acknowledged in items if start]
        answered = sum(starts)
        if len(starts) < 2 or 2 * answered < len(starts) or len(items) < 4:
            return None
        return "{} bytes, {} of {} addresses acknowledged".format(len(items), answered, len(starts))


class Spi(_Listener):
    protocol = "SPI"
    queues = ((2, 8), (0, 8), (1, 8))
    listening = (0, 1, 2)
    want = 8
    wait_ms = 500

    def __init__(self, cs, sck, data, mode):
        self.pins = {"CS": cs, "SCK": sck}
        for name, pin in zip(("data A", "data B"), data):
            self.pins[name] = pin
        self.data = data
        self.mode = mode
        self.detail = "mode {}".format(mode)

    def rate(self, chip):
        return _frequency(chip, self.pins["SCK"])

    def start(self, chip):
        cs, sck = self.pins["CS"], self.pins["SCK"]
        program = listeners.spi_rise if self.mode in (0, 3) else listeners.spi_fall
        full = chip.clk_hz
        a, b = self.data[0], self.data[-1]
        _run(
            chip,
            [
                (program.wired({1: sck - a, 2: cs - a}), full, a, cs),
                (program.wired({1: sck - b, 2: cs - b}), full, b, cs),
                (listeners.spi_frames_high if self.mode & 2 else listeners.spi_frames_low, full, sck, cs),
            ],
        )

    def parse(self, chip, words):
        self.lengths = words[0]
        lines = []
        for line in words[1 : 1 + len(self.data)]:
            data = bytearray()
            for word in line:
                data.extend(bytes((word >> 24, word >> 16 & 0xFF, word >> 8 & 0xFF, word & 0xFF)))
            lines.append(bytes(data))
        items = []
        at = 0
        for n in self.lengths:
            size = n // 8
            if n % 8 or at + size > min(len(line) for line in lines):
                break
            items.append(tuple(line[at : at + size] for line in lines) + (None,) * (2 - len(lines)))
            at += size
        return items

    def check(self, items):
        if len(self.lengths) < 3 or any(n == 0 or n % 8 for n in self.lengths) or not items:
            return None
        if all(b in (b"\0" * len(b), b"\xff" * len(b)) for item in items for b in item if b is not None):
            return None
        return "{} transfers, all of whole bytes".format(len(self.lengths))


class Can(_Listener):
    protocol = "CAN"

    def __init__(self, pin, period):
        self.pins = {"RX": pin}
        self.pin = pin
        self.period = period

    def rate(self, chip):
        return chip.clk_hz / self.period

    def start(self, chip):
        _chained(chip, listeners.can, round(10 * chip.clk_hz / self.period), self.pin, self.pin)

    def parse(self, chip, words):
        self.bad = 0
        items = []
        for n, frame in _counted(words[0], 1):
            bits = []
            for word in frame[:-1]:
                bits.extend(word >> i & 1 for i in range(31, -1, -1))
            rest = (n + 1) % 32
            bits.extend(frame[-1] >> i & 1 for i in range(rest - 1, -1, -1))
            item = can_frame(bits[:n])
            if item:
                items.append(item)
            elif items or self.bad:
                self.bad += 1
            else:
                self.bad = 0  # the first one may have been joined half way
        return items

    def check(self, items):
        if len(items) < 3 or 5 * self.bad > len(items):
            return None
        return "{} frames with the right CRC-15".format(len(items))


def can_frame(bits):
    """(identifier, extended, remote, data) of the destuffed bits of a frame
    from its start of frame, or None if they are not one or the CRC is wrong."""

    def number(first, count):
        value = 0
        for bit in bits[first : first + count]:
            value = value << 1 | bit
        return value

    if len(bits) < 34 or bits[0]:
        return None
    extended = bits[13]
    if extended:
        if len(bits) < 54:
            return None
        identifier = number(1, 11) << 18 | number(14, 18)
        remote, at = bits[32], 35
    else:
        identifier, remote, at = number(1, 11), bits[12], 15
    size = 0 if remote else min(8, number(at, 4))
    end = at + 4 + 8 * size
    if len(bits) < end + 15:
        return None
    crc = 0
    for bit in bits[: end + 15]:
        crc = (crc << 1 ^ (0x4599 if (crc >> 14 ^ bit) & 1 else 0)) & 0x7FFF
    data = bytes(number(at + 4 + 8 * i, 8) for i in range(size))
    return None if crc else (identifier, bool(extended), bool(remote), data)


def crc8(data):
    """CRC-8 of Maxim 1-Wire devices: 0 over data that ends with its CRC."""
    crc = 0
    for byte in data:
        crc ^= byte
        for _ in range(8):
            crc = crc >> 1 ^ (0x8C if crc & 1 else 0)
    return crc


class OneWire(_Listener):
    protocol = "1-Wire"
    want = 400

    def __init__(self, pin):
        self.pins = {"DQ": pin}
        self.pin = pin

    def start(self, chip):
        _chained(chip, listeners.onewire, 4000000, self.pin, self.pin)

    def parse(self, chip, words):
        items = []
        self.torn = 0
        slots = None
        for word in words[0]:
            if word != 2:
                if slots is not None:
                    slots.append(word)
                continue
            if slots:
                bits = slots[1:]
                data = bytes(sum(bits[i + k] << k for k in range(8)) for i in range(0, len(bits) - 7, 8))
                items.append((slots[0] == 0, data))
                self.torn += len(bits) % 8 != 0
            slots = []
        return items  # not the last transaction: no reset says that it is over

    def check(self, items):
        known = sum(1 for _, data in items if data and data[0] in (0x33, 0x55, 0xCC, 0xF0, 0xEC, 0xA5))
        if self.torn or len(items) < 2 or known < len(items) or not any(p for p, _ in items):
            return None
        right = wrong = 0
        for _, data in items:
            if data[0] in (0x33, 0x55) and len(data) >= 9:
                right, wrong = (right + 1, wrong) if crc8(data[1:9]) == 0 else (right, wrong + 1)
        if wrong or not right and len(items) < 4:
            return None
        return "{} resets, {} serial numbers with the right CRC-8".format(len(items), right)


class Ps2(_Listener):
    protocol = "PS/2"
    want = 10

    def __init__(self, data, clock):
        self.pins = {"DATA": data, "CLK": clock}

    def rate(self, chip):
        return _frequency(chip, self.pins["CLK"])

    def start(self, chip):
        data, clock = self.pins["DATA"], self.pins["CLK"]
        _chained(chip, listeners.ps2.wired({1: clock - data}), 250000, data, 0)

    def parse(self, chip, words):
        frames = [[w >> i & 1 for i in range(11)] for w in words[0]]
        self.bad = sum(1 for f in frames[1:] if not _ps2_frame(f))
        return [w >> 1 & 0xFF for w, f in zip(words[0], frames) if _ps2_frame(f)]

    def check(self, items):
        if self.bad or len(items) < 3:
            return None
        return "{} frames, every start, parity and stop bit right".format(len(items))


class Nec(_Listener):
    protocol = "NEC"
    want = 3
    wait_ms = 700

    def __init__(self, pin):
        self.pins = {"OUT": pin}
        self.pin = pin

    def start(self, chip):
        _chained(chip, listeners.nec, 14222, self.pin, self.pin)

    def parse(self, chip, words):
        self.bad = sum(1 for w in words[0] if w != 0xFFFFFFFF and (w >> 24 ^ w >> 16) & 0xFF != 0xFF)
        return ["repeat" if w == 0xFFFFFFFF else w for w in words[0]]

    def check(self, items):
        frames = [w for w in items if w != "repeat"]
        if self.bad or not frames:
            return None
        return "{} frames, command and its inverse agree, {} repeat codes".format(len(frames), len(items) - len(frames))


class Usb(_Listener):
    protocol = "USB low speed"
    queues = ((3, 40),)
    want = 40
    wait_ms = 300

    def __init__(self, minus, plus):
        self.pins = {"D-": minus, "D+": plus}

    def rate(self, chip):
        return 1500000

    def start(self, chip):
        minus = self.pins["D-"]
        lower = min(minus, self.pins["D+"])
        full = chip.clk_hz
        _run(
            chip,
            [
                (listeners.usb_rx, 15000000, minus, 0),
                (listeners.usb_eop.wired({0: minus - lower}), 15000000, lower, 0),
                (listeners.relay_0, full, 0, 0),
                (listeners.relay_2, full, 0, 0),
            ],
        )

    def parse(self, chip, words):
        items = []
        self.bad = 0
        self.checked = 0
        for n, frame in _counted(words[0], 0):
            if n < 8:
                continue  # a keep-alive: an end of packet alone
            rest = n % 32
            value = 0
            for i, word in enumerate(frame[:-1]):
                value |= word << 32 * i
            if rest:
                value |= frame[-1] >> (32 - rest) << 32 * (len(frame) - 1)
            packet = bytes(value >> 8 * i & 0xFF for i in range(n // 8))
            if usb_packet_ok(packet):
                items.append(packet)
                self.checked += len(packet) > 1
            else:
                self.bad += 1
        return items

    def check(self, items):
        if len(items) < 4 or self.bad > 1 or not self.checked:
            return None
        return "{} packets, {} with the right CRC".format(len(items), self.checked)


def usb_packet_ok(packet):
    """PID and its complement agree, and the CRC-5 or CRC-16 is right."""
    pid = packet[0]
    if (pid ^ pid >> 4) & 0xF != 0xF:
        return False
    kind = pid & 3
    if kind == 2:  # handshake
        return len(packet) == 1
    if kind == 1:  # token
        if len(packet) != 3:
            return False
        crc, polynomial, residue = 0x1F, 0x14, 0x06
    elif kind == 3:  # data
        if len(packet) < 3:
            return False
        crc, polynomial, residue = 0xFFFF, 0xA001, 0xB001
    else:
        return False
    for byte in packet[1:]:
        for i in range(8):
            crc = crc >> 1 ^ (polynomial if (crc ^ byte >> i) & 1 else 0)
    return crc == residue


def _frequency(chip, pin):
    period = measure_period(chip, pin)
    return period and chip.clk_hz / period


# ---------------------------------------------------------------- all together


def candidates(segments, active):
    """Listeners for buses of several lines, the best guess first."""
    guesses = []
    for a in active:
        for b in active:
            if a == b:
                continue
            if len(active) == 2:
                guesses.append((guess_i2c(segments, a, b), I2c, (a, b)))
                guesses.append((guess_ps2(segments, a, b), Ps2, (a, b)))
                if abs(a - b) == 1:
                    guesses.append((guess_usb(segments, a, b), Usb, (a, b)))
            elif len(active) <= 4:
                data = [p for p in active if p not in (a, b)]
                score, mode = guess_spi(segments, a, b, data)
                guesses.append((score, Spi, (a, b, data, mode)))
    guesses = [g for g in guesses if g[0] > 0.5]
    guesses.sort(key=lambda g: -g[0])
    return [kind(*arguments) for _, kind, arguments in guesses]


def line_candidates(chip, pin):
    """Listeners for one line, the best guess first."""
    guesses = guess_line(record_runs(chip, pin), chip.clk_hz)
    guesses.sort(key=lambda g: -g[0])
    result = []
    for _, protocol, period, bits in guesses:
        if protocol == "NEC":
            result.append(Nec(pin))
        elif protocol == "1-Wire":
            result.append(OneWire(pin))
        elif protocol == "CAN":
            result.append(Can(pin, period))
        else:
            result.append(Uart(pin, period, bits))
    return result


def verify(chip, listener, log=None):
    """Listens as `listener` would: a Bus if the live traffic agrees, else None."""
    listener.start(chip)
    items = listener.parse(chip, listener.words(chip))
    evidence = listener.check(items)
    if log:
        log("{} on {}: {}".format(listener.protocol, listener.pins, evidence or "no, {}".format(items[:4])))
    if not evidence:
        return None
    rate = listener.rate(chip)
    return Bus(listener.protocol, listener.pins, rate, listener.detail, evidence, items, listener)


def identify(chip, tries=3, log=None):
    """The buses found on the 8 GPIOs: one, or one per line for a pair of
    UART lines, or none. `log` (print, for example) gets each step."""
    segments = []
    for _ in range(tries):
        moved = 0
        for i in range(3):
            states = record_states(chip)
            if len(states) > 1:
                segments.append(states)
            for states in segments:
                for state in states:
                    moved |= state ^ states[0]
            if i and moved & (moved - 1) == 0:
                break  # one line, or none: its order of changes says nothing more
        active = [p for p in range(8) if moved >> p & 1]
        if log:
            log("lines that move: {}, {} recordings".format(active, len(segments)))
        if len(active) > 1:
            for listener in candidates(segments, active):
                bus = verify(chip, listener, log)
                if bus:
                    listener.start(chip)  # verify() may have measured the rate since
                    return [bus]
        if len(active) <= 2:
            found = []
            for pin in active:
                for listener in line_candidates(chip, pin):
                    bus = verify(chip, listener, log)
                    if bus:
                        found.append(bus)
                        break
            if found:
                found[-1].listener.start(chip)
                return found
    return []
