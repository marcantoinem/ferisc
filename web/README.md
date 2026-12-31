# ferisc in the browser

A simulator that runs in a web page, to write a ferisc program and test it
while it is written, and to see how the chip works, cycle by cycle.

The page is built around a **test**: from reset, load the programs, send
what the host and the board send, run for a while, check what the pins and
the RX FIFOs give. With **Live** on, the test runs again each time the
program or the test changes, so the waveforms and the checks follow the
code as it is typed.

- **The chip is the real RTL.** `chip/sv/ferisc.sv` (from the Spade sources),
  `chip/sv/ferisc_ram.sv` and `chip/sv/ferisc_spi.sv` go through Verilator, and
  emscripten compiles the model to WebAssembly (`sim/`). Only
  `sim/sim_top.sv` is added: it instantiates `tt_um_marcantoinem_ferisc`
  unchanged and brings out read-only probes (PC, X, Y, ISR, OSR, counters,
  instruction register and stall of each state machine, the IRQ flags,
  `FSTAT`) for the debugger. The program memory uses the behavioural model
  of `ferisc_imem`, as the Rust tests do.
- **The host is the board's host.** `core/src/host/` loads programs and
  talks to the chip only through the SPI protocol of
  `docs/host-interface.md`, a port of `chip/harness`, at SCK = clk / 8.
  Its transactions show on the host rows of the waveforms (Signals).
- **The logic is Rust.** `core/` is one crate compiled to
  `wasm32-unknown-unknown`: the assembler, the SPI host, the board, the
  test bench, the protocol decoders and devices, the console and the
  examples. It drives the chip through the chip's C API. The JavaScript
  keeps the DOM, the editor and the canvas.
- **Rust programs are built by cargo.** A state machine's program is Rust,
  with the frontend (`#[program]` functions and a call such as `tx(8)`),
  or assembly. Rust builds with the real cargo and rustc on the build
  server (`server/`, below), so every Rust feature works and the errors are
  rustc's. Assembly builds in the page (the project's assembler, in
  `core/`). Without
  a server (a static host), the Rust examples still load as the macro built
  them into the page, as long as they are not edited; to change one, switch
  it to assembly (the listing keeps the program). Most examples are the
  source of `ferisc::programs`, so they are the code the whole-chip tests
  run.
- **The board** around the chip (`sim/sim.cpp`): each pad the chip does not
  drive reads a pull-up, a low level, another GPIO's output (loopback), an
  open-drain bus shared with other pads (I2C), or a square wave; a device
  of the page can also play a wave on it (`sim_pad_wave`).

## Build and run

```sh
nix develop .#web -c make web-test   # chip/sv/ferisc.sv, web/dist, then every test
make -C web serve                    # http://localhost:8000
```

`make -C web` needs `verilator`, `em++`, and `cargo` with the
`wasm32-unknown-unknown` target; it takes `chip/sv/ferisc.sv`, or
`chip/build/spade.sv` when that is missing. `web/dist/` is a static site: any
web server, or GitHub Pages, can serve it.

Only the chip (`dist/chip.js`, `dist/chip.wasm`) needs the RTL, Verilator
and emscripten, and it changes only when the RTL or `sim/` does. With those
two files in `dist/` (from a build, or from a copy of someone's `dist/`):

```sh
make -C web app     # the page and the core (Rust wasm), cargo only
make -C web dev     # serves app/ over dist/: edit, reload, no make
make -C web unit    # the unit tests (cargo test, node), no chip and no browser
```

## Self-hosting, with cargo for Rust

`server/` is a small Rust server that serves the page and builds the Rust
programs with the real cargo and rustc: all of Rust, and rustc's own
errors, as you type. The chip still runs in the browser.

```sh
make -C web server        # web/dist, then the server on http://127.0.0.1:8080
# or, with web/dist already built:
cd web/server && cargo run --release -- --listen 0.0.0.0:8080
```

Options: `--listen ADDR:PORT`, `--dist DIR` (the page, default
`web/dist`), `--repo DIR` (the ferisc checkout the programs build against,
default this one), `--data DIR` (worker crates, default
`web/server/data`), `--workers N` (builds at a time, 2), `--sandbox
auto|bwrap|none`, `--build-timeout S` (120), `--run-timeout S` (10).

- On its first start the server vendors the dependencies (network, once)
  and builds them in each worker: a minute or two. Meanwhile the page
  says "Rust: cargo starting…"; then a build takes about 0.2 s. The top
  bar shows the server's state.
- Each request writes the page's source, unchanged, as `src/program.rs` of
  a small crate (`server/template/`), with the call appended. `cargo build
  --offline` builds it; running it builds the program (the `#[program]`
  function and its `assert!`s run then) and prints the answer the page
  takes (`ferisc_web::BuildAnswer`). Errors come back by line
  of the source: rustc's messages, and panics where they happened.
- **Running code that visitors send.** With bubblewrap (`bwrap`, packaged
  by every Linux distribution) both steps run in a sandbox: the system read
  only, `/home` and `/root` hidden but for the toolchain, the repository
  and the worker's own crate, no network, a private `/tmp`; plus a
  timeout and, for the program, 1 GiB of memory. Without bubblewrap
  (`--sandbox none`, and on macOS) programs run as the server's user:
  keep such a server to yourself. Run it as its own user, behind a
  reverse proxy for TLS. Docker's default seccomp profile stops
  bubblewrap: use a VM or a plain host.

A systemd unit, for a user `ferisc` with the repository in its home:

```ini
[Unit]
Description=ferisc simulator
After=network-online.target

[Service]
User=ferisc
WorkingDirectory=/home/ferisc/ferisc/web/server
ExecStart=/home/ferisc/ferisc/web/server/target/release/ferisc-web-server --listen 127.0.0.1:8080
Environment=PATH=/home/ferisc/.cargo/bin:/usr/bin:/bin
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

## Code

| Path | What |
|---|---|
| `sim/` | The chip: `sim_top.sv` (probes), `sim.cpp` (C API, trace, board pads) |
| `core/` | The logic, Rust to wasm, one folder of `src/` per subject: `host/` (SPI), `chip/` (the chip's C API), `board/` (load and set up, console), `bench/` (the test bench: stimulus, run, checks), `trace/` (trace rows), `decoder/` (protocol decoders) and `coding/` (line codes), `device/` (board devices that send, and those that answer: an I2C EEPROM), `rules/` (timing rules), `contract/` (the loader's timing contract, a program made late), `answer/` (what a build answers), `catalog/`, `examples/` (with their experiments), `words/`; `simulator.rs` is the one entry the page calls, with a JSON request |
| `app/ferisc.js` | Loads the two wasm modules and wires the chip into the core: `Chip` (clock, probes, trace) and `Core` (`call(op, args)`), also used in Node |
| `app/main.js` | What the views share, the build and the test when something changes, the clock |
| `app/ui/` | One view per part of the page: `program.js`, `test.js` (stimulus, checks, verdict), `scope.js` (rows, decoders) with the canvas `waves.js`, `chip.js` with `die.js` (the floorplan lit by the simulation), `host.js` (console, pads); `editor.js`; `welcome.js` (Start here); `tour.js` (the guided tour); `fields.js` (inputs of a decoder or device) |
| `app/lib/` | No DOM: the edited state and its storage (`state.js`), trace rows (`signals.js`), highlighting (`highlight.js`), text and times (`format.js`), the build server's side (`remote.js`), rustc's errors (`diagnostics.js`), VCD files (`vcd.js`), share links (`share.js`) |
| `serve.mjs` | Static server, `--dev` serves `app/` over `dist/` |
| `server/` | Self-hosted server: the page and Rust builds with cargo (`src/builds/`), worker crate in `template/` |
| `test/` | The tests below |

Where a change goes: what the simulator does (a decoder, a device, a
check, a console command, an example) is Rust in `core/`, with a unit test
beside it; the catalog the core gives (`catalog`) is what the page offers,
so a new decoder or device needs no JavaScript. What the page shows is a
view in `app/ui/`; what it computes without the DOM is in `app/lib/` with a
unit test.

`app/lib/diagnostics.js` shows the build server's errors as rustc prints
them (colours, snippet, `^^^`, the error code linked to its explanation),
underlines the spans in the editor and applies rustc's suggestions (the
Apply buttons).

## Tests

`make -C web test` runs all of them (`npm test` in `web/`, after `make`,
runs the Node ones):

- `cargo test` in `core/`: the decoders on generated lines (every line
  code read back from what the Bits device sends), the devices' waves,
  timing rules (how they read, every occurrence checked, the first one
  out), the timing contract of a program and the same program one step
  late, refused at its path, the EEPROM against a controller on paper, words and what a check
  shows. No chip.
- `test/unit/*.test.mjs`: `app/lib/` alone, in Node. Milliseconds, no
  build.
- `test/chip.test.mjs`: the wasm chip and core in Node, against the same
  files as the page: every example passes the checks of its test (UART
  bytes, SPI frames, WS2812 colours, PS/2 and NEC codes from the board
  devices, the I2C bytes the target got), then the chip ID over SPI, blink
  periods, WS2812 pulse widths, the Ethernet frame and its CRC-32,
  quadrature counts, the Ethernet frame read on the wire by the Bits
  decoder and sent to the receiver alone by the Bits device, a reference
  waveform accepted and left, timing rules on every WS2812 bit and the
  first bit out of them, timing contracts certified as shipped and refused
  one step late with the path, the EEPROM answering at its address only, a
  failing check that says what it got, error lines,
  the console, and the simulation speed (about 0.5 million cycles per
  second, so 1 ms of the chip takes about 0.1 s).
- `test/e2e.test.mjs`: the page in Chromium with Playwright: every example
  passes, an error typed in shows and its fix runs the test again, a
  changed program fails its check and is accepted, Live off, a check added
  empty, a reference waveform with its mark and a measure between two
  edges, timing rules with the pulse out of them drawn and brought into
  view, the VCD file, a share link opened in another tab, the EEPROM's
  log and memory, the experiments (a sender too fast, a program made late
  and its path in the listing, the PC under the cursor), Start here and its
  demos, four protocols at once with one state machine late, the die lit
  at the cursor, no board device, the guided tour,
  Rust to assembly, the console over SPI, a program on a free state
  machine, the clock running on to a breakpoint, decoders, a board device,
  edits kept across reloads. It is skipped when Playwright is missing:
  `npm install && npx playwright install chromium` in `web/`.
- `test/server.test.mjs`: a running build server, through its API (same
  answer as the macro, programs only cargo builds, rustc errors and panics
  by line, the sandbox) and through its page (Rust built and run as it is
  typed). Skipped unless `FERISC_SERVER` gives its address:
  `FERISC_SERVER=http://127.0.0.1:8080 node --test test/server.test.mjs`.
  `cargo test` in `server/` checks how errors map to lines.

One file: `node --test test/e2e.test.mjs`; one test:
`node --test --test-name-pattern=breakpoint test/e2e.test.mjs`. In the
browser console, `ferisc` gives the chip, the core, the state and the last
result.

## A protocol of your own

The examples of known protocols use their own decoder and device. A
protocol the simulator does not know is tested with generic tools, none
of which needs code in the simulator:

- **Timing rules**, as a datasheet gives them: add the check *GPIO n
  timing* and write one rule a line. Every occurrence in the run is
  checked, the first one out of its limits is named, drawn in red on the
  waveforms, and a click on it brings it into view. Left empty, a run
  proposes the high and low times it gave (Accept).

  ```text
  high >= 4us                     every high pulse of the check's pin
  t_low: gpio1 low >= 4.7us       a name, then any pin
  period = 1.25us ± 600ns         rise to the next rise
  cs- -> sck+ >= 100ns            from each falling CS to the next SCK rise
  sck- -> cs+ 50ns..1us           a range
  break: longest low >= 88us      only the longest (or shortest) one
  edges = 16                      a count; also rises, falls
  period <= 100 kHz               a frequency for a time
  ```

  Pins: `gpio8` (or `GPIO 8 out`, `out8`, `uo0`) is what the chip drives,
  `in8` (`GPIO 8 in`, `ui3`) what it reads, `sck`, `cs`, `mosi`, `miso` the
  host's lines, `irq0`..`irq7` the flags; a time without a unit is cycles.
  The WS2812 and DMX512 examples hold their pin to the datasheet this way.
- **Bits**, a decoder and a board device: the bits of a line in a code
  (`nrz`, `nrzi`, `manchester`, `manchester inverted`), a number of cycles
  per bit, grouped into words of any width, least or most significant bit
  first. A check on the decoder's frames is what the pin must send, typed
  as words; the device sends words to a receiver. The two Ethernet examples
  work this way: there is no Ethernet decoder, the frame is typed and
  checked as the bytes on the wire, preamble and CRC included.
- **A reference waveform** of a pin: add the check *GPIO n waveform*, look
  at the pin, measure it (a click on the waveforms counts time from that
  edge, hover the next one), and when it is right, **Accept**. The
  reference is drawn as a band behind the pin; when a change makes the pin
  leave it, the check says at which cycle and the waveform points there.
  Its text, `level cycles, ..`, is what the Levels device plays: the output
  of one program can be recorded and fed to another.
- **A loopback**: the transmitter on one state machine, wired by a board
  pad to the receiver on another; the host's TX words go in, and the check
  is the words of the RX FIFO. No decoder is involved.
- **A device that answers**: a model on the board that watches the pads
  every cycle and drives them back within 4 cycles (`core/src/device/`).
  There is one, an I2C EEPROM (24C02): it acknowledges its address, stores
  what is written and sends what is read; the *device memory* check is its
  content after the run. A new one is a `Responder` in Rust: no JavaScript.
- **VCD**: the button on the waveforms saves the rows shown as a VCD file,
  for PulseView and its sigrok decoders (a second opinion on a frame) or
  GTKWave.
- **The timing contract** of a program, as the loader checks it
  (`Contract::certify`): add the check *SMn timing contract*. It
  lists the steps between pin events the program may have (`8, 9; after
  wait 3; data gaps; jump table`); every path of the program is checked
  before it runs, so a late path is refused even when the run never takes
  it. A refused program names its path, drawn in red in the Chip tab's
  listing. Left empty, Accept takes the timing the program has.
- **Try**: each example has experiments, one click each (a sender one
  cycle a bit fast, a bit flipped on the wire, the EEPROM at another
  address, a program one step late), with a note on what to look at.
  Reset in the example list undoes them.
- **Share**: copies a link that opens the page as it is (programs,
  stimulus, checks); `#example=uart` opens an example as it ships.

## The page

**Start here** (in the header; shown once on a first visit, and with
`#start` in the address) says what ferisc is, opens a demo in one click
(four protocols at once, 10BASE-T, a program one step late refused, a
receiver for a protocol the simulator does not know) and links each number
of the project to the document that shows it (`REPO` in `app/ui/welcome.js`).
A link `#example=<id>&try=<n>` opens an example and does its experiment n.

The example and what it shows is at the top left, then its program; on the
right, top to bottom: the verdict of the last test, its waveforms, and four
tabs. The line between the waveforms and the tabs can be dragged.

- **Program**, one tab per state machine: Rust or Assembly, the
  `#[program]` call to build (suggested from the source), and folded under
  **Settings** (one line says them all) `CLKDIV` (the step time is shown),
  the pin group bases and the start-up instructions run through `EXEC`. The editor highlights both languages and marks the
  lines of build errors; a click on an error goes to its line. Edits are
  kept in the browser per example; the last entry of the example list
  restores the original.
- **The test** runs when something changes (**Live**), or on **Run test**
  (Ctrl+Enter): build everything, reset the chip, set it up as the Rust
  tests do (load, configure, `EXEC`, first TX words, enable), let the
  board device send, run the clock for the run length, check. While a
  program does not build, the chip and the waveforms stay those of the
  last run.
- **Verdict**, above the waveforms: the errors, or the size of each
  program, the cycles run, and one tag per check, green or red with what
  differs.
- **Waveforms**: GPIOs (a pad the chip does not drive is drawn faded),
  inputs, host SPI pins (in Signals), IRQ flags, PCs and stalls, the rows
  growing to fill their room; time counts from the
  start of the programs; wheel to zoom, drag or shift-wheel to pan, hover
  for values, click to measure from an edge (the pointer snaps to the
  edges of the row it is on). A zoom is kept from one run to the next, so
  a detail stays in view while the code changes. The last 2 million cycles are kept.
- **Decoders**, under the waveforms, like a logic analyser's: UART, SPI,
  I2C, 1-Wire, WS2812, PS/2, and Bits (any line code, see above) on any
  rows, one row of frames each (bytes, acknowledges, colours, errors in
  red). Each example starts with the
  decoder of its protocol; **frames** prints a decoder's frames in the
  console. Decoding stops past 1 million cycles in view: zoom in.
- **Test** tab. *Stimulus*: the run length; the words the host pushes into
  each TX FIFO before the start (`0x41 66 'text'`); a board device that
  sends when the run starts (a UART sender, a PS/2 keyboard, an NEC IR
  remote, Bits in a line code, or levels typed in as `level cycles, ...`),
  or on **Send now**.
  Devices only send: an answering device (an I2C target, an SPI device) is
  a program on another state machine, as in the I2C example. *Expect*:
  checks, each on the frames a decoder reads, on the words of an RX FIFO
  (whole, top byte or low byte), against words typed like the TX ones, or
  on a pin against a reference waveform. A
  failing check shows what it got; **Accept** makes that the expectation.
  To pin a behaviour down, add a check, leave it empty and accept. Reading
  an RX FIFO for a check empties it, as a host would.
- **Chip** tab: the die, the floorplan of the final layout
  (`docs/images/floorplan.png`) with its blocks lit by what the simulation
  does at the waveforms' cursor, or now: a state machine that takes
  instructions glows in its colour with its program SRAM and FIFOs, a
  stalled one is outlined, the host port lights while SCK runs (a click on
  a state machine selects it); the level of every GPIO now (faded when the chip does not
  drive it), the inputs and the host SPI lines; per state machine the PC,
  current instruction (stall, delay), X, Y, ISR and OSR with their shift
  counts and the FIFO status; the IRQ flags; the program memory with the
  current PC, where a click sets a breakpoint. A test that reaches the
  breakpoint stops there and checks nothing.
- After the test the chip keeps its state: **Run on** (Space), **+1** (→),
  **Step SM** (S: until the selected state machine takes its next
  instruction) and **+N** cycles go on from there.
- **Host console** tab: push TX words and read RX words, or type commands
  (`help`): `tx`, `rx`, `exec`, `read`/`write` of any register by name or
  address, `run`.
- **Board pads** tab: what each input pad reads.

The assembler syntax is in the page (How it works) and in
`software/ferisc/src/asm/`. Besides `.side_set`, `.wrap_target` and
`.wrap`, the settings that `#[program(...)]` takes are directives:
`.out_count`, `.set_count`, `.jmp_irq`, `.wait_timeout`, `.shift ...` and
`.coder ...`.
