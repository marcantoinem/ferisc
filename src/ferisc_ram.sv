// Latch-based register file for the program memory and the TX FIFOs.
//
// Seen from the clock edges it behaves exactly like
//
//     always @(posedge clk) if (we) mem[addr] <= data;
//
// with every word readable at once on `q` (word i at q[i*WIDTH +: WIDTH]).
// It stores each bit in a latch instead of a flip-flop, which is about a
// third of the area once the hold mux, tie cell and hold buffer of a flop
// are counted.
//
// Timing of a write requested in cycle N:
//   - `we` and `addr` are sampled by a per-word clock gate at the end of
//     cycle N, like a flip-flop would;
//   - the word's latches are transparent during the high phase of cycle
//     N + 1 and capture `data_held`.
// `data_held` must therefore be stable from before the end of cycle N to
// the middle of cycle N + 1: connect it to a `ferisc_hold_low` of the
// write data. That latch and the word latches form a master/slave pair,
// so no path borrows time. `data` is only used by the flip-flop model.
//
// Define FERISC_FLOP_RAM to get the plain flip-flop implementation (FPGA).
`default_nettype none

module ferisc_latch_ram #(
    parameter int WORDS = 32,
    parameter int AW = 5,
    parameter int WIDTH = 16
) (
    input  wire                   clk,
    input  wire                   we,
    input  wire [AW-1:0]          addr,
    input  wire [WIDTH-1:0]       data,
    input  wire [WIDTH-1:0]       data_held,
    output wire [WORDS*WIDTH-1:0] q
);
`ifdef FERISC_FLOP_RAM
    reg [WORDS*WIDTH-1:0] mem;
    always @(posedge clk) begin
        if (we) mem[addr*WIDTH +: WIDTH] <= data;
    end
    assign q = mem;
    wire unused = &{1'b0, data_held};
`else
    wire unused = &{1'b0, data};
    genvar i;
    generate
        for (i = 0; i < WORDS; i = i + 1) begin : word
            wire sel = we && (addr == i);

            // Clock gate: the enable is latched while the clock is low, so
            // the gated clock cannot glitch. The enable latch opens on the
            // same clock edge that closes the gate, so the enable is delayed
            // before it reaches the gate (see ferisc_gate_delay).
            reg en;
            always_latch begin
                if (!clk) en = sel;
            end
            wire en_late;
            ferisc_gate_delay en_delay (.a(en), .x(en_late));
            wire gclk = clk & en_late;

            reg [WIDTH-1:0] bits;
            always_latch begin
                if (gclk) bits = data_held;
            end
            assign q[i*WIDTH +: WIDTH] = bits;
        end
    endgenerate
`endif
endmodule

// Master latch for the write data of `ferisc_latch_ram`: transparent while
// the clock is low, holding while it is high. It opens on the falling clock
// edge, while the word latches close on the falling edge of their gated
// clock, a gate later: the output is delayed so the new data cannot race
// into the word being closed (see ferisc_data_delay).
module ferisc_hold_low #(
    parameter int WIDTH = 32
) (
    input  wire             clk,
    input  wire [WIDTH-1:0] d,
    output wire [WIDTH-1:0] q
);
`ifdef FERISC_FLOP_RAM
    assign q = d;
    wire unused = &{1'b0, clk};
`else
    reg [WIDTH-1:0] held;
    always_latch begin
        if (!clk) held = d;
    end
    ferisc_data_delay #(.WIDTH(WIDTH), .STAGES(2)) held_delay (.a(held), .x(q));
`endif
endmodule

`default_nettype wire

// Read port of a latch RAM: the word at `addr`, delayed. The word latches
// open on gated clocks that leave the clock tree near its root, a few tenths
// of a nanosecond before the flops that read them, so the read paths start
// with that much less hold margin than flop-to-flop paths. One delay cell
// per bit after the read mux gives it back (see ferisc_data_delay).
//
// The flow must keep those cells: they are don't-touch (RSZ_DONT_TOUCH_RX
// "read_delay"), otherwise buffer removal before design repair takes them
// out. Their input nets `rdata` are don't-touch too, so that repair never
// tries to buffer in front of a don't-touch pin. The module name must not
// contain "read_delay": the regex would then also match the read mux and
// the address and output nets, which design repair has to buffer.
module ferisc_read_port #(
    parameter int WORDS = 8,
    parameter int AW = 3,
    parameter int WIDTH = 32
) (
    input  wire [WORDS*WIDTH-1:0] words,
    input  wire [AW-1:0]          addr,
    output wire [WIDTH-1:0]       q
);
    wire [WIDTH-1:0] rdata = words[addr*WIDTH +: WIDTH];
    ferisc_data_delay #(.WIDTH(WIDTH)) read_delay (.a(rdata), .x(q));
endmodule

// Delay on a clock-gate enable. On silicon the enable must still hold its old
// value when the falling clock edge reaches the gate, whatever the clock skew
// between the enable latch and the gate; the hold-repair step of the flow
// does not pad clock-gating checks, so the delay is built in. With
// FERISC_IHP_CELLS it is three IHP delay cells; otherwise it is a wire.
module ferisc_gate_delay (
    input wire a,
    output wire x
);
`ifdef FERISC_IHP_CELLS
    wire mid0, mid1;
    (* keep *) sg13cmos5l_dlygate4sd3_1 d0 (.A(a), .X(mid0));
    (* keep *) sg13cmos5l_dlygate4sd3_1 d1 (.A(mid0), .X(mid1));
    (* keep *) sg13cmos5l_dlygate4sd3_1 d2 (.A(mid1), .X(x));
`else
    assign x = a;
`endif
endmodule

// Delay on the master latch output (two stages) and on the latch RAM read
// data (one stage). The word latches of a latch RAM open on gated clocks whose
// insertion delay differs from the master latches' clock, and routed
// parasitics take up to a few tenths of a nanosecond off the master-to-word
// hold checks in the fast corner compared with what the hold-repair step
// sees. A fixed delay keeps those checks positive whatever the placement and
// routing: with LibreLane 3.1.0.dev8 one stage left them at -0.02 to +0.02 ns
// depending on the run, so the master latch uses two. With FERISC_IHP_CELLS
// it is STAGES IHP delay cells in series per bit; otherwise it is a wire.
module ferisc_data_delay #(
    parameter int WIDTH = 32,
    parameter int STAGES = 1
) (
    input  wire [WIDTH-1:0] a,
    output wire [WIDTH-1:0] x
);
`ifdef FERISC_IHP_CELLS
    genvar i, j;
    generate
        for (i = 0; i < WIDTH; i = i + 1) begin : bit_delay
            wire [STAGES:0] c;
            assign c[0] = a[i];
            for (j = 0; j < STAGES; j = j + 1) begin : stage
                (* keep *) sg13cmos5l_dlygate4sd3_1 d0 (.A(c[j]), .X(c[j+1]));
            end
            assign x[i] = c[STAGES];
        end
    endgenerate
`else
    assign x = a;
`endif
endmodule

// Program memory of one state machine: 256 x 16 bits, one port.
//
// Seen from the clock edges it behaves like
//
//     always @(posedge clk) begin
//         if (we) mem[addr] <= data;
//         q <= we ? data : mem[addr];
//     end
//
// The address is taken at the rising edge and the word comes out after it,
// so the state machine presents the address of its next instruction and
// `q` is its instruction register. With FERISC_IHP_CELLS it is the IHP SRAM
// macro RM_IHPSG13_1P_256x16_c2_bm_bist (write-through on writes).
`default_nettype none

module ferisc_imem (
    input  wire        clk,
    input  wire        we,
    input  wire [7:0]  addr,
    input  wire [15:0] data,
    output wire [15:0] q
);
`ifdef FERISC_IHP_CELLS
    RM_IHPSG13_1P_256x16_c2_bm_bist sram (
        .A_CLK(clk),
        .A_MEN(1'b1),
        .A_WEN(we),
        .A_REN(1'b1),
        .A_ADDR(addr),
        .A_DIN(data),
        .A_DLY(1'b1),
        .A_DOUT(q),
        .A_BM(16'hFFFF),
        .A_BIST_CLK(1'b0),
        .A_BIST_EN(1'b0),
        .A_BIST_MEN(1'b0),
        .A_BIST_WEN(1'b0),
        .A_BIST_REN(1'b0),
        .A_BIST_ADDR(8'd0),
        .A_BIST_DIN(16'd0),
        .A_BIST_BM(16'd0)
    );
`else
    reg [15:0] mem [0:255];
    reg [15:0] out;
    always @(posedge clk) begin
        if (we) mem[addr] <= data;
        out <= we ? data : mem[addr];
    end
    assign q = out;
`endif
endmodule

`default_nettype wire
