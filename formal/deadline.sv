// The deadline of `wait 1 time`: one state machine of the generated chip on
// the shared clock, with any program, configuration, clock divider and
// inputs, host holds, EXEC instructions, stops and restarts included.
//
// Such a wait that completes on its condition never does so early, and if
// the late flag stays down it does so less than one step after the deadline:
// with CLKDIV 0, in the very cycle where the clock equals Y. So a deadline
// missed for any reason (a late program, a host access, a stopped machine)
// is flagged. And when the machine runs undisturbed at one step per cycle, a
// wait that began in time is never flagged: it completes at the deadline.
// "Early" and "late" are within 2^31 cycles of the deadline.
`default_nettype none
module deadline_formal (
    input wire clk,
    input wire [166:0] cfg,
    input wire [93:0] i_low
);
    reg init = 1'b1;
    reg [31:0] now;
    always @(posedge clk) begin
        init <= 1'b0;
        now <= now + 32'd1;
    end
    wire [125:0] i_any = {now, i_low};
    wire [15:0] instr = i_low[74] ? i_low[73:58] : i_low[91:76];
    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(init), .cfg_i(cfg), .i_i(i_any), .output__(out));
    wire late = out[134];
    wire p_issue, p_complete, p_wait_expired;
    wire [31:0] p_y;
    wire is_wait = instr[15:13] == 3'd1 && instr[7:5] == 3'b111;
    wire [31:0] after = now - p_y;                 // cycles since the deadline
    wire [31:0] step_len = cfg[166:151] + 32'd1 + (cfg[150:143] != 0);

    always @* if (!init) begin
        if (p_complete && is_wait && !p_wait_expired) begin
            assert(!after[31]);
            assert(late || after < step_len);
            if (cfg[166:143] == 0) assert(late || now == p_y);
        end
        if (late) assert(p_complete && is_wait && now != p_y);
    end

    // One step per cycle, undisturbed: the wait stalled in the previous
    // cycle and issues again now.
    reg waited = 0;
    always @(posedge clk)
        waited <= !init && cfg[166:143] == 0 && p_issue && !p_complete && is_wait
                  && !i_low[92] && !i_low[74];
    always @* if (!init && waited && cfg[166:143] == 0 && p_issue && is_wait && !i_low[74]) begin
        assert(!late);
        if (p_complete && !p_wait_expired) assert(now == p_y);
    end

    always @* if (!init) begin
        cover(waited && p_complete && is_wait && now == p_y);
        cover(late);
        cover(p_complete && is_wait && cfg[166:151] == 16'd9 && after == 32'd7);
    end
endmodule
