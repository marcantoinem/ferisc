// Timing of one program, on the chip: one state machine of the generated
// chip runs the program held in `program.vh` (written for each library
// program by `software/ferisc/examples/formal_programs.rs`), with its wrap,
// side-set, shift and line coder settings, and every other input free: any
// inputs, FIFOs, IRQ flags, divider, host holds and restarts, so whatever
// the pins, the host and the other state machines do. No instruction is
// forced (EXEC), and the host does not write the program while it runs.
//
// What it shows, from any state (induction):
//   - the state machine only ever runs instructions of the program, the
//     word the program has at its PC;
//   - after an instruction completes, the next one is one that
//     `ferisc::timing` (`flow`) lists as its successor: the walk follows
//     the paths the chip takes, with its wrap and jump pages;
//   - it issues exactly 1 + delay steps after the one before, and stalls
//     only at a `wait`, on the line coder's bit clock or on a FIFO, which
//     raises the FDEBUG stall flag;
//   - pins and pin directions change only when an instruction that the
//     walk counts as a pin event (a pin write or a side-set value) issues.
// So the step counts `ferisc::timing::intervals` adds up for this program,
// and the contract its `#[program(timing(..))]` checks, are those of the
// chip.
`default_nettype none
module program_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any
);
`include "program.vh"
    // A reset of two cycles, as the chip gets (the proofs assume at least
    // two): the first fetch after it reads address 0.
    reg [1:0] age = 2'd0;
    always @(posedge clk) if (age != 2'd2) age <= age + 2'd1;
    wire init = age != 2'd2;

    wire [7:0] c_wrap_bottom = cfg[142:135];
    wire [7:0] c_wrap_top = cfg[134:127];
    wire [2:0] c_side_count = cfg[84:82];
    wire c_tx_code = cfg[77];
    wire c_rx_code = cfg[76];
    wire [5:0] c_push_thresh = cfg[116:111];
    wire [5:0] c_pull_thresh = cfg[110:105];
    wire c_autopush = cfg[120];
    wire c_autopull = cfg[119];
    wire c_in_right = cfg[118];
    wire c_out_right = cfg[117];
    wire i_enable = i_any[93];
    wire i_restart = i_any[92];
    wire [15:0] i_fetched = i_any[91:76];
    wire i_hold = i_any[75];
    wire i_forced = i_any[74];

    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire [7:0] o_pc = out[133:126];
    wire [7:0] o_fetch_addr = out[125:118];
    wire [15:0] o_out_mask = out[117:102];
    wire [15:0] o_dir_mask = out[85:70];
    wire o_rx_stall = out[1];
    wire o_tx_stall = out[0];

    // The program memory: a synchronous read of the address the state
    // machine fetches (imem.sby proves the memories as the chip uses them).
    reg [7:0] fetched_addr = 8'd0;
    always @(posedge clk) fetched_addr <= o_fetch_addr;

    always @* begin
        assume(c_wrap_bottom == P_WRAP_BOTTOM && c_wrap_top == P_WRAP_TOP);
        assume(c_side_count == P_SIDE_COUNT);
        assume(c_tx_code == P_TX_CODE && c_rx_code == P_RX_CODE);
        assume(c_autopush == P_AUTOPUSH && c_autopull == P_AUTOPULL);
        assume(c_in_right == P_IN_RIGHT && c_out_right == P_OUT_RIGHT);
        assume(c_push_thresh == P_PUSH_THRESH && c_pull_thresh == P_PULL_THRESH);
        assume(!i_forced);
        // CTRL resets to disabled: no step during the reset.
        if (init) assume(!i_enable);
        assume(i_fetched == rom(fetched_addr));
    end
    wire [15:0] instr = i_fetched;

    // Probes into the design (`connect -set` in program.sby).
    wire p_step, p_issue, p_stall, p_complete, p_wait_ok, p_coded, p_pace_wait, p_extra_due;
    wire [4:0] p_delay;

    wire [2:0] side_bits = c_side_count > 5 ? 3'd5 : c_side_count;
    wire [4:0] delay_val = instr[12:8] & ((5'd1 << (3'd5 - side_bits)) - 5'd1);
    wire is_wait = instr[15:13] == 3'd1;

    // Steps since the last issue and the number due before the next one;
    // the last instruction that completed.
    reg [5:0] since, due;
    reg [7:0] last;
    reg have_last;
    always @(posedge clk) begin
        if (init || i_restart) begin
            since <= 0;
            due <= 0;
            have_last <= 1'b0;
        end else if (p_step) begin
            if (p_issue) begin
                since <= 0;
                due <= p_complete ? {1'b0, delay_val} : 6'd0;
                if (p_complete) begin
                    last <= o_pc;
                    have_last <= 1'b1;
                end
            end else begin
                since <= since + 6'd1;
            end
        end
    end

    always @* if (!init) begin
        // Only the program runs, the word at its PC.
        assert(reach(o_pc));
        assert(fetched_addr == o_pc);
        if (p_issue) assert(instr == rom(o_pc));
        // The paths of the walk.
        if (have_last) assert(succ(last, o_pc));
        if (have_last) assert(reach(last));
        // Exact pacing.
        assert(since <= due);
        assert({1'b0, p_delay} == due - since);
        if (p_step) assert(p_issue == (since == due));
        assert(!p_issue || p_step);
        assert(p_complete == (p_issue && !p_stall));
        if (p_issue && p_stall)
            assert((is_wait && !p_wait_ok) || o_tx_stall || o_rx_stall || (p_coded && (p_pace_wait || p_extra_due)));
        // Pin events only where the walk puts them.
        if (o_out_mask != 0 || o_dir_mask != 0) assert(p_issue && writer(o_pc));
    end

    always @* if (!init) begin
        // Not vacuous: two instructions of the program complete in a row.
        cover(p_complete && have_last);
    end
endmodule
