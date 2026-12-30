// Browser simulator core: the Verilator model of the real chip (rtl/sv/ferisc.sv
// and its Verilog helpers, behavioural SRAM) behind a small C API that the
// page calls through WebAssembly. Nothing here models the chip: every value
// comes from the RTL.
//
// The page drives the host SPI pins itself (web/app/ferisc.js, a port of
// crates/ferisc-harness) and lets this file resolve the GPIO pads around the chip:
// a pad the chip does not drive reads a level, another GPIO's output, an
// open-drain bus or a square wave, set per pad from the page.

#include <cstdint>
#include <cstring>
#include <memory>

#include <vector>

#include "Vferisc_sim_top.h"
#include "verilated.h"

namespace {

// Where an input pad's level comes from when the chip does not drive it.
enum PadMode : uint8_t {
    PAD_LOW = 0,
    PAD_HIGH = 1,  // pull-up
    PAD_WIRE = 2,  // the output of GPIO `source`
    PAD_BUS = 3,   // open-drain bus `source` with a pull-up: low while any
                   // bidirectional pad of the bus is driven low
    PAD_CLOCK = 4, // `half` cycles high then `half` low, `phase` cycles late
};

// A wave played on a pad over its mode, for a device the page simulates
// (a UART sender, a PS/2 keyboard...): runs of (cycles << 1 | level) from
// cycle `start`. Outside the wave the pad reads its mode.
struct Wave {
    std::vector<uint32_t> runs;
    uint64_t start = 0;
    size_t at = 0;        // current run
    uint64_t at_end = 0;  // cycle where it ends
};

struct Pad {
    uint8_t mode = PAD_HIGH;
    uint8_t source = 0;
    uint32_t half = 1;
    uint32_t phase = 0;
    Wave wave;
};

constexpr uint32_t PROBE_WORDS_PER_SM = 8;
constexpr uint32_t PROBE_WORDS = 4 * PROBE_WORDS_PER_SM + 4;
// Trace: 3 words per system clock cycle, see record().
constexpr uint32_t TRACE_WORDS = 3;

std::unique_ptr<VerilatedContext> context;
std::unique_ptr<Vferisc_sim_top> top;
Pad pads[16];
uint8_t host_pins = 0b010; // ui[2:0] = {MOSI, CS, SCK}; CS high
uint64_t cycle = 0;
uint32_t probes[PROBE_WORDS];
uint32_t* trace = nullptr;
uint32_t trace_capacity = 0; // cycles
uint64_t trace_written = 0;  // cycles recorded since reset

// Level of a GPIO as seen on the board. 0 to 7 are the bidirectional pads,
// 8 to 14 the output pads uo[6:0]; 15 has no pad and reads 0.
uint8_t driven_level(uint8_t gpio, bool& driven) {
    if (gpio < 8) {
        driven = (top->uio_oe >> gpio) & 1;
        return (top->uio_out >> gpio) & 1;
    }
    driven = gpio < 15;
    return gpio < 15 ? (top->uo_out >> (gpio - 8)) & 1 : 0;
}

// The wave's level now: 0, 1, or 2 when no wave plays. Cycles only grow,
// so the current run only moves forward.
uint8_t wave_level(Pad& pad) {
    Wave& w = pad.wave;
    if (w.runs.empty() || cycle < w.start) return 2;
    while (w.at < w.runs.size() && cycle >= w.at_end) {
        if (++w.at < w.runs.size()) w.at_end += w.runs[w.at] >> 1;
    }
    if (w.at >= w.runs.size()) {
        w.runs.clear();
        return 2;
    }
    return w.runs[w.at] & 1;
}

uint8_t bus_level(uint8_t bus) {
    for (uint8_t g = 0; g < 8; g++) {
        if (pads[g].mode != PAD_BUS || pads[g].source != bus) continue;
        // A device on the bus (a wave) pulls it low too.
        if (wave_level(pads[g]) == 0) return 0;
        bool driven;
        uint8_t level = driven_level(g, driven);
        if (driven && !level) return 0;
    }
    return 1;
}

uint8_t clock_level(const Pad& pad) {
    uint64_t t = cycle + 2 * uint64_t(pad.half) - pad.phase % (2 * uint64_t(pad.half));
    return (t / pad.half) % 2 == 0;
}

uint8_t env_level(uint8_t gpio) {
    Pad& pad = pads[gpio & 15];
    if (pad.mode != PAD_BUS) {
        uint8_t w = wave_level(pad);
        if (w < 2) return w;
    }
    switch (pad.mode) {
    case PAD_WIRE: {
        bool driven;
        uint8_t level = driven_level(pad.source & 15, driven);
        if (driven) return level;
        const Pad& far = pads[pad.source & 15];
        return far.mode == PAD_LOW ? 0 : 1;
    }
    case PAD_BUS: return bus_level(pad.source);
    case PAD_CLOCK: return clock_level(pad);
    case PAD_LOW: return 0;
    default: return 1;
    }
}

// Pad levels the chip reads: uio_in for GPIO 0..7, ui[7:3] for GPIO 8..12.
void drive_inputs() {
    uint8_t uio = 0;
    for (uint8_t g = 0; g < 8; g++) {
        bool driven;
        uint8_t level = driven_level(g, driven);
        // A driven pad of an open-drain bus still reads the bus.
        if (pads[g].mode == PAD_BUS) level = bus_level(pads[g].source);
        else if (!driven) level = env_level(g);
        uio |= level << g;
    }
    uint8_t ui = host_pins & 7;
    for (uint8_t g = 8; g < 13; g++) {
        ui |= env_level(g) << (g - 5);
    }
    top->uio_in = uio;
    top->ui_in = ui;
}

uint32_t bits(const VlWide<24>& w, uint32_t lsb, uint32_t width) {
    uint32_t word = lsb / 32, shift = lsb % 32;
    uint64_t v = w[word];
    if (word + 1 < 24) v |= uint64_t(w[word + 1]) << 32;
    v >>= shift;
    return width >= 32 ? uint32_t(v) : uint32_t(v & ((1u << width) - 1));
}

void read_probes() {
    for (uint32_t n = 0; n < 4; n++) {
        uint32_t base = 192 * n;
        uint32_t* p = probes + n * PROBE_WORDS_PER_SM;
        p[0] = bits(top->sm_probe, base + 160, 32); // X
        p[1] = bits(top->sm_probe, base + 128, 32); // Y
        p[2] = bits(top->sm_probe, base + 96, 32);  // ISR
        p[3] = bits(top->sm_probe, base + 64, 32);  // OSR
        p[4] = bits(top->sm_probe, base + 32, 16);  // instruction register
        p[5] = bits(top->sm_probe, base + 24, 8);   // PC
        p[6] = bits(top->sm_probe, base + 16, 8);   // {stall, 0, isr_count}
        p[7] = bits(top->sm_probe, base + 0, 16);   // {osr_count, delay}
    }
    probes[32] = top->irq;
    probes[33] = top->enable;
    probes[34] = top->fstat;
    probes[35] = uint32_t(cycle);
}

// One trace entry per system clock cycle, after its rising edge:
//   [0] GPIO 0..7 levels | uo_out[6:0] << 8 | ui[7:3] << 15
//       | {MISO, MOSI, CS, SCK} << 20 | IRQ flags << 24
//   [1] PC of SM0..SM3, one byte each
//   [2] uio_oe | enable << 8 | stall of SM0..SM3 << 12
void record() {
    if (!trace_capacity) return;
    uint32_t* e = trace + (trace_written % trace_capacity) * TRACE_WORDS;
    uint8_t uio = top->uio_in; // what the pads carry, driven or not
    e[0] = uio | uint32_t(top->uo_out & 0x7F) << 8 | uint32_t(top->ui_in >> 3) << 15 |
           uint32_t(top->ui_in & 7) << 20 | uint32_t(top->uo_out >> 7) << 23 |
           uint32_t(top->irq) << 24;
    uint32_t pcs = 0, stalls = 0;
    for (uint32_t n = 0; n < 4; n++) {
        pcs |= bits(top->sm_probe, 192 * n + 24, 8) << (8 * n);
        stalls |= bits(top->sm_probe, 192 * n + 23, 1) << n;
    }
    e[1] = pcs;
    e[2] = top->uio_oe | uint32_t(top->enable) << 8 | stalls << 12;
    trace_written++;
}

void half_tick() {
    if (!top->clk) {
        drive_inputs();
        top->clk = 1;
        top->eval();
        cycle++;
        // The pads settle on the new outputs before the trace samples them.
        drive_inputs();
        top->eval();
        record();
    } else {
        top->clk = 0;
        top->eval();
    }
}

} // namespace

extern "C" {

// Allocates the trace buffer (cycles kept) and resets the chip.
void sim_init(uint32_t trace_cycles) {
    delete[] trace;
    trace_capacity = trace_cycles;
    trace = trace_cycles ? new uint32_t[size_t(trace_cycles) * TRACE_WORDS] : nullptr;
    top.reset(); // the model goes before its context
    context = std::make_unique<VerilatedContext>();
    top = std::make_unique<Vferisc_sim_top>(context.get());
    cycle = 0;
    trace_written = 0;
    host_pins = 0b010;
    for (Pad& pad : pads) pad.wave = Wave();
    top->clk = 0;
    top->rst_n = 0;
    drive_inputs();
    top->eval();
    // Same reset as crates/ferisc-harness: 3 cycles in reset, 2 after.
    for (int i = 0; i < 6; i++) half_tick();
    top->rst_n = 1;
    for (int i = 0; i < 4; i++) half_tick();
    read_probes();
}

// Host SPI pins {MOSI, CS, SCK} (ui[2:0]), applied between clock edges.
void sim_set_host(uint32_t pins) {
    host_pins = pins & 7;
    drive_inputs();
    top->eval();
}

uint32_t sim_miso() { return top->uo_out >> 7; }

// Next edge of the system clock.
void sim_half_tick() { half_tick(); }

uint32_t sim_clk() { return top->clk; }

void sim_set_pad(uint32_t gpio, uint32_t mode, uint32_t source, uint32_t half, uint32_t phase) {
    Pad& pad = pads[gpio & 15];
    pad.mode = uint8_t(mode);
    pad.source = uint8_t(source & 15);
    pad.half = half ? half : 1;
    pad.phase = phase;
    if (top) {
        drive_inputs();
        top->eval();
    }
}

// Plays `count` runs (cycles << 1 | level) on pad `gpio`, `delay` cycles
// from now. `count` 0 stops it.
void sim_pad_wave(uint32_t gpio, const uint32_t* runs, uint32_t count, uint32_t delay) {
    Wave& w = pads[gpio & 15].wave;
    w.runs.assign(runs, runs + count);
    w.start = cycle + delay;
    w.at = 0;
    w.at_end = w.start + (count ? (w.runs[0] >> 1) : 0);
    if (top) {
        drive_inputs();
        top->eval();
    }
}

// Runs whole cycles with the host idle. Stops early, after the cycle where
// it happens, when state machine `bp_sm` (0..3) fetches address `bp_pc`
// (its PC becomes it), or when `step_sm` takes a new instruction
// (`step_sm` < 4). Returns the cycles run.
uint32_t sim_run(uint32_t cycles, uint32_t bp_sm, uint32_t bp_pc, uint32_t step_sm) {
    uint32_t old_pc[4];
    for (uint32_t n = 0; n < 4; n++) old_pc[n] = bits(top->sm_probe, 192 * n + 24, 8);
    uint32_t done = 0;
    while (done < cycles) {
        half_tick();
        half_tick();
        done++;
        if (bp_sm < 4) {
            uint32_t pc = bits(top->sm_probe, 192 * bp_sm + 24, 8);
            if (pc == bp_pc && pc != old_pc[bp_sm]) break;
            old_pc[bp_sm] = pc;
        }
        if (step_sm < 4) {
            uint32_t pc = bits(top->sm_probe, 192 * step_sm + 24, 8);
            if (pc != old_pc[step_sm]) break;
        }
    }
    read_probes();
    return done;
}

uint32_t* sim_probes() {
    read_probes();
    return probes;
}

uint32_t* sim_trace() { return trace; }
uint32_t sim_trace_capacity() { return trace_capacity; }
// Cycles recorded since reset (the trace keeps the last `capacity`).
double sim_trace_written() { return double(trace_written); }
double sim_cycle() { return double(cycle); }

} // extern "C"

double sc_time_stamp() { return 0; }
