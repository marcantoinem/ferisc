// The chip behind a pipe: runs the RTL, plays the levels of a bus on GPIO 0
// to 7 and answers SPI transactions, on stdin and stdout. sim.py drives it.
//
// Little-endian. Requests, one byte and its arguments (u32 but for E):
//
//   S half     SCK half period, in half periods of the system clock
//   E n, n x (cycle u64, levels u8)
//              the levels of GPIO 0 to 7 from those cycles on, in order;
//              no reply
//   T n        runs n clocks
//   W a, n, n words   a write transaction at address a
//   R a, n     a read transaction; the reply starts with the n words
//
// Reply to all but E: the cycle count (u64), then the OR of the directions
// of GPIO 0 to 7 since the start (u8: 0 if the chip never drove the bus).

#include "Vtt_um_marcantoinem_ferisc.h"
#include "verilated.h"
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <deque>
#include <utility>
#include <vector>

static Vtt_um_marcantoinem_ferisc chip;
static uint64_t cycle = 0;
static uint8_t driven = 0;
static unsigned half = 1;
static std::deque<std::pair<uint64_t, uint8_t>> edges;

static void half_tick() {
    if (!chip.clk) {
        while (!edges.empty() && edges.front().first <= cycle) {
            chip.uio_in = edges.front().second;
            edges.pop_front();
        }
        driven |= chip.uio_oe;
        chip.clk = 1;
        cycle++;
    } else {
        chip.clk = 0;
    }
    chip.eval();
}

// The host's pins (SCK, CS, MOSI), then `halves` half periods of the clock.
static void pins(bool sck, bool csn, bool mosi, unsigned halves) {
    chip.ui_in = sck | csn << 1 | mosi << 2;
    while (halves--) half_tick();
}

// Mode 0: MOSI changes when SCK falls, MISO is read just before it rises.
static uint32_t clock_out(uint32_t out, int bits) {
    uint32_t in = 0;
    while (bits--) {
        bool mosi = out >> bits & 1;
        pins(false, false, mosi, half);
        in = in << 1 | chip.uo_out >> 7;
        pins(true, false, mosi, half);
    }
    return in;
}

static void begin(uint8_t command) {
    pins(false, false, false, half);
    clock_out(command, 8);
}

static void end() {
    pins(false, false, false, half);
    pins(false, true, false, 8);
    if (chip.clk) half_tick();
}

static void get(void *into, size_t size) {
    if (fread(into, 1, size, stdin) != size) exit(0);
}

static uint32_t word() {
    uint32_t w;
    get(&w, 4);
    return w;
}

int main(int argc, char **argv) {
    Verilated::commandArgs(argc, argv);
    chip.ena = 1;
    chip.ui_in = 2;
    chip.eval();
    for (int i = 0; i < 6; i++) half_tick();
    chip.rst_n = 1;
    for (int i = 0; i < 4; i++) half_tick();
    for (;;) {
        uint8_t op;
        get(&op, 1);
        std::vector<uint32_t> words;
        switch (op) {
        case 'S': half = word(); break;
        case 'T':
            for (uint32_t n = 2 * word(); n--;) half_tick();
            break;
        case 'E':
            for (uint32_t n = word(); n--;) {
                uint64_t at;
                uint8_t levels;
                get(&at, 8);
                get(&levels, 1);
                edges.emplace_back(at, levels);
            }
            continue;
        case 'W': {
            uint32_t address = word(), n = word();
            std::vector<uint32_t> out(n);
            for (auto &w : out) w = word();
            begin(0x80 | address);
            for (auto w : out) clock_out(w, 32);
            end();
            break;
        }
        case 'R': {
            uint32_t address = word(), n = word();
            begin(address);
            clock_out(0, 8);  // dummy cycles
            for (uint32_t i = 0; i < n; i++) words.push_back(clock_out(0, 32));
            end();
            break;
        }
        default: fprintf(stderr, "server: request 0x%02x\n", op); return 1;
        }
        fwrite(words.data(), 4, words.size(), stdout);
        fwrite(&cycle, 8, 1, stdout);
        fwrite(&driven, 1, 1, stdout);
        fflush(stdout);
    }
}
