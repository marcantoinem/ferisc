// Formal check of the Tiny Tapeout wrapper (tt_um_marcantoinem_ferisc in
// rtl/spade/main.spade) against the pin tables of docs/architecture.md, with the
// core cut out (its outputs free), for every input sequence:
//   - host SPI: SCK is ui[0], CS ui[1], MOSI ui[2] and, for quad mode, lanes
//     3 to 1 on ui[5:3]; MISO is uo[7] and, in quad mode, lanes 3 to 1 are
//     uo[6:4] instead of GPIO outputs 12 to 14;
//   - GPIO inputs 0 to 7 are uio_in, 8 to 12 are ui[7:3], 13 to 15 read 0,
//     all through two flops (a step sees the pads of two clocks before);
//   - GPIO outputs 0 to 7 drive uio_out, enabled by their direction bits
//     on uio_oe, 8 to 14 drive uo[6:0], 15 drives nothing;
//   - the core's reset is rst_n inverted, registered once, and set from
//     power-up.
`default_nettype none
module top_formal (
    input wire clk,
    input wire [7:0] ui_in,
    input wire [7:0] uio_in,
    input wire ena,
    input wire rst_n
);
    wire [7:0] uo_out, uio_out, uio_oe;
    \tt_um_marcantoinem_ferisc dut (
        .ui_in(ui_in), .uo_out(uo_out), .uio_in(uio_in), .uio_out(uio_out), .uio_oe(uio_oe),
        .ena(ena), .clk(clk), .rst_n(rst_n));

    // Probes, connected in top.sby: what the core gets and gives.
    wire p_rst, p_sck, p_csn;
    wire [3:0] p_din;
    wire [15:0] p_in_vec, p_in_meta;
    wire [36:0] p_pads;
    wire [15:0] c_out = p_pads[36:21];
    wire [15:0] c_dir = p_pads[20:5];
    wire [3:0] c_miso = p_pads[4:1];
    wire c_quad = p_pads[0];

    // ------------------------------------------------------------ reference
    // GPIO inputs as the table numbers them.
    wire [15:0] gpio_in = {3'b000, ui_in[7:3], uio_in};
    reg [15:0] in1, in2;           // the pads, 1 and 2 clocks ago
    reg rst_n1;
    reg [1:0] age = 0;             // clocks since power-up, up to 2
    always @(posedge clk) begin
        in1 <= gpio_in;
        in2 <= in1;
        rst_n1 <= rst_n;
        if (age != 2) age <= age + 1;
    end

    // ------------------------------------------------------------ checks
    always @* begin
        // Host port pins.
        assert(p_sck == ui_in[0]);
        assert(p_csn == ui_in[1]);
        assert(p_din == ui_in[5:2]);
        assert(uo_out[7] == c_miso[0]);
        // GPIO outputs.
        assert(uio_out == c_out[7:0]);
        assert(uio_oe == c_dir[7:0]);
        assert(uo_out[3:0] == c_out[11:8]);
        assert(uo_out[6:4] == (c_quad ? c_miso[3:1] : c_out[14:12]));
        // Reset: set at power-up, then rst_n of the clock before.
        if (age == 0) assert(p_rst);
        else assert(p_rst == !rst_n1);
        // GPIO inputs, through two flops.
        if (age >= 1) assert(p_in_meta == in1);
        if (age == 2) assert(p_in_vec == in2);
    end

    // ------------------------------------------------------------ covers
    always @* begin
        cover(age == 2 && c_quad && uo_out[6:4] == 3'b101 && !p_rst);
        cover(age == 2 && p_in_vec == 16'h1FA5);
    end
endmodule
