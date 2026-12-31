// Formal check of the clock divider of a state machine (chip/src/sm/main.spade,
// div_counter and div_frac), for every integer part D (0 to 65535) and
// every fraction F (0 to 255), against the ideal divider of period
// P = D + 1 + F / 256 cycles.
//
// The k-th step (counted from 0, the first one right after reset) comes
// at cycle floor(k * P): the steps never drift from the ideal ones, and
// each is less than one cycle late. It follows from the invariant
//
//     256 * (c + div_counter) + div_frac == k * (256 * (D + 1) + F)
//
// where c is the number of cycles and k the number of steps since reset:
// at a step div_counter is 0, so 256 * c + div_frac = k * 256 * P with
// div_frac < 256. The proof is by induction on the cycles, so it holds
// however long the divider runs. The rest of the state machine (program,
// pins, FIFOs) is free.
`default_nettype none
module clkdiv_formal (
    input wire clk,
    input wire [166:0] cfg_any,
    input wire [125:0] i_any
);
    // One cycle of reset, then neither a restart nor a hold, and the same
    // divider all along (the other fields of the configuration and the
    // other inputs are free).
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;
    wire rst = init;
    always @(posedge clk) if (!init) assume($stable(cfg_any[166:143]));
    wire [15:0] d = cfg_any[166:151];
    wire [7:0] f = cfg_any[150:143];
    // SmInputs, first field in the top bits: enable, restart, fetched, hold.
    always @* assume(!i_any[92] && !i_any[75]);

    wire [134:0] out;
    (* keep *) \ferisc::sm::sm dut (.clk_i(clk), .rst_i(rst), .cfg_i(cfg_any), .i_i(i_any), .output__(out));

    // Probes (`connect -set` in clkdiv.sby).
    wire [16:0] p_counter;
    wire [7:0] p_frac;
    wire p_tick;

    // c: cycles since the end of reset; ideal: 256 times the ideal time of
    // the next step, k * 256 * P after k steps (added up, so the proof
    // needs no multiplication).
    reg [47:0] c = 0, ideal = 0;
    reg [7:0] k = 0;
    wire [47:0] period = {24'd0, d, 8'd0} + 48'd256 + {40'd0, f};
    always @(posedge clk) begin
        if (rst) begin
            c <= 0;
            ideal <= 0;
            k <= 0;
        end else begin
            c <= c + 1;
            if (p_tick) begin
                ideal <= ideal + period;
                if (k != 8'hFF) k <= k + 1;
            end
        end
    end

    always @* begin
        if (!rst) begin
            assert(p_tick == (p_counter == 0));
            assert({c[39:0] + {23'd0, p_counter}, 8'd0} + {40'd0, p_frac} == ideal);
            // So at a step, cycle c = floor(ideal / 256): never late by a
            // whole cycle, never early.
            if (p_tick) assert(ideal[47:8] == c[39:0]);
        end
    end

    // The interesting cases are reachable: a run of steps with a fraction
    // that carries, and a divider that is not 1.
    always @* cover(!rst && k == 8'd5 && f == 8'd96 && d == 16'd2);
endmodule
