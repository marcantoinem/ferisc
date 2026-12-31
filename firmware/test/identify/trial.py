"""One draw: a bus nobody told the chip about, identified on the RTL.

    python3 trial.py <seed> <class name>     one bus, with a log
"""

import random
import sys
import time as wall

import buses
import sim

import identify


def run(name, seed, log=None, **options):
    """Returns (right, what the bus was, what identify said, seconds of bus time)."""
    rng = random.Random("{}:{}".format(seed, name))
    bus = getattr(buses, name)(rng)
    chip = sim.connect(bus, **options)
    try:
        if log:
            log("{} on {}".format(bus.describe(), bus.pins))
        found = identify.identify(chip, log=log)
        verdict = judge(bus, found)
        if chip.link.driven:
            verdict = "the chip drove the bus"
        return verdict, bus.describe(), "; ".join(map(repr, found)) or "nothing", chip.link.cycle / buses.CLOCK
    finally:
        chip.link.close()


def judge(bus, found):
    """None if the answer is right, else what is wrong with it."""
    if bus.protocol is None:
        return "should have found nothing" if found else None
    if not found:
        return "not identified"
    if len(found) != 1 or found[0].protocol != bus.protocol:
        return "wrong protocol"
    got = found[0]
    pins = dict(got.pins)
    items = list(got.items)
    if bus.protocol == "SPI":
        # Which data line is MOSI cannot be seen from the outside.
        a, b = pins.pop("data A"), pins.pop("data B", None)
        if a != bus.pins["MOSI"]:
            a, b = b, a
            items = [(second, first) for first, second in items]
        pins["MOSI"] = a
        if b is not None:
            pins["MISO"] = b
        if got.detail != "mode {}".format(bus.mode):
            return "wrong mode"
    if pins != bus.pins:
        return "wrong pins"
    if bus.protocol == "UART" and got.detail != bus.format:
        return "wrong frame format"
    rate = getattr(bus, "baud", None) or getattr(bus, "rate", None)
    if rate and (got.rate is None or abs(got.rate / rate - 1) > 0.03):
        return "wrong rate"
    # What it received is what was said, without a hole.
    sent = [item for _, item in bus.sent]
    n = len(items)
    if not n or not any(sent[i : i + n] == items for i in range(len(sent) - n + 1)):
        return "wrong data: {}".format(items[:3])
    return None


if __name__ == "__main__":
    started = wall.perf_counter()
    for part in run(sys.argv[2], sys.argv[1], log=print):
        print(part)
    print("{:.1f} s".format(wall.perf_counter() - started))
