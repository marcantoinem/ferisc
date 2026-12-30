// Timing of every program: one state machine of the generated chip, with
// the instruction words free at each fetch (so any program, any forced
// EXEC instruction), any configuration (line coder on or off), any inputs,
// any clock divider and host holds.
//
// What it shows, from any state (induction):
//   - a step comes only on a divider tick (clkdiv.sby proves when ticks
//     come: step k at cycle floor(k * P)) while the machine runs;
//   - pins and pin directions (instruction, side-set, line coder) change
//     only on the step an instruction issues;
//   - after an instruction completes with delay d, the next one issues on
//     exactly the (d + 1)-th step, never earlier, never later; after a
//     stall, on the next step;
//   - an instruction stalls only when it is a `wait` whose condition is not
//     met, when the line coder waits for its bit clock, or on a FIFO, and a
//     FIFO stall always raises the FDEBUG stall flag the host can read.
// So the step of every pin event is the sum of (1 + delay) along the path
// the program takes (what `ferisc::timing::intervals` adds up), unless a
// `wait` or a flagged FIFO stall comes in between: no edge is late without
// the chip saying so.
`default_nettype none
module timing_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any
);
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;

    wire [2:0] c_side_count = cfg[84:82];
    wire [5:0] c_push_thresh = cfg[116:111];
    wire [5:0] c_pull_thresh = cfg[110:105];
    wire i_enable = i_any[93];
    wire i_restart = i_any[92];
    wire i_hold = i_any[75];
    wire i_forced = i_any[74];
    wire [15:0] instr = i_any[74] ? i_any[73:58] : i_any[91:76];

    always @* begin
        assume(c_push_thresh >= 1 && c_push_thresh <= 32);
        assume(c_pull_thresh >= 1 && c_pull_thresh <= 32);
    end

    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire [15:0] o_out_mask = out[117:102];
    wire [15:0] o_dir_mask = out[85:70];
    wire o_rx_stall = out[1];
    wire o_tx_stall = out[0];

    // Probes into the design (`connect -set` in timing.sby).
    wire p_step, p_issue, p_stall, p_complete, p_wait_ok, p_coded, p_pace_wait, p_extra_due;
    wire [4:0] p_delay;
    wire [16:0] p_div_counter;

    // The delay field of the instruction: [12:8] less the side-set bits.
    wire [2:0] side_bits = c_side_count > 5 ? 3'd5 : c_side_count;
    wire [4:0] delay_val = instr[12:8] & ((5'd1 << (3'd5 - side_bits)) - 5'd1);
    wire is_wait = instr[15:13] == 3'd1;

    // Steps since the last issue, and the number due before the next one.
    reg [5:0] since;
    reg [5:0] due;
    always @(posedge clk) begin
        if (init || i_restart) begin
            since <= 0;
            due <= 0;
        end else if (p_step) begin
            if (p_issue) begin
                since <= 0;
                due <= p_complete ? {1'b0, delay_val} : 6'd0;
            end else begin
                since <= since + 6'd1;
            end
        end
    end

    always @* if (!init) begin
        // Steps are divider ticks of a running machine (clkdiv.sby: when).
        assert(p_step == (p_div_counter == 0 && (i_enable || i_forced) && !i_restart && !i_hold));
        // The delay register counts down what is still due.
        assert(since <= due);
        assert({1'b0, p_delay} == due - since);
        // Exact pacing: on a step, an instruction issues iff all its
        // predecessor's delay has gone by.
        if (p_step) assert(p_issue == (since == due));
        assert(!p_issue || p_step);
        // Pins and directions change only on an issue.
        if (o_out_mask != 0 || o_dir_mask != 0) assert(p_issue);
        // An issue completes unless it stalls, and a stall has a cause the
        // program asked for (a wait, the line coder's bit clock) or one
        // the host can see (FIFO stall flags of FDEBUG).
        assert(p_complete == (p_issue && !p_stall));
        if (p_issue && p_stall)
            assert((is_wait && !p_wait_ok) || o_tx_stall || o_rx_stall || (p_coded && (p_pace_wait || p_extra_due)));
    end

    // The interesting cases are reachable.
    always @* if (!init) begin
        cover(p_complete && delay_val == 5'd9);
        cover(p_issue && p_stall && o_tx_stall);
        cover(p_issue && p_stall && p_coded && p_pace_wait);
        cover(p_issue && since == 6'd8);
    end
endmodule
