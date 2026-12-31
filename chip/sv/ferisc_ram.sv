// Latch-based storage of the FIFOs.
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
//     N + 1 and capture the write data, which a master latch has held since
//     the end of cycle N.
//
// A single master latch would open again, for the next write, on the same
// clock edge that closes the word: a race that only delay cells on the data
// can win, with a margin that depends on the clock skew between the two.
// A FIFO writes its words in order, so there are two banks of master
// latches instead, one for the even words and one for the odd ones, and
// only the bank of the word that `addr` points at follows `data`. Two
// writes in a row never use the same bank: the bank that a closing word
// reads keeps its value for at least another whole cycle, whatever the
// skew. So the module asks two things of its user:
//   - `odd_next` is the low bit that `addr` takes at the next clock edge.
//     The module keeps it in a register of its own, `bank_odd`, which gates
//     the master latches through delay cells that the flow may not touch:
//     the flow could not buffer a net shared with other logic in front of
//     them;
//   - a write to an even word is never followed, in the next cycle, by a
//     write to another even word, and the same for odd words.
// The bank enable is delayed like the word enables (see ferisc_gate_delay):
// it must not change before the rising clock edge has closed the bank.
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
    input  wire                   odd_next,
    input  wire [WIDTH-1:0]       data,
    output wire [WORDS*WIDTH-1:0] q
);
`ifdef FERISC_FLOP_RAM
    reg [WORDS*WIDTH-1:0] mem;
    always @(posedge clk) begin
        if (we) mem[addr*WIDTH +: WIDTH] <= data;
    end
    assign q = mem;
    wire unused = &{1'b0, odd_next};
`else
    // Master latches: each bank follows the write data while the clock is
    // low and the next write goes to a word of its parity.
    reg bank_odd;
    always @(posedge clk) begin
        bank_odd <= odd_next;
    end
    wire odd_late;
    ferisc_gate_delay bank_en_delay (.a(bank_odd), .x(odd_late));
    wire gate_even = !clk && !odd_late;
    wire gate_odd = !clk && odd_late;
    reg [WIDTH-1:0] held_even;
    reg [WIDTH-1:0] held_odd;
    always_latch begin
        if (gate_even) held_even = data;
    end
    always_latch begin
        if (gate_odd) held_odd = data;
    end

`ifdef FORMAL
    // What makes the latches safe (formal/fifo_latch.sby proves it inside
    // the FIFO): a write goes to a word of the parity of the open bank, and
    // the bank that opens in the cycle after a write is the other one, so
    // the word being written keeps its data until it closes.
    reg f_past = 1'b0;
    reg f_wrote = 1'b0;
    reg f_parity = 1'b0;
    always @(posedge clk) begin
        f_past <= 1'b1;
        f_wrote <= we;
        f_parity <= addr[0];
        if (f_past && we) assert(bank_odd == addr[0]);
        if (f_past && f_wrote) assert(bank_odd != f_parity);
    end
`endif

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
            wire gclk;
            ferisc_clock_and gate (.clk(clk), .en(en_late), .gclk(gclk));

            reg [WIDTH-1:0] bits;
            always_latch begin
                if (gclk) bits = (i % 2 == 1) ? held_odd : held_even;
            end
            assign q[i*WIDTH +: WIDTH] = bits;

`ifndef SYNTHESIS
            // The bank this word reads must stay closed in the cycle that
            // writes the word: `bank_odd` then points at the other parity.
            reg wrote;
            initial wrote = 1'b0;
            always @(posedge clk) begin
                if (wrote && (bank_odd == (i % 2 == 1))) begin
                    $error("ferisc_latch_ram: two writes in a row to words of the same parity");
                end
                if (sel && (bank_odd != (i % 2 == 1))) begin
                    $error("ferisc_latch_ram: bank_odd is not the parity of the written word");
                end
                wrote <= sel;
            end
`endif
        end
    endgenerate
`endif
endmodule

`default_nettype wire

// Read port of a latch RAM: the word at `addr`, delayed. The word latches
// open on gated clocks that leave the clock tree near its root, a few tenths
// of a nanosecond before the flops that read them, so the read paths start
// with that much less hold margin than flop-to-flop paths. One delay cell
// per bit after the read mux gives it back (see ferisc_data_delay).
//
// The flow is free to remove those cells and to pad the read paths itself,
// and with the two banks of master latches it does: kept as don't-touch
// cells, with their input nets, they left timing repair too little room
// around the FIFOs and the write paths lost their hold margin after routing.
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

// AND of a clock and its enable. With FERISC_IHP_CELLS it is one AND cell:
// left to synthesis it becomes a NAND and an inverter, and clock tree
// synthesis then gives every latch behind it an inverter of its own.
module ferisc_clock_and (
    input wire clk,
    input wire en,
    output wire gclk
);
`ifdef FERISC_IHP_CELLS
    (* keep *) sg13cmos5l_and2_1 gate (.A(clk), .B(en), .X(gclk));
`else
    assign gclk = clk & en;
`endif
endmodule

// Delay on the read data of a latch RAM (see ferisc_read_port). With
// FERISC_IHP_CELLS it is STAGES IHP delay cells in series per bit; otherwise
// it is a wire.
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
