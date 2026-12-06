# ferisc

[![ci](../../actions/workflows/ci.yaml/badge.svg)](../../actions/workflows/ci.yaml)

## Development

ferisc is a programmable protocol engine for the Jane Street protocol
emulator ASIC competition: four state machines run protocol programs (UART,
SPI, I2C, ...) loaded by the host over SPI. The ISA, pin map and register map
are in [docs/architecture.md](docs/architecture.md). Programs are Rust
functions compiled to ferisc machine code, see
[docs/frontend.md](docs/frontend.md).

| Path | Content |
| --- | --- |
| `src/sm.spade` | One state machine: decode, shift registers, pins, stalls |
| `src/core.spade` | Four state machines, program memory, FIFOs, IRQ flags, register map |
| `src/host.spade` | Host SPI port, system clock side |
| `src/ferisc_spi.sv` | Host SPI port, the flops that SCK clocks |
| `src/ferisc_ram.sv` | Program memory SRAM wrapper and latch storage for the FIFOs (`src/ram.spade` wraps it) |
| `librelane_plugin_sram_pdn.py`, `odb_stripes.py` | Power stripes over the program memory macros: the `Project.ExtendPowerStripes` step of the [Tiny Tapeout SRAM example](https://github.com/TinyTapeout/ttihp-cmos5l-sram-example), unchanged |
| `crates/ferisc` | Host side: ISA, Rust frontend (`#[ferisc::program]`), protocol programs, text assembler |
| `crates/ferisc-macros` | Procedural macros of the Rust frontend |
| `src/harness.rs` | Cycle-level harness that speaks the host protocol |
| `tests/integration.rs` | Whole-chip tests: UART TX/RX, SPI master, FIFOs and their FDEBUG flags, IRQs and `jmp pin` on an IRQ flag |
| `tests/coder.rs` | Line coder against the reference model in `src/coder.rs`: CAN and USB low-speed framing, both directions |
| `tests/protocols.rs` | The programs of `ferisc::programs` on the whole chip: CAN node (transmitter and acknowledging receiver), USB low-speed data packets, HDLC frames |
| `tests/ethernet.rs` | 10BASE-T at 60 MHz: the transmitter's line against 802.3, link pulses, the receiver on generated lines with clock drift, transmitter to receiver |
| `test/` | cocotb smoke test, also run on the gate-level netlist |
| `test/lockstep/` | Random-traffic comparison of the latch memories against the flop memories, or against another build |

```sh
nix develop .#sim  # Light shell: Spade, Verilator, Icarus, cocotb, Rust
make test          # Frontend and assembler tests, whole-chip Rust/Marlin tests
make tt-test       # Test the Tiny Tapeout interface with cocotb/Icarus
make tt-lockstep   # Compare the ASIC (latch) and FPGA (flop) memories cycle by cycle
make waveform      # Open build/ferisc.vcd in Surfer
make tt-sources    # Compile Spade and export src/ferisc.sv for Tiny Tapeout
```

The `sim` shell is what CI uses. The default shell (`nix develop`) adds the
full physical-design toolchain below.

## ASIC tools and CI

```sh
librelane --version
```

The default development shell also supplies the full LibreLane toolchain.
The target PDK is **ihp-sg13cmos5l**, not SG13G2. CI uses Tiny Tapeout's
[tt-gds-action at the ttihp27a shuttle tag](https://github.com/TinyTapeout/tt-gds-action/tree/ttihp27a),
which takes tt-support-tools from its main branch and installs the PDK with ciel.
The PDK is installed separately; entering the shell does not download it. For a
matching local setup:

```sh
git clone https://github.com/TinyTapeout/tt-support-tools tt
pip install ciel==3.3.0
PDK_ROOT="$PWD/pdk" ciel enable --pdk ihp-sg13cmos5l e73adb4045731ddec21634146d536380057f6a26
make gds
```

`make gds` compiles Spade, generates the tile configuration, and runs LibreLane.
It uses `./pdk` unless `PDK_ROOT` is set. Each run gets a timestamped directory
under `runs/`, with GDS and signoff reports in `final/`. Set `RUN_TAG` to choose
a run name; existing runs are preserved. GitHub CI also packages the submission.
On a pull request, the label `gds` runs the layout and the gate-level
simulation in CI; the label `precheck` also runs the Tiny Tapeout precheck,
which takes several hours. A manual run has a checkbox for the precheck.

After hardening, run the Tiny Tapeout layout precheck and gate-level simulation
against that run:

```sh
make gds-check RUN_DIR=runs/<tag>
```

## PYNQ-Z2

The separate `pynq_top` in `src/fpga.spade` uses a 125 MHz board oscillator
and a 200 MHz generated core clock.

```sh
make project     # Compile Spade and create the Vivado project
make gui         # Create the project and open it in Vivado
make bitstream   # Synthesize, implement, check timing, and write the bitstream
make hardware    # Discover the connected xc7z020 over JTAG
make program     # Build and program the connected FPGA (volatile)
```

Licensed under [Apache-2.0](LICENSE).
