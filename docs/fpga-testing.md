# Test ferisc on a PYNQ-Z2

Start with a powered PYNQ-Z2 and a USB data cable plugged into PROG/UART.
You can build the standard image and check FPGA startup over USB alone.
To run a program on state machine 0 (SM0), choose the test that fits your setup.

- **Fresh checkout and an SPI host** — [send commands over Pmod JA](#3-send-the-test-program-over-spi). The standard image waits for commands, so the LEDs can stay dark after programming.
- **Original test machine and USB only** — [run the saved self-test](#4-repeat-the-usb-only-test). This is how we collected the eight samples below.

We used Vivado 2025.1 on 31 December 2026. Both images passed timing at
62.5 MHz. The USB self-test recorded **46 changes** between the two
expected LED patterns. We verified startup on the standard image separately.

## 1. Find the board and program it

Put Vivado and Spade on your path. From the repository root, run

```sh
make hardware
```

Look for one JTAG target and one `xc7z020`. Our board appeared as
`xc7z020_1` alongside `arm_dap_0`. If Vivado finds no target, check
board power and the USB data cable before rebuilding.

```sh
make program
```

This builds `chip/build/pynq_z2.bit` and loads it into volatile FPGA
memory. If you already have the bitstream, open Vivado Hardware Manager,
connect to the target, and select **Program Device** on the XC7Z020.
The board loses this configuration when you turn off the power.

**Recorded startup** from `chip/build/check/default62-hardware.log`

```text
INFO: [Labtools 27-3164] End of startup status: HIGH
INFO: [Labtools 27-1434] Device xc7z020 (JTAG device index = 1) is programmed with a design that has no supported debug core(s) in it.
Loaded ../pynq_z2.bit DONE=1
```

`DONE=1` means the FPGA finished configuration. The message about debug
cores is normal for [the standard design](../chip/src/fpga.spade).
Only the saved test image has a Virtual Input/Output (VIO) probe.

**If Vivado reports a GLIBC_PRIVATE error on Nix**, the original host
needed this Tcl line before launching build jobs or connecting to the
hardware server. It removes the conflicting library path for child processes
in that Vivado session.

```tcl
set env(LD_LIBRARY_PATH) [join [lsearch -all -inline -not -glob [split $env(LD_LIBRARY_PATH) :] *nix-ld*] :]
```

## 2. Check the clock and timing

Open `chip/build/vivado/timing_summary.rpt`. In **Clock Summary**, find
`clk_out1_clk_wiz_core`. Its period should be 16 ns (62.5 MHz).
In **Design Timing Summary**, check that both WNS (setup) and WHS (hold)
are nonnegative and that no endpoints failed.

| Recorded build | WNS | WHS | Failed setup / hold endpoints |
| --- | ---: | ---: | ---: |
| Standard image | +0.741 ns | +0.142 ns | 0 / 0 |
| USB self-test (`chip/build/check/test62.timing`) | +3.546 ns | +0.048 ns | 0 / 0 |

The first 200 MHz build missed setup timing by 6.748 ns. For the self-test
we changed the clock divider after routing. The [current project](../chip/fpga/project.tcl)
asks the Clocking Wizard to generate 62.5 MHz from the 125 MHz oscillator
before synthesis.

## 3. Send the test program over SPI

The USB self-test sent the commands below through an SPI controller inside
the FPGA. To try the same sequence on the standard image, connect a 3.3 V
SPI host to Pmod JA and share ground. **We haven't tested this external
connection.** Check the [pin assignments](../chip/fpga/pynq_z2.xdc) before wiring.

| JA pin | FPGA pin | Signal | Direction at the FPGA |
| --- | --- | --- | --- |
| 1 | Y18 | SCK | Input |
| 2 | Y19 | CS, active low | Input |
| 3 | Y16 | MOSI | Input |
| 4 | Y17 | MISO | Output |

Start with a slow [mode 0 transfer](host-interface.md), single lane,
most significant bit first. Use one transaction per row. Hold CS low for
the whole transfer and leave it high for at least four core clocks (64 ns)
between rows. All values in the table are hexadecimal.

For a read, send the command byte, eight dummy clocks, then clock out
32 bits. For example, send `26 00 00 00 00 00` and check the last four
received bytes for `46 52 00 0C`. If the ID is wrong, check CS and the
dummy byte before continuing. A write takes one command byte and a 32-bit word.

| Command | Register | Write value or expected readback |
| --- | --- | --- |
| `26` | Read ID | `4652000C` |
| `21` | Read FSTAT | `0F000F00` (all FIFOs empty after reset) |
| `80` | Write INSTR[0] | `0000FF05` |
| `81` | Write INSTR[1] | `0000FF0A` |
| `00` | Read INSTR[0] | Low 16 bits equal `FF05` |
| `01` | Read INSTR[1] | Low 16 bits equal `FF0A` |
| `B3` | Write PINCTRL[0] | `00009000` maps SET to GPIO 8–11 |
| `B1` | Write EXECCTRL[0] | `00000100` loops over addresses 0 and 1 |
| `B0` | Write CLKDIV[0] | `0000FFFF` gives 65,536 clocks per step |
| `A0` | Write CTRL | `00000001` enables SM0 |

**Expected output.** The four LED signals should alternate between
`0101` and `1010`. Each [SET instruction](isa.md) takes one step plus
31 delay steps, so the interval is `32 × 65,536 / 62,500,000 ≈ 33.55 ms`.
That can be hard to follow by eye. The self-test counts each direct
change from one pattern to the other, even between JTAG reads.

## 4. Repeat the USB-only test

Use this route if you have the original files in `chip/build/check`.
Git ignores that directory. A fresh checkout can still use the capture
below to interpret the expected results.

From the repository root, check that all four files exist before running Vivado.

```sh
cd chip/build/check
ls hw.tcl test62.bit test.ltx ../pynq_z2.bit
vivado -mode batch -source hw.tcl -tclargs test62.bit ../pynq_z2.bit
```

The script checks for the original JTAG cable (`1234-tulA`) and loads
`test62.bit` with its probe definitions from `test.ltx`. The controller
runs the ten commands once after reset. SM0 keeps looping while Vivado
reads the 128-bit probe eight times over JTAG.

On success the script reloads the standard image. If it stops early,
repeat step 1 to restore it.

### Read the capture

Here is the first sample from `chip/build/check/hardware.log`, split into
fields from left to right.

| ID | FSTAT | INSTR[0] | INSTR[1] | Transitions | Commands completed | LED signals | Padding and reset |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `4652000c` | `0f000f00` | `ff05` | `ff0a` | `0012` | `a` | `5` | `00` |

Compare the first four fields against the SPI table. Look for `a` (ten
commands complete) and a final byte of `00` (reset low). The count should
advance. Its starting value depends on when Vivado takes the first sample.

```text
INFO: [Labtools 27-2302] Device xc7z020 (JTAG device index = 1) is programmed with a design that has 1 VIO core(s).
Loaded test62.bit DONE=1
Probes check_spi/results
SAMPLE 4652000c0f000f00ff05ff0a0012a500
SAMPLE 4652000c0f000f00ff05ff0a0018a500
SAMPLE 4652000c0f000f00ff05ff0a001faa00
SAMPLE 4652000c0f000f00ff05ff0a0026a500
SAMPLE 4652000c0f000f00ff05ff0a002ca500
SAMPLE 4652000c0f000f00ff05ff0a0033aa00
SAMPLE 4652000c0f000f00ff05ff0a003aa500
SAMPLE 4652000c0f000f00ff05ff0a0040a500
```

**Recorded result.** All eight reads matched the expected ID, FIFO flags
and instructions. All ten commands completed and reset stayed low.
Samples 3 and 6 caught pattern `A`. The other six caught `5`.
The counter went from `0x0012` (18) to `0x0040` (64), a difference of 46.

### What remains unverified

The probe sampled internal GPIO signals. We didn't measure LED voltages,
test the maximum external SPI rate, or run the full protocol suite on the board.

The standard build's `chip/build/vivado/drc.rpt` flags the non-dedicated
SPI clock route (`PLCK-12`) and the absence of a PS7 block (`ZPS7-1`).
It also flags asynchronous reset on registers that drive block RAM inputs
(`REQP-1840`). The readback test ran after reset, so memory integrity
during reset remains an open question.
