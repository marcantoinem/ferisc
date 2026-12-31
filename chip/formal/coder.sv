// Formal check of the transmit side of the line coder (chip/src/sm/line_coder.spade) against
// the rules of docs/line-coder.md, for every configuration of the coder,
// every coder state, every instruction and every input.
//
// At each step, from the coder state before it (line level, run length,
// pending Manchester half, steps left in the bit period, CRC), the
// reference says what a line operation (`out pins` or `set pins` with
// `tx_code`) must do:
//   - wait while the bit period since the previous one has not passed;
//   - send a stuff bit first when one is due (a run of `stuff_len` equal
//     levels takes the opposite level; a run of `stuff_len` ones takes a
//     zero, NRZI-coded), without completing the instruction;
//   - in Manchester mode, send the pending second half of the previous bit
//     first; a bit is its complement, then itself;
//   - otherwise send the bit, NRZ or NRZI coded (a zero toggles the line),
//     on the first OUT pin and its complement on the second, step the CRC
//     with the data bit, and complete;
//   - `set pins` sends its raw level and starts a new run.
// The design must agree on the pins, the completion, and the coder state
// and CRC after the step. Induction, so every reachable state is covered.
//
// Assumed: one step per cycle (clkdiv.sby proves the divider), receive side
// off (rx_code: chip/harness/tests/coder.rs and the receiver tests), no side-set, the SET
// group on the OUT pins as programs use it, thresholds 1 to 32.
`default_nettype none
module coder_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any
);
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;

    wire [15:0] c_clkdiv = cfg[166:151];
    wire [7:0] c_clkfrac = cfg[150:143];
    wire c_autopull = cfg[119];
    wire c_out_right = cfg[117];
    wire [5:0] c_push_thresh = cfg[116:111];
    wire [5:0] c_pull_thresh = cfg[110:105];
    wire [3:0] c_out_base = cfg[104:101];
    wire [4:0] c_out_count = cfg[100:96];
    wire [3:0] c_set_base = cfg[95:92];
    wire [2:0] c_set_count = cfg[91:89];
    wire [2:0] c_side_count = cfg[84:82];
    wire c_tx_code = cfg[77];
    wire c_rx_code = cfg[76];
    wire c_nrzi = cfg[75];
    wire c_stuff_ones = cfg[74];
    wire c_manchester = cfg[72];
    wire [2:0] c_stuff_len = cfg[71:69];
    wire [4:0] c_bit_steps = cfg[68:64];
    wire [31:0] c_crc_poly = cfg[63:32];

    wire i_enable = i_any[93];
    wire i_restart = i_any[92];
    wire [15:0] i_fetched = i_any[91:76];
    wire i_hold = i_any[75];
    wire i_forced = i_any[74];
    wire [15:0] i_forced_instr = i_any[73:58];
    wire [31:0] i_tx_head = i_any[33:2];
    wire i_tx_empty = i_any[1];

    always @* begin
        assume(c_clkdiv == 0 && c_clkfrac == 0 && !i_hold);
        assume(c_tx_code && !c_rx_code);
        assume(c_side_count == 0);
        assume(c_set_base == c_out_base && c_set_count >= 1 && c_out_count >= 1);
        assume(c_push_thresh >= 1 && c_push_thresh <= 32);
        assume(c_pull_thresh >= 1 && c_pull_thresh <= 32);
    end

    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire [15:0] o_out_mask = out[117:102];
    wire [15:0] o_out_val = out[101:86];

    // Probes (`connect -set` in coder.sby).
    wire [31:0] p_osr, p_crc;
    wire [5:0] p_osr_count;
    wire [4:0] p_delay, p_pace;
    wire [2:0] p_run;
    wire p_level, p_half, p_complete;
    wire [16:0] p_div_counter;

    function automatic [31:0] crc_step(input [31:0] crc, input [31:0] poly, input d);
        crc_step = (crc[31] != d) ? ((crc << 1) ^ poly) : (crc << 1);
    endfunction

    wire running = i_enable || i_forced;
    wire step = running && !i_restart;
    wire issue = step && p_delay == 0;
    wire [15:0] instr = i_forced ? i_forced_instr : i_fetched;
    wire [2:0] op = instr[15:13];
    wire line_out = op == 3'd3 && instr[7:5] == 3'd0;
    wire line_set = op == 3'd7 && instr[7:5] == 3'd0;
    wire line_op = issue && (line_out || line_set);

    // The bit that `out` sends: the first of OSR, or of the TX FIFO head
    // when autopull refills it.
    wire refill = c_autopull && p_osr_count >= c_pull_thresh;
    wire [31:0] osr_src = refill ? i_tx_head : p_osr;
    wire bit_ = c_out_right ? osr_src[0] : osr_src[31];
    wire fifo_wait = line_out && refill && i_tx_empty;

    wire period_wait = p_pace != 0;
    wire stuff_due = !c_manchester && c_stuff_len != 0 && p_run >= c_stuff_len;
    wire half_due = c_manchester && p_half;
    // The extra period: a stuff bit, or the second half of a Manchester bit.
    wire extra = line_op && !period_wait && (stuff_due || half_due);
    wire extra_level = c_manchester ? p_level : (c_stuff_ones ? (c_nrzi && !p_level) : !p_level);
    wire send = line_op && !period_wait && !extra && !(line_out && fifo_wait);
    wire data_level = c_manchester ? !bit_ : (c_nrzi ? (bit_ ? p_level : !p_level) : bit_);
    wire set_level = instr[0];

    wire [3:0] pin0 = c_out_base;
    wire [3:0] pin1 = c_out_base + 4'd1;

    always @* if (!init) begin
        assert(p_div_counter == 0);
        // The instruction completes exactly when it sends.
        if (line_op) assert(p_complete == send);
        // What goes on the line.
        if (extra || (send && line_out)) begin
            assert(o_out_mask[pin0] && o_out_val[pin0] == (extra ? extra_level : data_level));
            if (c_out_count >= 2)
                assert(o_out_mask[pin1] && o_out_val[pin1] == !(extra ? extra_level : data_level));
        end
        if (send && line_set) assert(o_out_mask[pin0] && o_out_val[pin0] == set_level);
        // Nothing while the period runs, or while autopull waits.
        if (line_op && !extra && !send) assert(o_out_mask == 0 && !p_complete);
    end

    // The coder state after the step.
    reg e_valid = 0;
    reg e_level, e_half;
    reg [2:0] e_run;
    reg [4:0] e_pace;
    reg [31:0] e_crc;
    reg e_check_crc;
    always @(posedge clk) begin
        e_valid <= !init && !i_restart;
        e_level <= p_level; e_half <= p_half; e_run <= p_run; e_crc <= p_crc; e_check_crc <= 1;
        e_pace <= (step && period_wait) ? p_pace - 1 : p_pace;
        if (extra) begin
            e_level <= extra_level;
            e_run <= c_stuff_ones ? 3'd0 : 3'd1;
            if (c_manchester) e_half <= 0;
            e_pace <= c_bit_steps;
        end else if (send && line_out) begin
            e_level <= c_manchester ? bit_ : data_level;
            e_run <= c_stuff_ones ? (bit_ ? p_run + 3'd1 : 3'd0) : (data_level == p_level ? p_run + 3'd1 : 3'd1);
            if (c_manchester) e_half <= 1;
            e_crc <= crc_step(p_crc, c_crc_poly, bit_);
            e_pace <= c_bit_steps;
        end else if (send && line_set) begin
            e_level <= set_level;
            e_run <= 0;
            e_half <= 0;
            e_pace <= c_bit_steps;
        end
        // `mov crc` loads the CRC (isa.sby checks that).
        if (p_complete && op == 3'd5 && instr[7:5] == 3'd3) e_check_crc <= 0;
    end
    always @* if (!init && e_valid) begin
        assert(p_level == e_level);
        assert(p_half == e_half);
        assert(p_pace == e_pace);
        if (!c_manchester) assert(p_run == e_run);
        if (e_check_crc) assert(p_crc == e_crc);
    end

    always @* begin
        cover(!init && extra && !c_manchester && c_stuff_ones && c_nrzi);
        cover(!init && extra && !c_manchester && !c_stuff_ones);
        cover(!init && extra && c_manchester);
        cover(!init && send && line_out && c_nrzi && !bit_);
    end
endmodule
