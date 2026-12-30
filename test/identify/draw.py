"""Draws buses at random and counts how many are identified.

    python3 draw.py <seed> [known] [unknown] [jobs] [only]

Draws `known` buses of the protocols identify.py knows and `unknown` of
others (100 and 25 by default): the protocol, then everything about the bus
(buses.py) comes from the seed. A bus counts as identified when the
protocol, the role of every pin, the rate (3 %), the frame format or the SPI
mode are right and the data received is exactly what was said; an unknown
bus, when nothing was found. Prints one line per bus and a table.
"""

import random
import sys
import time
from concurrent.futures import ProcessPoolExecutor, as_completed

import buses
import trial


def draws(seed, known, unknown, only=None):
    rng = random.Random(seed)
    names = [rng.choice(buses.KNOWN).__name__ for _ in range(known)] + [rng.choice(buses.UNKNOWN).__name__ for _ in range(unknown)]
    return [(name, "{}/{}".format(seed, i + 1)) for i, name in enumerate(names) if only in (None, name)]


def one(job):
    name, seed = job
    started = time.perf_counter()
    try:
        result = trial.run(name, seed)
    except Exception as error:  # a crash of the host counts as a failure
        result = "{}: {}".format(type(error).__name__, error), name, "", 0
    return (name, seed) + result + (time.perf_counter() - started,)


def main(seed, known=100, unknown=25, jobs=None, only=None):
    results = []
    with ProcessPoolExecutor(jobs and int(jobs)) as pool:
        for future in as_completed([pool.submit(one, job) for job in draws(seed, int(known), int(unknown), only)]):
            results.append(future.result())
            name, draw, wrong, was, said, bus_s, wall_s = results[-1]
            print("{:4} {:12} {} -> {}{}  [{:.2f} s of bus, {:.0f} s]".format("ok" if wrong is None else "FAIL", draw, was, said, "" if wrong is None else " ({})".format(wrong), bus_s, wall_s), flush=True)
    print()
    print("{:12} {:>5} {:>5}  {}".format("bus", "drawn", "right", "bus time, median"))
    for group, title in ((buses.KNOWN, "identified"), (buses.UNKNOWN, "refused")):
        right = total = 0
        for kind in group:
            mine = [r for r in results if r[0] == kind.__name__]
            if mine:
                good = sum(r[2] is None for r in mine)
                times = sorted(r[5] for r in mine)
                print("{:12} {:5} {:5}  {:.2f} s".format(kind.__name__, len(mine), good, times[len(times) // 2]))
                right += good
                total += len(mine)
        if total:
            print("{}: {} of {}".format(title, right, total))
    return all(r[2] is None for r in results)


if __name__ == "__main__":
    sys.exit(0 if main(*sys.argv[1:]) else 1)
