// Formal check of the receive side of the line coder (chip/src/sm/line_coder.spade) against
// the rules of docs/line-coder.md, for every coder configuration, every
// coder state, every instruction and every input.
//
// From the coder state before a step (last line level, run length, half
// bit, steps left in the bit period, previous sample, CRC), the reference
// says what a receiving line operation (`in pins` or `set pins` with
// `rx_code`) must do:
//   - wait while the bit period since the previous one has not passed;
//   - when a stuff bit is due, spend one period on it: sample it, flag a
//     stuff error (IRQ 4 + n) when it has the wrong level, drop it, and
//     not complete;
//   - in Manchester mode, sample the first half of the bit in a period of
//     its own; the second half is the bit, and two equal halves are an
//     error;
//   - otherwise decode the bit (NRZ, or NRZI: no change is a one), shift it
//     into ISR (autopush included), step the CRC with it, and complete;
//   - `set pins` tells the coder the line level and starts a new run.
// With `resync`, an edge of the pin moves the next sample to the middle of
// the period that starts with it (the bit timer reloads to just under half
// a period; one step more when the edge comes on a sample).
// The design must agree on the completion, the stuff error flag, ISR and
// its count, the CRC and the coder state. Induction from any state.
//
// Assumed: one step per cycle (clkdiv.sby), transmit side off (coder.sby),
// thresholds 1 to 32.
`default_nettype none
module coder_rx_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any
);
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;

    wire [15:0] c_clkdiv = cfg[166:151];
    wire [7:0] c_clkfrac = cfg[150:143];
    wire c_autopush = cfg[120];
    wire c_in_right = cfg[118];
    wire [5:0] c_push_thresh = cfg[116:111];
    wire [5:0] c_pull_thresh = cfg[110:105];
    wire [3:0] c_in_base = cfg[81:78];
    wire c_tx_code = cfg[77];
    wire c_rx_code = cfg[76];
    wire c_nrzi = cfg[75];
    wire c_stuff_ones = cfg[74];
    wire c_resync = cfg[73];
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
    wire [15:0] i_in_vec = i_any[57:42];
    wire i_rx_full = i_any[0];

    always @* begin
        assume(c_clkdiv == 0 && c_clkfrac == 0 && !i_hold);
        assume(c_rx_code && !c_tx_code);
        assume(c_push_thresh >= 1 && c_push_thresh <= 32);
        assume(c_pull_thresh >= 1 && c_pull_thresh <= 32);
    end

    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire o_stuff_err = out[2];
    wire o_rx_push = out[52];
    wire [31:0] o_rx_word = out[51:20];

    // Probes (`connect -set` in coder_rx.sby).
    wire [31:0] p_isr, p_crc;
    wire [5:0] p_isr_count;
    wire [4:0] p_delay, p_pace;
    wire [2:0] p_run;
    wire p_level, p_half, p_last, p_complete;
    wire [16:0] p_div_counter;

    function automatic [31:0] crc_step(input [31:0] crc, input [31:0] poly, input d);
        crc_step = (crc[31] != d) ? ((crc << 1) ^ poly) : (crc << 1);
    endfunction
    function automatic [31:0] mask32(input [5:0] n);
        mask32 = n >= 32 ? 32'hFFFF_FFFF : ((32'd1 << n) - 32'd1);
    endfunction
    function automatic [5:0] sat32(input [5:0] a, input [5:0] b);
        sat32 = ({1'b0, a} + {1'b0, b} >= 7'd32) ? 6'd32 : a + b;
    endfunction

    wire running = i_enable || i_forced;
    wire step = running && !i_restart;
    wire issue = step && p_delay == 0;
    wire [15:0] instr = i_forced ? i_forced_instr : i_fetched;
    wire [2:0] op = instr[15:13];
    wire line_in = op == 3'd2 && instr[7:5] == 3'd0;
    wire line_set = op == 3'd7 && instr[7:5] == 3'd0;
    wire line_op = issue && (line_in || line_set);
    wire [5:0] cnt = instr[4:0] == 0 ? 6'd32 : {1'b0, instr[4:0]};

    // The first IN pin.
    wire sample = i_in_vec[c_in_base];
    wire edge_ = step && c_resync && sample != p_last;

    wire period_wait = p_pace != 0;
    wire stuff_due = !c_manchester && c_stuff_len != 0 && p_run >= c_stuff_len;
    // Manchester: the first half of the bit takes a period of its own
    // (before `in`); a pending second half of a sent bit before `set`.
    wire half_due = c_manchester && (line_in ? !p_half : p_half);
    wire extra = line_op && !period_wait && (stuff_due || half_due);
    wire stuff_level = c_stuff_ones ? (c_nrzi && !p_level) : !p_level;

    // The decoded bit and where it goes.
    wire bit_ = c_manchester ? sample : (c_nrzi ? sample == p_level : sample);
    wire [31:0] data = {31'd0, bit_} & mask32(cnt);
    wire [63:0] wide_r = ({32'd0, p_isr} >> cnt) | ({32'd0, data} << (6'd32 - cnt));
    wire [63:0] wide_l = ({32'd0, p_isr} << cnt) | {32'd0, data};
    wire [31:0] isr_shifted = c_in_right ? wide_r[31:0] : wide_l[31:0];
    wire [5:0] count_shifted = sat32(p_isr_count, cnt);
    wire push = c_autopush && count_shifted >= c_push_thresh;
    wire in_stall = push && i_rx_full;
    wire send = line_op && !period_wait && !extra && !(line_in && in_stall);

    // The bit timer after a line operation: a period, one step more when
    // an edge comes on the sample itself.
    wire [4:0] period = (edge_ && c_bit_steps != 5'd31) ? c_bit_steps + 5'd1 : c_bit_steps;
    wire [4:0] half_period = c_bit_steps == 0 ? 5'd0 : (c_bit_steps - 5'd1) >> 1;

    always @* if (!init) begin
        assert(p_div_counter == 0);
        assert(p_isr_count <= 32);
        if (line_op) assert(p_complete == send);
        // Stuff error: a stuff bit of the wrong level, or a Manchester bit
        // without its transition (also flagged on each step that `in`
        // waits on a full RX FIFO: the bit is lost then anyway).
        assert(o_stuff_err == ((extra && !c_manchester && sample != stuff_level)
                               || (line_op && line_in && !period_wait && !extra && c_manchester && sample == p_level)));
        if (send && line_in) begin
            assert(o_rx_push == push);
            if (push) assert(o_rx_word == isr_shifted);
        end
    end

    reg e_valid = 0;
    reg e_level, e_half, e_last;
    reg [2:0] e_run;
    reg [4:0] e_pace;
    reg [31:0] e_crc, e_isr;
    reg [5:0] e_isr_count;
    reg e_check_crc, e_check_isr;
    always @(posedge clk) begin
        e_valid <= !init && !i_restart;
        e_level <= p_level; e_half <= p_half; e_run <= p_run; e_crc <= p_crc;
        e_isr <= p_isr; e_isr_count <= p_isr_count;
        e_check_crc <= 1; e_check_isr <= 1;
        e_last <= step ? sample : p_last;
        e_pace <= edge_ ? half_period : (step && period_wait) ? p_pace - 1 : p_pace;
        if (extra) begin
            // A receiver keeps the level it sampled; before `set pins` the
            // extra period stands for the level it implies.
            e_level <= line_in ? sample : (c_manchester ? p_level : stuff_level);
            e_run <= c_stuff_ones ? 3'd0 : 3'd1;
            if (c_manchester) e_half <= !p_half;
            e_pace <= period;
        end else if (send && line_in) begin
            e_level <= sample;
            e_run <= c_stuff_ones ? (bit_ ? p_run + 3'd1 : 3'd0) : (sample == p_level ? p_run + 3'd1 : 3'd1);
            if (c_manchester) e_half <= 0;
            e_crc <= crc_step(p_crc, c_crc_poly, bit_);
            e_isr <= push ? 32'd0 : isr_shifted;
            e_isr_count <= push ? 6'd0 : count_shifted;
            e_pace <= period;
        end else if (send && line_set) begin
            e_level <= instr[0];
            e_run <= 0;
            e_half <= 0;
            e_pace <= period;
        end
        // Other instructions move the CRC and ISR their own way (isa.sby).
        if (p_complete && !(line_in || line_set)) begin
            e_check_crc <= !(op == 3'd5 && instr[7:5] == 3'd3);
            e_check_isr <= 0;
        end
    end
    always @* if (!init && e_valid) begin
        assert(p_level == e_level);
        assert(p_half == e_half);
        assert(p_last == e_last);
        assert(p_pace == e_pace);
        if (!c_manchester) assert(p_run == e_run);
        if (e_check_crc) assert(p_crc == e_crc);
        if (e_check_isr) begin
            assert(p_isr == e_isr);
            assert(p_isr_count == e_isr_count);
        end
    end

    always @* begin
        cover(!init && extra && !c_manchester && sample != stuff_level);
        cover(!init && send && line_in && c_manchester && sample == p_level);
        cover(!init && send && line_in && c_nrzi && !bit_ && c_resync && edge_);
        cover(!init && send && line_in && push);
    end
endmodule
