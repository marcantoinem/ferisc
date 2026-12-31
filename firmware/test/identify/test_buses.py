"""The traffic of buses.py read by sigrok, which knows nothing of ferisc.

    pytest test_buses.py        (needs sigrok-cli: nix develop .#sim)

For each protocol, several buses drawn at random are recorded without the
chip and given to sigrok's decoder: it must read what the bus says it sent.
So the draws of draw.py are of the real protocols.
"""

import random
import re
import subprocess

import pytest

import buses

SEEDS = range(6)


def levels(bus, seconds):
    """The 8 GPIOs sampled at `RATE`, one byte per sample."""
    end = int(seconds * buses.CLOCK)
    edges = bus.until(end)
    step = 5  # 12 MHz
    out = bytearray()
    for (at, state), (then, _) in zip(edges, edges[1:] + [(end, 0)]):
        out.extend(bytes([state]) * max(0, min(end, then) // step - len(out)) if at < end else b"")
    return bytes(out), buses.CLOCK // step


def sigrok(tmp_path, bus, seconds, decoder, annotations):
    data, rate = levels(bus, seconds)
    path = tmp_path / "bus.bin"
    path.write_bytes(data)
    result = subprocess.run(
        ["sigrok-cli", "-I", "binary:numchannels=8:samplerate={}".format(rate), "-i", str(path), "-P", decoder, "-A", annotations],
        capture_output=True, text=True, check=True,
    )
    return [line.split(": ", 1)[-1] for line in result.stdout.splitlines()]


def drawn(kind, seed):
    return kind(random.Random("sigrok {}".format(seed)))


def said(bus):
    return [item for _, item in bus.sent]


def same_start(got, want, least):
    n = min(len(got), len(want))
    assert n >= least, (len(got), len(want))
    # The recording ends inside the last item.
    assert got[: n - 1] == want[: n - 1]


@pytest.mark.parametrize("seed", SEEDS)
def test_uart(tmp_path, seed):
    bus = drawn(buses.Uart, seed)
    parity = {None: "none", 0: "even", 1: "odd"}[bus.parity]
    decoder = "uart:rx={}:baudrate={}:data_bits={}:parity={}:stop_bits={}.0:format=hex".format(bus.pins["TX"], bus.baud, bus.data, parity, bus.stop)
    got = sigrok(tmp_path, bus, 400 / bus.baud + 0.01, decoder, "uart=rx-data:rx-warning:rx-parity-err")
    same_start([int(x, 16) for x in got], said(bus), 5)


@pytest.mark.parametrize("seed", SEEDS)
def test_i2c(tmp_path, seed):
    bus = drawn(buses.I2c, seed)
    got = []
    start = 0
    for line in sigrok(tmp_path, bus, 0.02, "i2c:scl={SCL}:sda={SDA}".format(**bus.pins), "i2c=start:repeat-start:ack:nack:address-read:address-write:data-read:data-write"):
        if line.startswith("Start"):
            start = 1
        elif line in ("ACK", "NACK"):
            got[-1][2] = line == "ACK"
        elif ":" in line:
            name, value = line.split(": ")
            value = int(value, 16)
            if name.startswith("Address"):
                value = value << 1 | (name == "Address read")
            got.append([start, value, None])
            start = 0
    same_start([tuple(g) for g in got], said(bus), 10)


@pytest.mark.parametrize("seed", SEEDS)
def test_spi(tmp_path, seed):
    bus = drawn(buses.Spi, seed)
    bus.half = max(bus.half, 15)  # 2 MHz: 6 samples per bit
    two = "MISO" in bus.pins
    decoder = "spi:clk={SCK}:mosi={MOSI}:cs={CS}".format(**bus.pins) + (":miso={}".format(bus.pins["MISO"]) if two else "")
    decoder += ":cpol={}:cpha={}".format(bus.mode >> 1, bus.mode & 1)
    out = sigrok(tmp_path, bus, 0.02, decoder, "spi=mosi-transfer")
    same_start([bytes.fromhex(x) for x in out], [item[0] for item in said(bus)], 5)
    if two:
        bus = drawn(buses.Spi, seed)
        bus.half = max(bus.half, 15)
        back = sigrok(tmp_path, bus, 0.02, decoder, "spi=miso-transfer")
        same_start([bytes.fromhex(x) for x in back], [item[1] for item in said(bus)], 5)


@pytest.mark.parametrize("seed", SEEDS)
def test_can(tmp_path, seed):
    bus = drawn(buses.Can, seed)
    bus.remote = 0  # this decoder reads data after a remote frame's length
    decoder = "can:can_rx={}:nominal_bitrate={}:sample_point=50".format(bus.pins["RX"], round(bus.rate))
    lines = sigrok(tmp_path, bus, 0.04, decoder, "can=sof:id:ext-id:full-id:rtr:data:crc-sequence:ack-slot:warnings")
    assert not [x for x in lines if "rror" in x or "arning" in x], lines
    got = []
    for line in lines:
        number = re.search(r": (\d+) \(0x", line) or re.search(r"0x([0-9a-f]+)", line)
        if line.startswith("Start of frame"):
            got.append([None, False, False, b""])
        elif line.startswith("Identifier:"):
            got[-1][0] = int(number.group(1))
        elif line.startswith("Full Identifier"):
            got[-1][0] = int(number.group(1))
            got[-1][1] = True
        elif "remote frame" in line:
            got[-1][2] = True
        elif line.startswith("Data byte"):
            got[-1][3] += bytes([int(re.search(r"0x([0-9a-f]+)", line).group(1), 16)])
        elif line.startswith("ACK slot"):
            assert "ACK slot: ACK" in line
    same_start([tuple(g) for g in got], said(bus), 5)


@pytest.mark.parametrize("seed", SEEDS)
def test_onewire(tmp_path, seed):
    bus = drawn(buses.OneWire, seed)
    lines = sigrok(tmp_path, bus, 0.1, "onewire_link:owr={}".format(bus.pins["DQ"]), "onewire_link=reset:presence:bit:warnings")
    got = []
    for line in lines:
        if line.startswith("Reset"):
            got.append([])
        elif line.startswith("Bit"):
            got[-1].append(int(line.split(": ")[1]))
        elif line.startswith("Presence"):
            assert line.endswith("true")
        else:
            raise AssertionError(line)
    assert all(len(bits) % 8 == 0 for bits in got[:-1])
    got = [(True, bytes(sum(b << k for k, b in enumerate(bits[i : i + 8])) for i in range(0, len(bits), 8))) for bits in got]
    same_start(got, said(bus), 3)


@pytest.mark.parametrize("seed", SEEDS)
def test_ps2(tmp_path, seed):
    bus = drawn(buses.Ps2, seed)
    lines = sigrok(tmp_path, bus, 0.2, "ps2:clk={CLK}:data={DATA}".format(**bus.pins), "ps2=word:parity-ok:parity-err")
    assert not [x for x in lines if "error" in x]
    same_start([int(x.split(": ")[1], 16) for x in lines if x.startswith("Data")], said(bus), 5)


@pytest.mark.parametrize("seed", SEEDS)
def test_nec(tmp_path, seed):
    bus = drawn(buses.Nec, seed)
    lines = sigrok(tmp_path, bus, 0.8, "ir_nec:ir={}:polarity=active-low".format(bus.pins["OUT"]), "ir_nec=addr:cmd:repeat-code:warnings")
    got = []
    for line in lines:
        if line.startswith("Address"):
            got.append(int(line.split("0x")[1][:2], 16))
        elif line.startswith("Command"):
            got[-1] = got[-1], int(line.split("0x")[1][:2], 16)
        elif "epeat" in line:
            got.append("repeat")
    want = [w if w == "repeat" else (w & 0xFF, w >> 16 & 0xFF) for w in said(bus)]
    if bus.extended:
        # This decoder refuses 16-bit addresses.
        got, want = ([x for x in side if x == "repeat"] + [None] for side in (got, want))
    same_start(got, want, 1 if bus.extended else 3)


@pytest.mark.parametrize("seed", SEEDS)
def test_usb(tmp_path, seed):
    bus = drawn(buses.Usb, seed)
    stack = "usb_signalling:dp={D+}:dm={D-}:signalling=low-speed,usb_packet".format(**bus.pins)
    lines = sigrok(tmp_path, bus, 0.05, stack, "usb_packet=packet-in:packet-data0:packet-data1:packet-ack:packet-nak:packet-invalid:crc5-err:crc16-err")
    want = []
    for packet in said(bus):
        name = {0x69: "IN", 0xC3: "DATA0", 0x4B: "DATA1", 0xD2: "ACK", 0x5A: "NAK"}[packet[0]]
        if name == "IN":
            name += " ADDR {} EP 1".format(packet[1] & 0x7F)
        elif name.startswith("DATA"):
            name += " [ {} ]".format(" ".join("{:02X}".format(b) for b in packet[1:-2]))
        want.append(name)
    same_start(lines, want, 5)
