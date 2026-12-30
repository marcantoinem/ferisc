"""First test of ferisc on the demo board: `import demo; demo.main()`.

Needs no wire: a UART transmitter and a receiver run on two state machines
and share uio[0]. The text then goes out on uo[0], for a USB-UART adapter.
"""

import ferisc
import programs
import spare

BAUD = 115_200
TEXT = b"ferisc"


def loopback(chip, text=TEXT, baud=BAUD, pin=0):
    """Sends `text` from SM0 to SM1 over GPIO `pin` (0 to 7)."""
    step_hz = 8 * baud
    chip.load(0, programs.uart_tx)
    chip.load(1, programs.uart_rx)
    idle_high = [ferisc.SET_PINS_1, ferisc.SET_PINDIRS_1]
    chip.setup(0, programs.uart_tx, step_hz, out=pin, set=pin, run=idle_high)
    chip.setup(1, programs.uart_rx, step_hz, in_=pin, jmp=pin)
    chip.start(0, 1)
    received = []
    for start in range(0, len(text), ferisc.FIFO_DEPTH):
        chunk = text[start : start + ferisc.FIFO_DEPTH]
        chip.put(0, chunk)
        # A received byte is at the top of its word.
        received += [word >> 24 for word in chip.get(1, len(chunk))]
    # Give the pin back.
    chip.stop(0, 1)
    chip.exec(0, ferisc.SET_PINDIRS_0)
    return bytes(received)


def failover(chip, text=TEXT * 4, baud=BAUD, pin=0):
    """Sends `text` over GPIO `pin` (0 to 7) from SM0 and its spare copy SM1,
    and stops SM0 in the middle. SM2 feeds the two, SM3 receives."""
    step_hz = 8 * baud
    chip.load(3, programs.uart_rx)
    pair = spare.Pair(chip, 0, 1, feeder=2)
    pair.load(programs.uart_tx, step_hz, out=pin, set=pin, run=[ferisc.SET_PINS_1, ferisc.SET_PINDIRS_1])
    chip.setup(3, programs.uart_rx, step_hz, in_=pin, jmp=pin)
    chip.start(3)
    pair.start()
    pair.put(text[:8])
    received = chip.get(3, 2)
    pair.retire(0)
    for i in range(8, len(text), 4):
        pair.put(text[i : i + 4])
        received += chip.get(3, 4)
    received += chip.get(3, len(text) - len(received))
    pair.rejoin()
    pair.retire(1)
    pair.put(text[:4])  # now from SM0 alone, loaded again
    received += chip.get(3, 4)
    chip.stop(0, 1, 2, 3)
    chip.exec(0, ferisc.SET_PINDIRS_0)
    return bytes([word >> 24 for word in received]) == text + text[:4]


def clock(chip, pin=0, gaps=(60, 6_000, 100)):
    """The shared clock: SM0 pulses GPIO `pin` (0 to 7) at times set from
    now(), SM1 stamps the pulses on the same pin. Returns the gaps between
    the stamps, in cycles, which are the `gaps` asked for, to the cycle, and
    whether a pulse was late. A gap under 7 cycles, the loop of the pulse
    program, comes out late, and the flag says so."""
    full_speed = chip.clk_hz
    chip.load(0, programs.pulse_at)
    chip.load(1, programs.stamp_edges)
    chip.setup(0, programs.pulse_at, full_speed, set=pin, run=[ferisc.SET_PINS_0, ferisc.SET_PINDIRS_1])
    chip.setup(1, programs.stamp_edges, full_speed, in_=pin)
    chip.start(0, 1)
    chip.late()
    t = chip.now() + chip.cycles(0.001)  # 1 ms from now, whatever the SPI does
    times = [t]
    for gap in gaps:
        t += gap
        times.append(t)
    chip.put(0, [x & 0xFFFFFFFF for x in times])
    stamps = chip.get(1, 2 * len(times))  # a rising then a falling edge each
    rises = stamps[0::2]
    late = chip.late(0)
    chip.stop(0, 1)
    chip.exec(0, ferisc.SET_PINDIRS_0)
    measured = [(b - a) & 0xFFFFFFFF for a, b in zip(rises, rises[1:])]
    return measured, bool(late)


def say(chip, text=TEXT, baud=BAUD):
    """Sends `text` on uo[0] (GPIO 8), 8N1."""
    chip.load(2, programs.uart_tx)
    chip.setup(2, programs.uart_tx, 8 * baud, out=8, set=8, run=[ferisc.SET_PINS_1])
    chip.start(2)
    chip.put(2, text)


def main():
    chip = ferisc.connect()
    print("ferisc found, ID 0x{:08X}".format(chip.read(ferisc.ID)))
    wrong = chip.check_link()
    print("SPI link: {} wrong bits".format(wrong))
    received = loopback(chip)
    print("UART loopback on uio[0]: sent {}, received {}".format(TEXT, received))
    survived = failover(chip)
    print("UART with a spare copy, one stopped in the middle: {}".format("whole" if survived else "broken"))
    gaps = (60, 6_000, 100)
    measured, late = clock(chip, gaps=gaps)
    print("pulses at set times, gaps asked {} cycles, measured {}, late: {}".format(list(gaps), measured, late))
    say(chip)
    print("sent {} on uo[0] at {} baud".format(TEXT, BAUD))
    passed = wrong == 0 and received == TEXT and survived and measured == list(gaps) and not late
    print("PASS" if passed else "FAIL")
    return passed
