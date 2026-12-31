"""Smoke test of the Tiny Tapeout interface, run on RTL and on the IHP gate netlist.

It talks to ferisc through the host SPI pins only, so it exercises the same
path as the demo board: reset state, the ID register, program load, and one
instruction executed through EXEC.
"""

import os

import cocotb
from cocotb.clock import Clock
from cocotb.triggers import ClockCycles, Timer

SCK, CSN, MOSI = 0, 1, 2
# The SDF runs (chip/test/sdf) set the clock period with FERISC_CLK_PS.
CLK_PS = int(os.environ.get("FERISC_CLK_PS", "16000"))  # ~60 MHz
SCK_HALF_NS = (CLK_PS + 1) // 2 / 1000  # SCK half period: SCK runs as fast as the system clock
SCK_SKEW_NS = 3  # SCK edges fall between the edges of the system clock

REG_CTRL = 0x20
REG_ID = 0x26
REG_PINCTRL0 = 0x33
REG_EXEC0 = 0x44
ID_VALUE = 0x4652000C


def host_pins(dut, sck, csn, mosi):
    other = int(dut.ui_in.value) & ~0b111
    dut.ui_in.value = other | sck << SCK | csn << CSN | mosi << MOSI


async def spi_byte(dut, out, half):
    """One byte, MSB first. MISO is sampled just before each rising edge of
    SCK: what the chip launched on the previous one."""
    got = 0
    for bit in range(7, -1, -1):
        mosi = (out >> bit) & 1
        host_pins(dut, 0, 0, mosi)
        await Timer(round(half * 1000), unit="ps")
        got = got << 1 | (int(dut.uo_out.value) >> 7)
        host_pins(dut, 1, 0, mosi)
        await Timer(round(half * 1000), unit="ps")
    return got


async def transaction(dut, write, addr, words, half=SCK_HALF_NS):
    await ClockCycles(dut.clk, 1)
    await Timer(SCK_SKEW_NS, unit="ns")
    host_pins(dut, 0, 0, 0)
    await Timer(round(half * 1000), unit="ps")
    await spi_byte(dut, (0x80 if write else 0) | addr, half)
    if not write:
        await spi_byte(dut, 0, half)  # dummy edges
    result = []
    for word in words:
        value = 0
        for shift in (24, 16, 8, 0):
            value = value << 8 | await spi_byte(dut, (word >> shift) & 0xFF, half)
        result.append(value)
    host_pins(dut, 0, 0, 0)
    await Timer(round(half * 1000), unit="ps")
    host_pins(dut, 0, 1, 0)
    await ClockCycles(dut.clk, 5)
    return result


async def reset(dut):
    cocotb.start_soon(Clock(dut.clk, CLK_PS, unit="ps", period_high=CLK_PS // 2).start())
    dut.ena.value = 1
    dut.ui_in.value = 1 << CSN
    dut.uio_in.value = 0
    dut.rst_n.value = 0
    await ClockCycles(dut.clk, 5)
    dut.rst_n.value = 1
    await ClockCycles(dut.clk, 5)


@cocotb.test()
async def reset_and_id(dut):
    await reset(dut)
    assert int(dut.uio_oe.value) == 0, "bidirectional pins start as inputs"
    assert int(dut.uio_out.value) == 0
    assert int(dut.uo_out.value) & 0x7F == 0
    (ident,) = await transaction(dut, False, REG_ID, [0])
    assert ident == ID_VALUE, hex(ident)
    (ctrl,) = await transaction(dut, False, REG_CTRL, [0])
    assert ctrl == 0
    # Slower hosts, with SCK unrelated to the system clock.
    for half in (9, 11, 13, 29, 50):
        (ident,) = await transaction(dut, False, REG_ID, [0], half)
        assert ident == ID_VALUE, (half, hex(ident))


@cocotb.test()
async def program_and_exec(dut):
    await reset(dut)
    program = [0xE081, 0xA042, 0x0001]  # set pindirs, 1 / nop / jmp 1
    await transaction(dut, True, 0x00, program)
    assert await transaction(dut, False, 0x00, [0, 0, 0]) == program

    # SET group: GPIO 3, one pin. Drive it out and high through EXEC.
    await transaction(dut, True, REG_PINCTRL0, [3 << 9 | 1 << 13])
    await transaction(dut, True, REG_EXEC0, [0xE081])  # set pindirs, 1
    await transaction(dut, True, REG_EXEC0, [0xE001])  # set pins, 1
    assert int(dut.uio_oe.value) == 0b1000
    assert int(dut.uio_out.value) == 0b1000
