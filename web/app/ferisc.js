// ferisc in the browser, as two WebAssembly modules:
// - the chip: the Verilator model of the real RTL (web/sim, emscripten);
// - the core: the simulator's logic in Rust (web/core): assembler, SPI
//   host, board, test bench, decoders, devices, console, examples.
// The core drives the chip through imports wired here. The page only reads
// the chip (probes, trace) and runs its clock. Works in a page and in Node
// (web/test/chip.test.mjs).

// Words per cycle in the trace, see web/sim/sim.cpp.
export const TRACE_WORDS = 3;

export const PAD_MODES = { low: 0, high: 1, wire: 2, bus: 3, clock: 4 };

/** The chip, for the page: a thin layer over the C API of web/sim/sim.cpp. */
export class Chip {
  constructor(module) {
    this.m = module;
  }

  setPad(gpio, mode, source = 0, half = 1, phase = 0) {
    this.m._sim_set_pad(gpio, PAD_MODES[mode] ?? mode, source, half, phase);
  }

  /**
   * Runs `cycles` cycles with the host idle; returns the cycles run: fewer
   * when state machine `breakpoint[0]` reached address `breakpoint[1]`, or
   * when state machine `stepSm` took its next instruction.
   */
  run(cycles, breakpoint = null, stepSm = 4) {
    const [bpSm, bpPc] = breakpoint ?? [4, 0];
    return this.m._sim_run(cycles, bpSm, bpPc, stepSm);
  }

  cycle() {
    return this.m._sim_cycle();
  }

  /** The state of each state machine, the IRQ flags and FSTAT. */
  probes() {
    const at = this.m._sim_probes() >>> 2;
    const w = this.m.HEAPU32.subarray(at, at + 36);
    const sms = [];
    for (let n = 0; n < 4; n++) {
      const p = w.subarray(8 * n, 8 * n + 8);
      sms.push({
        x: p[0], y: p[1], isr: p[2], osr: p[3],
        instr: p[4] & 0xffff, pc: p[5] & 0xff,
        stall: (p[6] >> 7) & 1, isrCount: p[6] & 0x3f,
        osrCount: (p[7] >> 8) & 0x3f, delay: p[7] & 0x1f,
      });
    }
    return { sms, irq: w[32], enable: w[33], fstat: w[34] };
  }

  /** The trace ring: cycles recorded since reset and a view of the buffer. */
  trace() {
    const capacity = this.m._sim_trace_capacity();
    const at = this.m._sim_trace() >>> 2;
    return {
      written: this.m._sim_trace_written(),
      capacity,
      words: this.m.HEAPU32.subarray(at, at + capacity * TRACE_WORDS),
    };
  }
}

/** The core: `call(op, args)` answers as web/core/src/simulator.rs documents. */
export class Core {
  constructor(instance) {
    this.x = instance.exports;
    this.encoder = new TextEncoder();
    this.decoder = new TextDecoder();
  }

  call(op, args = {}) {
    const bytes = this.encoder.encode(JSON.stringify({ op, ...args }));
    const ptr = this.x.fw_alloc(bytes.length);
    new Uint8Array(this.x.memory.buffer, ptr, bytes.length).set(bytes);
    this.x.fw_call(ptr, bytes.length);
    const out = new Uint8Array(this.x.memory.buffer, this.x.fw_out_ptr(), this.x.fw_out_len());
    return JSON.parse(this.decoder.decode(out));
  }
}

/** The chip's C API as the imports of the core (web/core/src/chip/wasm_chip_driver.rs). */
function chipImports(m, memory) {
  return {
    reset: (traceCycles) => m._sim_init(traceCycles),
    set_host: (pins) => m._sim_set_host(pins),
    miso: () => m._sim_miso(),
    half_tick: () => m._sim_half_tick(),
    clk: () => m._sim_clk(),
    set_pad: (gpio, mode, source, half, phase) => m._sim_set_pad(gpio, mode, source, half, phase),
    pad_wave(gpio, runs, count, delay) {
      // The runs are in the core's memory: copy them into the chip's.
      const ptr = count ? m._malloc(4 * count) : 0;
      if (count) m.HEAPU32.set(new Uint32Array(memory().buffer, runs, count), ptr >>> 2);
      m._sim_pad_wave(gpio, ptr, count, delay);
      if (ptr) m._free(ptr);
    },
    run: (cycles, bpSm, bpPc) => m._sim_run(cycles, bpSm, bpPc, 4),
    trace_written: () => m._sim_trace_written(),
    trace_capacity: () => m._sim_trace_capacity(),
    trace_pins(out, begin, count) {
      const capacity = m._sim_trace_capacity();
      const base = m._sim_trace() >>> 2;
      const to = new Uint32Array(memory().buffer, out, count);
      for (let i = 0; i < count; i++) to[i] = m.HEAPU32[base + ((begin + i) % capacity) * TRACE_WORDS];
    },
  };
}

/** Loads both modules. `fetchBytes(name)` gives a file of dist/. */
export async function loadFerisc(createChip, fetchBytes) {
  const [module, coreBytes] = await Promise.all([
    createChip({ wasmBinary: await fetchBytes("chip.wasm") }),
    fetchBytes("ferisc_web.wasm"),
  ]);
  let instance = null;
  ({ instance } = await WebAssembly.instantiate(coreBytes, { chip: chipImports(module, () => instance.exports.memory) }));
  return { chip: new Chip(module), core: new Core(instance) };
}
