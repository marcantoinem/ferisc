"""Traffic of the buses to identify, drawn from a random generator: who
talks, what they say, how fast, on which pins, with which clock error.

Nothing here is shared with ferisc or `firmware/identify.py`. `test_buses.py`
has sigrok read each kind of traffic, so that it is the real protocol.

A bus gives its edges in clock cycles of the chip (`until`) and remembers
what it said: `sent` is a list of (cycle, item), the items being those of
`identify.Bus.items`.
"""

import math

CLOCK = 60_000_000
US = CLOCK / 1e6


class Traffic:
    """Base class: `transaction` says something with `set` and `wait`."""

    roles = ()  # names of the lines
    idle = {}  # their level at rest (1 when not given)
    protocol = None  # what identify should call it; None: nothing it knows

    def __init__(self, rng):
        self.rng = rng
        self.now = rng.uniform(0, 2000) * US
        self.edges = []
        self.sent = []
        self.start = 0
        self.lines = {role: self.idle.get(role, 1) for role in self.roles}
        self.pins = dict(zip(self.roles, self.place()))
        # Lines not in use rest at a level of their own.
        self.others = rng.getrandbits(8)
        self.setup()
        self._emit()

    def place(self):
        return self.rng.sample(range(8), len(self.roles))

    def setup(self):
        pass

    def _emit(self):
        state = self.others
        for role, pin in self.pins.items():
            state = state & ~(1 << pin) | self.lines[role] << pin
        self.edges.append((max(0, round(self.now)), state))

    def set(self, **levels):
        self.lines.update(levels)
        self._emit()

    def wait(self, cycles):
        self.now += cycles

    def say(self, item):
        self.sent.append((round(self.now), item))

    def until(self, cycle):
        while self.now <= cycle:
            self.transaction()
        self.edges.sort(key=lambda e: e[0])
        ready = [e for e in self.edges if e[0] <= cycle]
        self.edges = self.edges[len(ready) :]
        return ready

    def log_uniform(self, low, high):
        return math.exp(self.rng.uniform(math.log(low), math.log(high)))

    def describe(self):
        return self.protocol or type(self).__name__


class Uart(Traffic):
    roles = ("TX",)
    protocol = "UART"
    BAUD = (2400, 4800, 9600, 19200, 38400, 57600, 115200, 230400, 250000, 460800, 921600, 1000000, 2000000, 3000000)

    def setup(self):
        r = self.rng
        self.baud = r.choice(self.BAUD) if r.random() < 0.7 else round(self.log_uniform(2400, 3_000_000))
        self.data, self.parity, self.stop = r.choice([(8, None, 1), (8, None, 1), (8, None, 2), (8, 0, 1), (8, 1, 1), (7, 0, 1), (7, 1, 1)])
        self.bit = CLOCK / self.baud * (1 + r.uniform(-0.01, 0.01))
        self.text = r.random() < 0.4
        self.gaps = r.choice([0, 0, 3])
        self.format = "{}{}1".format(self.data, "N" if self.parity is None else "EO"[self.parity])

    def frame(self, value):
        self.say(value)
        bits = [0] + [value >> i & 1 for i in range(self.data)]
        if self.parity is not None:
            bits.append((sum(bits) + self.parity) & 1)
        for bit in bits:
            self.set(TX=bit)
            self.wait(self.bit)
        self.set(TX=1)
        self.wait(self.stop * self.bit + self.rng.uniform(0, self.gaps) * self.bit)

    def transaction(self):
        r = self.rng
        for _ in range(r.randint(4, 40)):
            self.frame(r.choice(b"the quick brown fox JUMPS over 0123456789,.\r\n") if self.text else r.getrandbits(self.data))
        self.wait(16 * self.bit + r.uniform(0, 5000) * US)

    def describe(self):
        return "UART {} baud {}{}".format(self.baud, self.format[:2], self.stop)


class I2c(Traffic):
    roles = ("SDA", "SCL")
    protocol = "I2C"

    def setup(self):
        r = self.rng
        self.rate = r.choice([100_000, 400_000, 1_000_000]) if r.random() < 0.6 else self.log_uniform(20_000, 1_000_000)
        self.half = CLOCK / self.rate / 2
        self.addresses = [r.randint(8, 0x77) for _ in range(r.randint(1, 3))]
        self.missing = r.random() < 0.2
        self.stretch = r.random() < 0.2

    def bit(self, level):
        hold = self.half * 0.3
        self.wait(hold)
        self.set(SDA=level)
        self.wait(self.half - hold)
        if self.stretch and self.rng.random() < 0.02:
            self.wait(self.rng.uniform(1, 10) * self.half)
        self.set(SCL=1)
        self.wait(self.half)
        self.set(SCL=0)

    def begin(self):
        if not self.lines["SCL"]:  # repeated START
            self.wait(self.half * 0.3)
            self.set(SDA=1)
            self.wait(self.half * 0.7)
            self.set(SCL=1)
            self.wait(self.half)
        self.set(SDA=0)
        self.wait(self.half)
        self.set(SCL=0)

    def byte(self, start, value, acknowledged):
        self.say((start, value, acknowledged))
        for i in range(7, -1, -1):
            self.bit(value >> i & 1)
        self.bit(0 if acknowledged else 1)

    def end(self):
        self.wait(self.half * 0.3)
        self.set(SDA=0)
        self.wait(self.half * 0.7)
        self.set(SCL=1)
        self.wait(self.half)
        self.set(SDA=1)
        self.wait(self.half)

    def transaction(self):
        r = self.rng
        address = r.choice(self.addresses)
        self.begin()
        if self.missing and r.random() < 0.3:
            self.byte(1, r.randint(8, 0x77) << 1, False)
        else:
            kind = r.randrange(3)
            if kind != 1:
                self.byte(1, address << 1, True)
                for _ in range(r.randint(1, 6)):
                    self.byte(0, r.getrandbits(8), True)
            if kind == 2:
                self.begin()
            if kind:
                self.byte(1, address << 1 | 1, True)
                n = r.randint(1, 6)
                for i in range(n):
                    self.byte(0, r.getrandbits(8), i < n - 1)
        self.end()
        self.wait(r.uniform(2, 3000) * US)

    def describe(self):
        return "I2C {:.0f} Hz".format(self.rate)


class Spi(Traffic):
    roles = ("CS", "SCK", "MOSI", "MISO")
    protocol = "SPI"

    def place(self):
        r = self.rng
        if r.random() < 0.25:
            self.roles = self.roles[:3]
        return super().place()

    def setup(self):
        r = self.rng
        self.rate = self.log_uniform(50_000, 4_000_000)
        self.mode = r.randrange(4)
        self.half = CLOCK / self.rate / 2
        self.lines["SCK"] = self.mode >> 1
        self.float = r.getrandbits(1)  # MISO when nobody drives it
        self.lines["MOSI"] = r.getrandbits(1)
        if "MISO" in self.roles:
            self.lines["MISO"] = self.float
        else:
            self.lines.pop("MISO", None)
        self.delay = r.uniform(0.005, 0.04) * US  # the device's output delay
        self.longest = r.choice([2, 4, 16])

    def data(self, a, b):
        self.set(MOSI=a)
        if b is not None:
            self.now += self.delay
            self.set(MISO=b)
            self.now -= self.delay

    def transaction(self):
        r = self.rng
        two = "MISO" in self.pins
        n = r.randint(1, self.longest)
        out = bytes(r.getrandbits(8) for _ in range(n))
        back = bytes(r.getrandbits(8) for _ in range(n)) if two else None
        self.say((out, back))
        idle = self.mode >> 1
        self.set(CS=0)
        bits = [((o >> i) & 1, None if back is None else back[k] >> i & 1) for k, o in enumerate(out) for i in range(7, -1, -1)]
        self.wait(r.uniform(0, 1) * self.half)
        for a, b in bits:
            if self.mode & 1 == 0:
                self.data(a, b)
                self.wait(self.half)
                self.set(SCK=1 - idle)
                self.wait(self.half)
                self.set(SCK=idle)
            else:
                self.set(SCK=1 - idle)
                self.data(a, b)
                self.wait(self.half)
                self.set(SCK=idle)
                self.wait(self.half)
        self.wait(max(self.half, 2 * self.delay) + r.uniform(0, 1) * self.half)
        self.set(CS=1)
        if two:
            self.now += self.delay
            self.set(MISO=self.float)
        self.wait(2 * self.half + r.uniform(1, 2000) * US)

    def describe(self):
        return "SPI mode {} {:.0f} Hz, {} lines".format(self.mode, self.rate, len(self.pins))


def _crc15(bits):
    crc = 0
    for bit in bits:
        crc ^= bit << 14
        crc = (crc << 1 ^ 0x4599) & 0x7FFF if crc & 0x4000 else crc << 1
    return [crc >> i & 1 for i in range(14, -1, -1)]


def _field(value, width):
    return [value >> i & 1 for i in range(width - 1, -1, -1)]


class Can(Traffic):
    roles = ("RX",)
    protocol = "CAN"

    def setup(self):
        r = self.rng
        self.rate = r.choice([50_000, 83_333, 100_000, 125_000, 250_000, 500_000, 1_000_000])
        self.bit = CLOCK / self.rate * (1 + r.uniform(-0.003, 0.003))
        self.extended = r.choice([0, 0.5, 1])
        self.remote = 0.05

    def transaction(self):
        r = self.rng
        extended = r.random() < self.extended
        remote = r.random() < self.remote
        data = bytes(r.getrandbits(8) for _ in range(0 if remote else r.randint(0, 8)))
        size = r.randint(0, 8) if remote else len(data)
        identifier = r.getrandbits(29 if extended else 11)
        self.say((identifier, extended, remote, data))
        if extended:
            head = _field(identifier >> 18, 11) + [1, 1] + _field(identifier & 0x3FFFF, 18) + [int(remote), 0, 0]
        else:
            head = _field(identifier, 11) + [int(remote), 0, 0]
        bits = [0] + head + _field(size, 4) + [b for byte in data for b in _field(byte, 8)]
        bits += _crc15(bits)
        line = []
        run = 0
        for bit in bits:
            run = run + 1 if line and line[-1] == bit else 1
            line.append(bit)
            if run == 5:
                line.append(1 - bit)
                run = 1
        # CRC delimiter, ACK, ACK delimiter, end of frame, intermission.
        for level in line + [1, 0, 1] + 7 * [1] + 3 * [1]:
            if level != self.lines["RX"]:
                self.set(RX=level)
            self.wait(self.bit)
        if r.random() < 0.7:
            self.wait(r.uniform(0, 3000) * US)

    def describe(self):
        return "CAN {} bit/s".format(self.rate)


def _crc8(data):
    crc = 0
    for byte in data:
        for i in range(8):
            mix = (crc ^ byte >> i) & 1
            crc >>= 1
            if mix:
                crc ^= 0x8C
    return crc


class OneWire(Traffic):
    roles = ("DQ",)
    protocol = "1-Wire"

    def setup(self):
        r = self.rng
        self.serials = []
        for _ in range(r.randint(1, 3)):
            serial = bytes([0x28] + [r.getrandbits(8) for _ in range(6)])
            self.serials.append(serial + bytes([_crc8(serial)]))
        self.one = r.uniform(1.5, 10)
        self.zero = r.uniform(60, 90)
        self.slot = self.zero + r.uniform(2, 20)
        self.held = r.uniform(18, 45)  # how long a device holds a 0
        self.pause = r.uniform(300, 8000)

    def low(self, us):
        self.set(DQ=0)
        self.wait(us * US)
        self.set(DQ=1)

    def reset(self):
        self.low(self.rng.uniform(480, 640))
        wait, presence = self.rng.uniform(15, 60), self.rng.uniform(60, 240)
        self.wait(wait * US)
        self.low(presence)
        self.wait((self.rng.uniform(485, 600) - wait - presence) * US)

    def byte(self, value, read=False):
        for i in range(8):
            low = self.one if value >> i & 1 else self.held if read else self.zero
            self.low(low)
            self.wait((self.slot - low) * US)

    def transaction(self):
        r = self.rng
        serial = r.choice(self.serials)
        kind = r.randrange(3)
        if kind == 0:  # Read ROM
            out, back = b"\x33", serial
        elif kind == 1:  # Match ROM, read the scratchpad
            pad = bytes(r.getrandbits(8) for _ in range(8))
            out, back = b"\x55" + serial + b"\xbe", pad + bytes([_crc8(pad)])
        else:  # Skip ROM, convert
            out, back = b"\xcc\x44", b""
        self.say((True, out + back))
        self.reset()
        for value in out:
            self.byte(value)
        for value in back:
            self.byte(value, read=True)
        self.wait(self.pause * r.uniform(0.5, 1.5) * US)


class Ps2(Traffic):
    roles = ("DATA", "CLK")
    protocol = "PS/2"

    def setup(self):
        r = self.rng
        self.rate = r.uniform(10_000, 16_700)
        self.half = CLOCK / self.rate / 2
        self.ahead = r.uniform(5, 25) * US  # DATA before CLK falls
        self.mouse = r.random() < 0.5

    def frame(self, value):
        self.say(value)
        bits = [0] + [value >> i & 1 for i in range(8)]
        bits += [1 ^ (bin(value).count("1") & 1), 1]
        for bit in bits:
            self.wait(self.half - self.ahead)
            self.set(DATA=bit)
            self.wait(self.ahead)
            self.set(CLK=0)
            self.wait(self.half)
            self.set(CLK=1)
        self.wait(self.half)

    def transaction(self):
        r = self.rng
        if self.mouse:  # movement packets
            values = [8 | r.getrandbits(3), r.getrandbits(8), r.getrandbits(8)]
        else:  # keys, some of them extended, pressed then released
            code = r.randint(1, 0x83)
            values = r.choice([[code], [0xF0, code], [0xE0, code], [0xE0, 0xF0, code]])
        for value in values:
            self.frame(value)
            self.wait(r.uniform(150, 600) * US)
        self.wait(r.uniform(2000, 10_000 if self.mouse else 30_000) * US)

    def describe(self):
        return "PS/2 {:.0f} Hz, {}".format(self.rate, "mouse" if self.mouse else "keyboard")


class Nec(Traffic):
    roles = ("OUT",)
    protocol = "NEC"

    def setup(self):
        self.unit = 562.5 * US * self.rng.uniform(0.98, 1.02)
        self.extended = self.rng.random() < 0.4

    def burst(self, units, space):
        jitter = self.rng.uniform(-40, 40) * US  # a demodulator stretches or cuts bursts
        self.set(OUT=0)
        self.wait(units * self.unit + jitter)
        self.set(OUT=1)
        self.wait(space * self.unit - jitter)

    def transaction(self):
        r = self.rng
        start = self.now
        address = r.getrandbits(16) if self.extended else (lambda a: a | (a ^ 0xFF) << 8)(r.getrandbits(8))
        command = r.getrandbits(8)
        frame = address | command << 16 | (command ^ 0xFF) << 24
        self.say(frame)
        self.burst(16, 8)
        for i in range(32):
            self.burst(1, 3 if frame >> i & 1 else 1)
        self.burst(1, 1)
        for _ in range(r.choice([0, 0, 1, 2])):
            start += 192 * self.unit  # 108 ms
            self.now = start
            self.say("repeat")
            self.burst(16, 4)
            self.burst(1, 1)
        self.now = start + 192 * self.unit + r.uniform(0, 40_000) * US


class Usb(Traffic):
    roles = ("D-", "D+")
    idle = {"D+": 0}
    protocol = "USB low speed"

    def place(self):
        first = self.rng.randrange(7)
        pair = [first, first + 1]
        self.rng.shuffle(pair)
        return pair

    def setup(self):
        r = self.rng
        self.host = CLOCK / 1_500_000 * (1 + r.uniform(-0.001, 0.001))
        self.device = CLOCK / 1_500_000 * (1 + r.uniform(-0.01, 0.01))
        self.address = r.randint(1, 127)
        self.every = r.randint(1, 8)
        self.count = 0
        self.toggle = 0
        self.frame = self.now

    def pair(self, minus, plus):
        self.set(**{"D-": minus, "D+": plus})

    def packet(self, data, bit):
        self.say(bytes(data))
        level = 1  # J
        ones = 0
        for byte in b"\x80" + bytes(data):
            for i in range(8):
                one = byte >> i & 1
                level = level if one else 1 - level
                self.pair(level, 1 - level)
                self.wait(bit)
                ones = ones + 1 if one else 0
                if ones == 6:
                    level = 1 - level
                    self.pair(level, 1 - level)
                    self.wait(bit)
                    ones = 0
        self.end(bit)

    def end(self, bit):
        self.pair(0, 0)
        self.wait(2 * bit)
        self.pair(1, 0)
        self.wait(bit)

    @staticmethod
    def token(pid, address, endpoint):
        value = address | endpoint << 7
        crc = 0x1F
        for i in range(11):
            mix = (crc >> 4 ^ value >> i) & 1
            crc = crc << 1 & 0x1F ^ (0x05 if mix else 0)
        crc = int("{:05b}".format(crc ^ 0x1F)[::-1], 2)
        value |= crc << 11
        return bytes([pid, value & 0xFF, value >> 8])

    @staticmethod
    def payload(pid, data):
        crc = 0xFFFF
        for byte in data:
            for i in range(8):
                mix = (crc >> 15 ^ byte >> i) & 1
                crc = crc << 1 & 0xFFFF ^ (0x8005 if mix else 0)
        crc = int("{:016b}".format(crc ^ 0xFFFF)[::-1], 2)
        return bytes([pid]) + bytes(data) + bytes([crc & 0xFF, crc >> 8])

    def transaction(self):
        r = self.rng
        self.now = self.frame
        self.end(self.host)  # keep-alive, every millisecond
        self.count += 1
        if self.count % self.every == 0:
            self.wait(r.uniform(5, 300) * US)
            self.packet(self.token(0x69, self.address, 1), self.host)
            self.wait(4 * self.host)
            if r.random() < 0.3:
                self.packet(b"\x5a", self.device)  # NAK
            else:
                pid = (0xC3, 0x4B)[self.toggle]
                self.toggle ^= 1
                self.packet(self.payload(pid, [r.getrandbits(8) for _ in range(r.choice([3, 4, 8]))]), self.device)
                self.wait(4 * self.host)
                self.packet(b"\xd2", self.host)  # ACK
        self.frame += 1000 * US


# ------------------------------------------------- none of these protocols


class Pwm(Traffic):
    roles = ("OUT",)

    def setup(self):
        self.period = CLOCK / self.log_uniform(200, 200_000)

    def transaction(self):
        duty = self.rng.uniform(0.1, 0.9)
        for _ in range(self.rng.randint(1, 20)):
            self.set(OUT=1)
            self.wait(duty * self.period)
            self.set(OUT=0)
            self.wait((1 - duty) * self.period)


class Servo(Traffic):
    roles = ("OUT",)
    idle = {"OUT": 0}

    def transaction(self):
        width = self.rng.uniform(1000, 2000) * US
        self.set(OUT=1)
        self.wait(width)
        self.set(OUT=0)
        self.wait(20_000 * US - width)


class Manchester(Traffic):
    roles = ("OUT",)

    def setup(self):
        self.half = CLOCK / self.log_uniform(2000, 500_000) / 2

    def transaction(self):
        for _ in range(self.rng.randint(16, 200)):
            bit = self.rng.getrandbits(1)
            for level in (1 - bit, bit):
                self.set(OUT=level)
                self.wait(self.half)
        self.set(OUT=1)
        self.wait(self.rng.uniform(4, 100) * self.half)


class Ws2812(Traffic):
    roles = ("DIN",)
    idle = {"DIN": 0}

    def transaction(self):
        for _ in range(24 * self.rng.randint(1, 30)):
            high = 0.8 if self.rng.getrandbits(1) else 0.4
            self.set(DIN=1)
            self.wait(high * US)
            self.set(DIN=0)
            self.wait((1.25 - high) * US)
        self.wait(self.rng.uniform(300, 5000) * US)


class Sirc(Traffic):
    """Sony's infrared code, a cousin of NEC."""

    roles = ("OUT",)

    def transaction(self):
        start = self.now
        code = self.rng.getrandbits(12)
        for _ in range(3):
            for units in [4] + [1 + (code >> i & 1) for i in range(12)]:
                self.set(OUT=0)
                self.wait(600 * units * US)
                self.set(OUT=1)
                self.wait(600 * US)
            start += 45_000 * US
            self.now = start


class Quadrature(Traffic):
    roles = ("A", "B")

    def setup(self):
        self.step = CLOCK / self.log_uniform(500, 100_000)
        self.phase = 0

    def transaction(self):
        way = self.rng.choice((1, -1))
        for _ in range(self.rng.randint(1, 60)):
            self.phase = (self.phase + way) % 4
            a, b = ((0, 0), (1, 0), (1, 1), (0, 1))[self.phase]
            self.set(A=a, B=b)
            self.wait(self.step * self.rng.uniform(0.7, 1.3))


class I2s(Traffic):
    """Audio: a clock that never stops, a word select, data."""

    roles = ("BCLK", "WS", "SD")

    def setup(self):
        self.half = CLOCK / self.rng.choice([8000, 16000, 44100]) / 64 / 2

    def transaction(self):
        for side in (0, 1):
            for i in range(32):
                levels = {"BCLK": 0, "SD": self.rng.getrandbits(1) if i < 16 else 0}
                if i == 0:
                    levels["WS"] = side
                self.set(**levels)
                self.wait(self.half)
                self.set(BCLK=1)
                self.wait(self.half)


class Noise(Traffic):
    """One to four lines that change at random."""

    roles = ("N0", "N1", "N2", "N3")

    def place(self):
        self.roles = self.roles[: self.rng.randint(1, 4)]
        return super().place()

    def setup(self):
        self.lines = {role: 1 for role in self.roles}
        self.mean = CLOCK / self.log_uniform(500, 100_000)

    def transaction(self):
        self.set(**{self.rng.choice(self.roles): self.rng.getrandbits(1)})
        self.wait(self.rng.expovariate(1 / self.mean) + 10)


class Dht22(Traffic):
    """Humidity sensor on one wire: 40 bits told by the length of the highs."""

    roles = ("DATA",)

    def level(self, level, us):
        self.set(DATA=level)
        self.wait(us * US)

    def transaction(self):
        r = self.rng
        data = [r.randint(0, 3), r.getrandbits(8), r.randint(0, 1), r.getrandbits(8)]
        data.append(sum(data) & 0xFF)
        self.level(0, r.uniform(1000, 5000))
        self.level(1, r.uniform(20, 40))
        self.level(0, 80)
        self.level(1, 80)
        for byte in data:
            for bit in _field(byte, 8):
                self.level(0, 50)
                self.level(1, 70 if bit else 27)
        self.level(0, 50)
        self.level(1, r.uniform(20_000, 100_000))


class Sent(Traffic):
    """SAE J2716 sensor: nibbles told by the time between falling edges."""

    roles = ("OUT",)

    def setup(self):
        self.tick = self.rng.uniform(3, 90) * US

    def transaction(self):
        nibbles = [self.rng.getrandbits(4) for _ in range(7)]
        crc = 5
        for nibble in nibbles[1:] + [0]:
            for i in range(3, -1, -1):
                crc = crc << 1 ^ (0xD if crc >> 3 & 1 else 0)
            crc = (crc ^ nibble) & 0xF
        for ticks in [56] + [12 + n for n in nibbles + [crc]]:
            self.set(OUT=0)
            self.wait(5 * self.tick)
            self.set(OUT=1)
            self.wait((ticks - 5) * self.tick)


class Jtag(Traffic):
    """Scans of random length through the usual states of the TAP."""

    roles = ("TCK", "TMS", "TDI", "TDO")
    idle = {"TCK": 0}

    def setup(self):
        self.half = CLOCK / self.log_uniform(50_000, 4_000_000) / 2

    def clock(self, tms):
        self.set(TMS=tms, TDI=self.rng.getrandbits(1), TDO=self.rng.getrandbits(1))
        self.wait(self.half)
        self.set(TCK=1)
        self.wait(self.half)
        self.set(TCK=0)

    def transaction(self):
        r = self.rng
        head = r.choice([[1, 0, 0], [1, 1, 0, 0]])  # a data or an instruction scan
        for tms in head + [0] * (r.randint(3, 40) - 1) + [1, 1, 0]:
            self.clock(tms)
        self.wait(r.uniform(1, 2000) * US)


KNOWN = (Uart, I2c, Spi, Can, OneWire, Ps2, Nec, Usb)
UNKNOWN = (Pwm, Servo, Manchester, Ws2812, Sirc, Quadrature, I2s, Noise, Dht22, Sent, Jtag)
