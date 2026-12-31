// A spare copy of a program (docs/spare-copy.md): two state machines of the
// generated chip with the same configuration, the instruction words free at
// each fetch (so any program), any inputs, any clock divider, line coder on
// or off. From any two states, different ones included:
//   - one restart of both in the same cycle puts them in the same state;
//   - as long as both run on the same inputs, they stay in the same state and
//     give the same outputs, FIFO pushes and pops included: their FIFOs, fed
//     alike, stay alike, and so do the instructions they fetch;
//   - when the main one stops, at any cycle, the pins, the pin directions and
//     the IRQ flags get exactly what the spare gives, in that cycle and in all
//     that follow, whichever of the two has priority on the pins. The spare
//     is never touched, so this is what the pair gave when both ran.
`default_nettype none
module spare_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any,
    input wire stop
);
    wire [16:0] a_div_counter, b_div_counter;
    wire [7:0] a_div_frac, b_div_frac;
    wire [7:0] a_pc, b_pc;
    wire [31:0] a_x, b_x;
    wire [31:0] a_y, b_y;
    wire [31:0] a_osr, b_osr;
    wire [5:0] a_osr_count, b_osr_count;
    wire [31:0] a_isr, b_isr;
    wire [5:0] a_isr_count, b_isr_count;
    wire [4:0] a_delay, b_delay;
    wire [31:0] a_crc, b_crc;
    wire [2:0] a_run, b_run;
    wire a_level, b_level;
    wire [4:0] a_pace, b_pace;
    wire a_half, b_half;
    wire a_last, b_last;

    // The main copy stops for good: CTRL clears its enable bit, no EXEC. It
    // may be restarted (its state cleared) and held (its memory written).
    reg stopped = 1'b0;
    always @(posedge clk) stopped <= stopped || stop;
    wire off = stopped || stop;
    (* anyseq *) wire [93:0] other;
    // The shared clock goes on for both.
    wire [125:0] i_main = off ? {i_any[125:94], 1'b0, other[92:75], 1'b0, other[73:0]} : i_any;

    wire [134:0] o_a, o_b;
    (* keep *) \ferisc::sm::sm main (.clk_i(clk), .rst_i(1'b0), .cfg_i(cfg), .i_i(i_main), .output__(o_a));
    (* keep *) \ferisc::sm::sm spare (.clk_i(clk), .rst_i(1'b0), .cfg_i(cfg), .i_i(i_any), .output__(o_b));

    // The two have been restarted together.
    reg synced = 1'b0;
    always @(posedge clk) synced <= synced || (i_any[92] && !off);

    wire same = a_div_counter == b_div_counter
            && a_div_frac == b_div_frac
            && a_pc == b_pc
            && a_x == b_x
            && a_y == b_y
            && a_osr == b_osr
            && a_osr_count == b_osr_count
            && a_isr == b_isr
            && a_isr_count == b_isr_count
            && a_delay == b_delay
            && a_crc == b_crc
            && a_run == b_run
            && a_level == b_level
            && a_pace == b_pace
            && a_half == b_half
            && a_last == b_last;

    // What the pads get (`combine` in chip/src/core/pads.spade): the higher-numbered
    // state machine wins.
    function [31:0] merged(input [31:0] lo, input [31:0] hi); // {mask, value}
        merged = {lo[31:16] | hi[31:16], (lo[15:0] & lo[31:16] & ~hi[31:16]) | (hi[15:0] & hi[31:16])};
    endfunction
    wire [31:0] out_a = o_a[117:86], out_b = o_b[117:86];
    wire [31:0] dir_a = o_a[85:54], dir_b = o_b[85:54];
    wire [31:0] alone_out = {out_b[31:16], out_b[15:0] & out_b[31:16]};
    wire [31:0] alone_dir = {dir_b[31:16], dir_b[15:0] & dir_b[31:16]};

    always @* if (synced) begin
        if (!stopped) assert(same);
        if (!off) begin
            assert(o_a[133:52] == o_b[133:52]);
            if (o_a[52]) assert(o_a[51:20] == o_b[51:20]); // the word pushed, if any
            assert(o_a[19:0] == o_b[19:0]);
        end
        assert(merged(out_a, out_b) == alone_out);
        assert(merged(out_b, out_a) == alone_out);
        assert(merged(dir_a, dir_b) == alone_dir);
        assert(merged(dir_b, dir_a) == alone_dir);
        assert((o_a[19:12] | o_b[19:12]) == o_b[19:12]); // irq_set
        assert((o_a[11:4] | o_b[11:4]) == o_b[11:4]);    // irq_clr
    end

    always @* begin
        cover(synced && !off && out_b[31:16] != 0);
        cover(synced && stopped && out_b[31:16] != 0 && !same);
        cover(synced && stopped && dir_b[31:16] != 0 && b_delay == 0);
    end
endmodule
