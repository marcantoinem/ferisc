// Formal check of the FIFO (rtl/spade/fifo.spade, fifo_held with 8 words), against
// a reference queue written here independently: a shift array of words and
// a count. Whatever the host and the state machine do (pushes, pops, both,
// flushes, a full or an empty FIFO, any depth from 1 to 8), the FIFO says
// empty and full exactly when the queue is, and its head is the oldest word
// of the queue: no word is lost, duplicated or reordered.
`default_nettype none
// `FIFO_HELD: the name Spade gave the 8-word FIFO module (make formal).
`include "fifo_held.vh"
// With the latch RAM a word is written while the clock is high, after the
// edge that counts it: the checks look at the FIFO when the clock falls,
// long before the flops that read it sample it at the next rising edge.
`ifdef LATCH_CLOCK
`define CHECK_EDGE negedge clk
`else
`define CHECK_EDGE posedge clk
`endif
module fifo_formal (
`ifndef LATCH_CLOCK
    input wire clk,
`endif
    input wire push_valid,
    input wire [31:0] push_data,
    input wire pop,
    input wire flush
);
`ifdef LATCH_CLOCK
    // The latch RAM itself: a clock that toggles on every step of the solver,
    // so the latches see both phases, and inputs that change only right
    // after a rising edge, as the flops that drive them do.
    (* gclk *) wire gclk;
    reg clk = 1'b0;
    always @(posedge gclk) clk <= !clk;
    always @(posedge gclk) begin
        if (!(clk == 1'b1 && $past(clk) == 1'b0)) begin
            assume($stable(push_valid));
            assume($stable(push_data));
            assume($stable(pop));
            assume($stable(flush));
        end
    end
`endif

    // Depth: any value from 1 to 8, fixed for the whole run.
    (* anyconst *) reg [3:0] depth;
    always @* assume(depth >= 1 && depth <= 8);

    // Reset during the first two cycles, with nothing pushed meanwhile (the
    // chip's reset lasts longer, and no state machine or host runs during
    // it). The write bank register of the latch RAM has no reset of its own:
    // it takes the parity of the write pointer once that is back at 0.
    reg [1:0] init = 2'd2;
    always @(posedge clk) if (init != 0) init <= init - 1;
    wire rst = init != 0;
    always @* if (rst) assume(!push_valid);

    wire [33:0] out;
    `FIFO_HELD dut (
        .clk_i(clk), .rst_i(rst), .depth_i(depth), .flush_i(flush),
        .push_i({push_valid, push_data}), .pop_i(pop), .output__(out)
    );
    wire [31:0] head = out[33:2];
    wire empty = out[1];
    wire full = out[0];

    // Reference queue: q[0] is the oldest word.
    reg [31:0] q [0:7];
    reg [3:0] n;
    wire ref_push = push_valid && n != depth && !flush;
    wire ref_pop = pop && n != 0 && !flush;
    integer i;
    always @(posedge clk) begin
        if (rst || flush) begin
            n <= 0;
        end else begin
            for (i = 0; i < 8; i = i + 1) begin
                if (ref_pop) q[i] <= (i < 7) ? q[i + 1] : 32'd0;
            end
            if (ref_push) q[ref_pop ? n - 1 : n] <= push_data;
            n <= n + ref_push - ref_pop;
        end
    end

    // Inside the FIFO (connected by the script after flattening): its
    // pointers and its words. They tie the FIFO to the queue for induction.
    wire [3:0] p_wr, p_rd;
    wire [255:0] p_mem;
    // Write bank register of the latch RAM: always the parity of the write
    // pointer (it is registered from the next pointer).
    wire p_bank;
    wire [3:0] p_count = p_wr - p_rd;
    always @(`CHECK_EDGE) begin
        if (!rst) begin
            assert(p_count == n);
`ifdef LATCH_CLOCK
            assert(p_bank == p_wr[0]);
`endif
            for (i = 0; i < 8; i = i + 1) begin
                if (i < n) assert(p_mem[((p_rd + i) % 8) * 32 +: 32] == q[i]);
            end
        end
    end

    always @(`CHECK_EDGE) begin
        if (!rst) begin
            assert(n <= depth);
            assert(empty == (n == 0));
            assert(full == (n == depth));
            if (n != 0) assert(head == q[0]);
        end
    end
    // The proof is not vacuous: these states are reachable.
    always @(posedge clk) begin
        if (!rst) begin
            cover(full && depth == 8);
            cover(full && pop && push_valid);
            cover(n == 3 && flush);
        end
    end
endmodule
