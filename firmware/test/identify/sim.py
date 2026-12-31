"""The host files of the demo board on the simulated chip, at full speed.

`firmware/ferisc.py` and `firmware/identify.py` run unchanged. Their SPI link is a
pipe to `server.cpp`, which runs the RTL (Verilator) and plays
the traffic of a bus of `buses.py` on GPIO 0 to 7. SCK is 10 MHz, and each
transaction costs the host `OVERHEAD_US` more, for the time MicroPython
needs around it.
"""

import os
import struct
import subprocess
import sys
import time
from types import ModuleType, SimpleNamespace

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
sys.path.insert(0, os.path.join(ROOT, "firmware"))

# What firmware/ferisc.py imports on the board, for the PIO link not used here.
sys.modules["rp2"] = ModuleType("rp2")
sys.modules["rp2"].PIO = SimpleNamespace(OUT_LOW=0, OUT_HIGH=0, SHIFT_LEFT=0)
sys.modules["rp2"].asm_pio = lambda **_: lambda f: f
sys.modules["machine"] = ModuleType("machine")
sys.modules["machine"].Pin = None

import ferisc  # noqa: E402

CLOCK = 60_000_000
SCK_HALF = 3  # 10 MHz: half periods of the clock per half period of SCK
OVERHEAD_US = 60
SERVER = os.path.join(ROOT, "firmware/test/identify/sim_build/server")


class SimLink:
    """The link of `ferisc.Ferisc`, and the clock of `time`."""

    def __init__(self, bus, overhead_us=OVERHEAD_US):
        self.server = subprocess.Popen([SERVER], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=ROOT)
        self.overhead = round(overhead_us * CLOCK / 1e6)
        self.bus = bus
        self.sent = 0  # traffic given to the server up to this cycle
        self.cycle = 0
        self.driven = 0
        self._send(b"S" + struct.pack("<I", SCK_HALF), 0)
        time.ticks_ms = lambda: self.cycle * 1000 // CLOCK
        time.ticks_diff = lambda a, b: a - b

    def _send(self, request, words):
        # Traffic for longer than any transaction lasts.
        horizon = self.cycle + 100_000
        if horizon > self.sent:
            edges = self.bus.until(horizon + 100_000)
            self.sent = horizon + 100_000
            if edges:
                self.server.stdin.write(b"E" + struct.pack("<I", len(edges)) + b"".join(struct.pack("<QB", *e) for e in edges))
        self.server.stdin.write(request)
        self.server.stdin.flush()
        reply = self.server.stdout.read(4 * words + 9)
        if len(reply) != 4 * words + 9:
            raise RuntimeError("server stopped")
        self.cycle, self.driven = struct.unpack("<QB", reply[4 * words :])
        return struct.unpack("<%dI" % words, reply[: 4 * words])

    def _host_busy(self):
        self._send(b"T" + struct.pack("<I", self.overhead), 0)

    def write(self, addr, words):
        self._host_busy()
        self._send(b"W" + struct.pack("<II%dI" % len(words), addr, len(words), *words), 0)

    def read(self, addr, count):
        self._host_busy()
        return self._send(b"R" + struct.pack("<II", addr, count), count)

    def close(self):
        self.server.stdin.close()
        self.server.wait()


def connect(bus, **options):
    chip = ferisc.Ferisc(SimLink(bus, **options))
    assert chip.read(ferisc.ID) == ferisc.ID_VALUE
    return chip
