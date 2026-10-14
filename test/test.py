"""Exercise the same external interface on RTL and the IHP gate netlist."""

import cocotb
from cocotb.triggers import Timer


async def tick(dut):
    dut.clk.value = 0
    await Timer(10, unit="ns")
    dut.clk.value = 1
    await Timer(10, unit="ns")


def check_outputs(dut, gpio):
    assert int(dut.uo_out.value) == gpio
    assert int(dut.uio_out.value) == 0
    assert int(dut.uio_oe.value) == 0, "bidirectional pins must remain inputs"


@cocotb.test()
async def startup_and_reset(dut):
    # The ROM's initial UP instruction must restart after each synchronous reset.
    # Its long repeat loop keeps the four GPIOs high throughout this smoke test.
    dut.ena.value = 1
    for inputs in (0x00, 0xFF, 0xA5):
        dut.ui_in.value = inputs
        dut.uio_in.value = inputs ^ 0xFF
        dut.rst_n.value = 0
        for _ in range(3):
            await tick(dut)
            check_outputs(dut, 0)
        dut.rst_n.value = 1
        for _ in range(64):
            await tick(dut)
            check_outputs(dut, 0x0F)
