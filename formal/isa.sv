// Formal check of the instruction set: one state machine of the generated
// chip (rtl/spade/sm.spade as Verilog) against a reference model of every
// instruction written from docs/isa.md, for every instruction word, every
// register value, every configuration and every input.
//
// At each step the reference reads the registers before the step (probed
// in the design), the instruction, the configuration and the inputs, and
// says what the step must do: stall or complete, the next PC, X, Y, ISR,
// OSR and their counts, the delay, the CRC register (loaded by `mov`),
// the pins and pin directions written (instruction and side-set), the
// FIFO push and pop, the IRQ flags set and cleared, and the FDEBUG stall
// flags. The design must agree on all of it.
//
// The proof is by induction (from any state, not only from reset), so it
// covers every reachable state, with any clock divider and host holds.
// Out of scope here, with their own checks: when the divider ticks
// (clkdiv.sby), the line operations of the coder (coder.sby and
// coder_rx.sby; the coder may be on for every other instruction), the FIFOs and the program memory (fifo.sby, fifo_latch.sby, the
// whole-chip tests). The thresholds are the ones the host can program
// (1 to 32).
`default_nettype none
module isa_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [125:0] i_any
);
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;

    // ------------------------------------------------------------ configuration
    wire [7:0] c_wrap_bottom = cfg[142:135];
    wire [7:0] c_wrap_top = cfg[134:127];
    wire [3:0] c_jmp_pin = cfg[126:123];
    wire c_jmp_irq = cfg[122];
    wire c_wait_timeout = cfg[121];
    wire c_autopush = cfg[120];
    wire c_autopull = cfg[119];
    wire c_in_right = cfg[118];
    wire c_out_right = cfg[117];
    wire [5:0] c_push_thresh = cfg[116:111];
    wire [5:0] c_pull_thresh = cfg[110:105];
    wire [3:0] c_out_base = cfg[104:101];
    wire [4:0] c_out_count = cfg[100:96];
    wire [3:0] c_set_base = cfg[95:92];
    wire [2:0] c_set_count = cfg[91:89];
    wire [3:0] c_side_base = cfg[88:85];
    wire [2:0] c_side_count = cfg[84:82];
    wire [3:0] c_in_base = cfg[81:78];
    wire c_tx_code = cfg[77];
    wire c_rx_code = cfg[76];
    wire [31:0] c_crc_mask = cfg[31:0];

    // ------------------------------------------------------------ inputs
    wire i_enable = i_any[93];
    wire i_restart = i_any[92];
    wire [15:0] i_fetched = i_any[91:76];
    wire i_hold = i_any[75];
    wire i_forced = i_any[74];
    wire [15:0] i_forced_instr = i_any[73:58];
    wire [15:0] i_in_vec = i_any[57:42];
    wire [7:0] i_irq = i_any[41:34];
    wire [31:0] i_tx_head = i_any[33:2];
    wire i_tx_empty = i_any[1];
    wire i_rx_full = i_any[0];
    wire [31:0] i_time = i_any[125:94];

    // Thresholds 1 to 32; any clock divider, any hold. The line coder may
    // be on, but the line operations it takes over (`out pins` with
    // tx_code, `in pins` with rx_code, `set pins` with either) are
    // coder.sby's and coder_rx.sby's.
    wire [15:0] instr_any = i_any[74] ? i_any[73:58] : i_any[91:76];
    always @* begin
        assume(!(c_tx_code && instr_any[15:13] == 3'd3 && instr_any[7:5] == 3'd0));
        assume(!(c_rx_code && instr_any[15:13] == 3'd2 && instr_any[7:5] == 3'd0));
        assume(!((c_tx_code || c_rx_code) && instr_any[15:13] == 3'd7 && instr_any[7:5] == 3'd0));
        assume(c_push_thresh >= 1 && c_push_thresh <= 32);
        assume(c_pull_thresh >= 1 && c_pull_thresh <= 32);
    end

    // ------------------------------------------------------------ the design
    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire [7:0] o_pc = out[133:126];
    wire [7:0] o_fetch_addr = out[125:118];
    wire [15:0] o_out_mask = out[117:102];
    wire [15:0] o_out_val = out[101:86];
    wire [15:0] o_dir_mask = out[85:70];
    wire [15:0] o_dir_val = out[69:54];
    wire o_tx_pop = out[53];
    wire o_rx_push = out[52];
    wire [31:0] o_rx_word = out[51:20];
    wire [7:0] o_irq_set = out[19:12];
    wire [7:0] o_irq_clr = out[11:4];
    wire o_forced_done = out[3];
    wire o_rx_stall = out[1];
    wire o_tx_stall = out[0];
    wire o_late = out[134];

    // Registers of the design (`connect -set` in isa.sby).
    wire [31:0] p_x, p_y, p_isr, p_osr, p_crc;
    wire [5:0] p_isr_count, p_osr_count;
    wire [4:0] p_delay;
    wire [16:0] p_div_counter;
    wire [7:0] pc = o_pc;

    // ------------------------------------------------------------ helpers
    function automatic [15:0] rotl16(input [15:0] v, input [3:0] n);
        rotl16 = (v << n) | (v >> (5'd16 - {1'b0, n}));
    endfunction
    function automatic [15:0] rotr16(input [15:0] v, input [3:0] n);
        rotr16 = (v >> n) | (v << (5'd16 - {1'b0, n}));
    endfunction
    // Pins base .. base + count - 1, modulo 16.
    function automatic [15:0] group(input [3:0] base, input [4:0] count);
        group = rotl16(count >= 16 ? 16'hFFFF : ((16'd1 << count) - 16'd1), base);
    endfunction
    function automatic [31:0] mask32(input [5:0] n);  // n in 1..32
        mask32 = n >= 32 ? 32'hFFFF_FFFF : ((32'd1 << n) - 32'd1);
    endfunction
    function automatic [31:0] rev32(input [31:0] v);
        integer k;
        for (k = 0; k < 32; k = k + 1) rev32[k] = v[31 - k];
    endfunction
    function automatic [5:0] sat32(input [5:0] a, input [5:0] b);
        sat32 = ({1'b0, a} + {1'b0, b} >= 7'd32) ? 6'd32 : a + b;
    endfunction

    // ------------------------------------------------------------ reference
    wire running = i_enable || i_forced;
    // A step: the divider's tick (clkdiv.sby proves when it comes), the
    // machine running, and the program memory not held by the host.
    wire step = p_div_counter == 0 && running && !i_restart && !i_hold;
    wire issue = step && p_delay == 0;
    wire [15:0] instr = i_forced ? i_forced_instr : i_fetched;
    wire [2:0] op = instr[15:13];
    wire [2:0] arg = instr[7:5];
    wire [4:0] lo5 = instr[4:0];
    wire [5:0] cnt = lo5 == 0 ? 6'd32 : {1'b0, lo5};

    // Side-set and delay: the top side_count bits of [12:8], then the delay.
    wire [2:0] side_bits = c_side_count > 5 ? 3'd5 : c_side_count;
    wire [4:0] sd = instr[12:8];
    wire [4:0] side_val = sd >> (3'd5 - side_bits);
    wire [4:0] delay_val = sd & ((5'd1 << (3'd5 - side_bits)) - 5'd1);

    // Input pins as `in pins` and `mov pins` read them.
    wire [31:0] in_pins = {16'd0, rotr16(i_in_vec, c_in_base)};
    wire osr_empty = p_osr_count >= c_pull_thresh;

    // jmp
    reg jmp_taken;
    always @* case (arg)
        3'd0: jmp_taken = 1;
        3'd1: jmp_taken = p_x == 0;
        3'd2: jmp_taken = p_x != 0;
        3'd3: jmp_taken = p_y == 0;
        3'd4: jmp_taken = p_y != 0;
        3'd5: jmp_taken = p_x != p_y;
        3'd6: jmp_taken = c_jmp_irq ? i_irq[c_jmp_pin[2:0]] : i_in_vec[c_jmp_pin];
        default: jmp_taken = !osr_empty;
    endcase

    // wait
    reg wait_cond;
    always @* case (instr[6:5])
        2'd0: wait_cond = i_in_vec[lo5[3:0]] == instr[7];
        2'd1: wait_cond = i_in_vec[(c_in_base + lo5[3:0]) & 4'hF] == instr[7];
        2'd2: wait_cond = i_irq[lo5[2:0]] == instr[7];
        // the shared clock against the deadline in Y, modulo 2^32
        default: wait_cond = ($signed(i_time - p_y) >= 0) == instr[7];
    endcase
    wire wait_gives_up = c_wait_timeout && p_x == 0;

    // in
    reg [31:0] in_src;
    always @* case (arg)
        3'd0: in_src = in_pins;
        3'd1: in_src = p_x;
        3'd2: in_src = p_y;
        3'd6: in_src = p_isr;
        3'd7: in_src = p_osr;
        default: in_src = 0;
    endcase
    wire [31:0] in_data = in_src & mask32(cnt);
    wire [63:0] isr_wide_r = ({32'd0, p_isr} >> cnt) | ({32'd0, in_data} << (6'd32 - cnt));
    wire [63:0] isr_wide_l = ({32'd0, p_isr} << cnt) | {32'd0, in_data};
    wire [31:0] isr_shifted = c_in_right ? isr_wide_r[31:0] : isr_wide_l[31:0];
    wire [5:0] isr_count_shifted = sat32(p_isr_count, cnt);
    wire in_push = c_autopush && isr_count_shifted >= c_push_thresh;
    wire in_stall = in_push && i_rx_full;

    // out
    wire refill = c_autopull && osr_empty;
    wire out_stall = refill && i_tx_empty;
    wire [31:0] osr_src = refill ? i_tx_head : p_osr;
    wire [5:0] osr_count_src = refill ? 6'd0 : p_osr_count;
    wire [63:0] osr_wide_r = {32'd0, osr_src} >> cnt;
    wire [63:0] osr_wide_l = {32'd0, osr_src} << cnt;
    wire [31:0] out_data = c_out_right ? (osr_src & mask32(cnt)) : osr_wide_l[63:32];
    wire [31:0] osr_shifted = c_out_right ? osr_wide_r[31:0] : osr_wide_l[31:0];

    // push / pull
    wire is_pull = instr[7];
    wire push_go = !instr[6] || p_isr_count >= c_push_thresh;
    wire pull_go = !instr[6] || osr_empty;
    wire pp_stall = is_pull ? (pull_go && instr[5] && i_tx_empty) : (push_go && instr[5] && i_rx_full);

    // mov
    reg [31:0] mov_src;
    always @* case (instr[2:0])
        3'd0: mov_src = in_pins;
        3'd1: mov_src = p_x;
        3'd2: mov_src = p_y;
        3'd4: mov_src = c_out_right ? rev32(p_crc) : p_crc;
        3'd5: mov_src = i_tx_empty ? 32'hFFFF_FFFF : 32'd0;
        3'd6: mov_src = p_isr;
        3'd7: mov_src = p_osr;
        default: mov_src = instr[4:3] == 2'd3 ? i_time : 32'd0;
    endcase
    wire [31:0] mov_val = instr[4:3] == 2'd1 ? ~mov_src : instr[4:3] == 2'd2 ? rev32(mov_src) : mov_src;

    // Stall, completion.
    reg stall;
    always @* case (op)
        3'd1: stall = !wait_cond && !wait_gives_up;
        3'd2: stall = in_stall;
        3'd3: stall = out_stall;
        3'd4: stall = pp_stall;
        default: stall = 0;
    endcase
    wire complete = issue && !stall;

    // Next registers when the instruction completes.
    wire [7:0] pc_seq = i_forced ? pc : (pc == c_wrap_top ? c_wrap_bottom : pc + 8'd1);
    reg [7:0] r_pc;
    reg [31:0] r_x, r_y, r_isr, r_osr, r_crc;
    reg [5:0] r_isr_count, r_osr_count;
    reg [15:0] r_out_mask, r_out_val, r_dir_mask, r_dir_val;
    reg r_push, r_pop;
    reg [31:0] r_word;
    reg [7:0] r_irq_set, r_irq_clr;
    always @* begin
        r_pc = pc_seq;
        r_x = p_x; r_y = p_y; r_isr = p_isr; r_osr = p_osr; r_crc = p_crc;
        r_isr_count = p_isr_count; r_osr_count = p_osr_count;
        r_out_mask = 0; r_out_val = 0; r_dir_mask = 0; r_dir_val = 0;
        r_push = 0; r_pop = 0; r_word = 0; r_irq_set = 0; r_irq_clr = 0;
        case (op)
            3'd0: begin  // jmp
                if (jmp_taken) r_pc = {pc[7:5], lo5};
                if (arg == 3'd2 && p_x != 0) r_x = p_x - 1;
                if (arg == 3'd4 && p_y != 0) r_y = p_y - 1;
                if (arg == 3'd6 && c_jmp_irq && jmp_taken) r_irq_clr[c_jmp_pin[2:0]] = 1;
            end
            3'd1: begin  // wait (completes on its condition, or gives up)
                if (instr[6:5] == 2'd2 && instr[7] && !wait_gives_up) r_irq_clr[lo5[2:0]] = 1;
            end
            3'd2: begin  // in
                if (in_push) begin
                    r_push = 1; r_word = isr_shifted; r_isr = 0; r_isr_count = 0;
                end else begin
                    r_isr = isr_shifted; r_isr_count = isr_count_shifted;
                end
            end
            3'd3: begin  // out
                r_osr = osr_shifted; r_osr_count = sat32(osr_count_src, cnt); r_pop = refill;
                case (arg)
                    3'd0: begin r_out_mask = group(c_out_base, c_out_count); r_out_val = rotl16(out_data[15:0], c_out_base); end
                    3'd1: r_x = out_data;
                    3'd2: r_y = out_data;
                    3'd4: begin r_dir_mask = group(c_out_base, c_out_count); r_dir_val = rotl16(out_data[15:0], c_out_base); end
                    3'd5: r_pc = out_data[7:0];
                    3'd6: begin r_isr = out_data; r_isr_count = cnt; end
                    default: ;
                endcase
            end
            3'd4: begin  // push / pull
                if (!is_pull && push_go) begin
                    r_push = !i_rx_full; r_word = p_isr; r_isr = 0; r_isr_count = 0;
                end
                if (is_pull && pull_go) begin
                    r_osr = i_tx_empty ? p_x : i_tx_head; r_pop = !i_tx_empty; r_osr_count = 0;
                end
            end
            3'd5: begin  // mov
                case (arg)
                    3'd0: begin r_out_mask = group(c_out_base, c_out_count); r_out_val = rotl16(mov_val[15:0], c_out_base); end
                    3'd1: r_x = mov_val;
                    3'd2: r_y = mov_val;
                    3'd3: r_crc = (c_out_right ? rev32(mov_val) : mov_val) & c_crc_mask;
                    3'd5: r_pc = mov_val[7:0];
                    3'd6: begin r_isr = mov_val; r_isr_count = 0; end
                    3'd7: begin r_osr = mov_val; r_osr_count = 0; end
                    default: ;
                endcase
            end
            3'd6: begin  // irq
                if (instr[6]) r_irq_clr[instr[2:0]] = 1; else r_irq_set[instr[2:0]] = 1;
            end
            default: begin  // set
                case (arg)
                    3'd0: begin r_out_mask = group(c_set_base, {2'd0, c_set_count}); r_out_val = rotl16({11'd0, lo5}, c_set_base); end
                    3'd1: r_x = {27'd0, lo5};
                    3'd2: r_y = {27'd0, lo5};
                    3'd4: begin r_dir_mask = group(c_set_base, {2'd0, c_set_count}); r_dir_val = rotl16({11'd0, lo5}, c_set_base); end
                    default: ;
                endcase
            end
        endcase
    end

    // Side-set: driven on every issue, stalled or not, over the pins of the
    // instruction where the groups overlap.
    wire [15:0] side_mask = issue ? group(c_side_base, {2'd0, side_bits}) : 16'd0;
    wire [15:0] side_vals = rotl16({11'd0, side_val}, c_side_base);
    wire [15:0] instr_mask = complete ? r_out_mask : 16'd0;
    wire [15:0] e_out_mask = instr_mask | side_mask;
    wire [15:0] e_out_val = (((complete ? r_out_val : 16'd0) & ~side_mask) | (side_vals & side_mask)) & e_out_mask;

    // ------------------------------------------------------------ checks
    // What the step does now (outputs), and the registers after it.
    always @* if (!init) begin
        // Invariant: the counts never go above 32.
        assert(p_isr_count <= 32 && p_osr_count <= 32);

        assert(o_out_mask == e_out_mask);
        assert(o_out_val == e_out_val);
        assert(o_dir_mask == (complete ? r_dir_mask : 16'd0));
        assert(o_dir_val == (complete ? r_dir_val : 16'd0));
        assert(o_rx_push == (complete && r_push));
        if (complete && r_push) assert(o_rx_word == r_word);
        assert(o_tx_pop == (complete && r_pop));
        assert(o_irq_set == (complete ? r_irq_set : 8'd0));
        assert(o_irq_clr == (complete ? r_irq_clr : 8'd0));
        assert(o_forced_done == (complete && i_forced));
        assert(o_fetch_addr == (i_restart ? 8'd0 : complete ? r_pc : pc));
        // FDEBUG: waited on a full RX FIFO (or dropped a word), on an
        // empty TX FIFO.
        assert(o_rx_stall == (issue && ((op == 3'd2 && in_stall) || (op == 3'd4 && !is_pull && push_go && i_rx_full))));
        assert(o_tx_stall == (issue && ((op == 3'd3 && out_stall) || (op == 3'd4 && is_pull && pull_go && instr[5] && i_tx_empty))));
        // FDEBUG: a wait for the clock that completes a step or more after
        // its deadline (a step takes clkdiv + 1 cycles, or one more with a
        // fraction).
        assert(o_late == (issue && op == 3'd1 && instr[7:5] == 3'b111 && $signed(i_time - p_y) >= 0
                          && (i_time - p_y) >= cfg[166:151] + 32'd1 + (cfg[150:143] != 0)));
    end

    // The expected registers after this step, compared at the next cycle.
    reg e_valid = 0;
    reg [7:0] e_pc;
    reg [31:0] e_x, e_y, e_isr, e_osr, e_crc;
    reg [5:0] e_isr_count, e_osr_count;
    reg [4:0] e_delay;
    always @(posedge clk) begin
        e_valid <= !init;
        if (i_restart) begin
            e_pc <= 0; e_x <= 0; e_y <= 0; e_isr <= 0; e_osr <= 0; e_crc <= 0;
            e_isr_count <= 0; e_osr_count <= 32; e_delay <= 0;
        end else if (complete) begin
            e_pc <= r_pc; e_x <= r_x; e_y <= r_y; e_isr <= r_isr; e_osr <= r_osr; e_crc <= r_crc;
            e_isr_count <= r_isr_count; e_osr_count <= r_osr_count; e_delay <= delay_val;
        end else begin
            // A stall, a delay step, a cycle between steps or a stopped
            // machine: nothing moves but the delay count, and X counting
            // down a bounded `wait`.
            e_pc <= pc; e_y <= p_y; e_isr <= p_isr; e_osr <= p_osr; e_crc <= p_crc;
            e_isr_count <= p_isr_count; e_osr_count <= p_osr_count;
            e_x <= (issue && op == 3'd1 && c_wait_timeout && p_x != 0) ? p_x - 1 : p_x;
            e_delay <= (step && p_delay != 0) ? p_delay - 1 : p_delay;
        end
    end
    always @* if (!init && e_valid) begin
        assert(pc == e_pc);
        assert(p_x == e_x);
        assert(p_y == e_y);
        assert(p_isr == e_isr);
        assert(p_isr_count == e_isr_count);
        assert(p_osr == e_osr);
        assert(p_osr_count == e_osr_count);
        assert(p_delay == e_delay);
        assert(p_crc == e_crc);
    end

    // Every instruction completes somewhere, and a few interesting steps
    // are reachable.
    genvar g;
    generate for (g = 0; g < 8; g = g + 1) begin : each_op
        always @* cover(!init && complete && op == g);
    end endgenerate
    always @* begin
        cover(!init && complete && op == 3'd3 && refill && in_push == 0);
        cover(!init && complete && op == 3'd2 && in_push);
        cover(!init && issue && op == 3'd1 && c_wait_timeout && !wait_cond && p_x == 1);
        cover(!init && complete && op == 3'd0 && arg == 3'd6 && c_jmp_irq && jmp_taken);
        cover(!init && complete && op == 3'd1 && instr[7:5] == 3'b111 && i_time == p_y);
        cover(!init && o_late);
    end
endmodule
