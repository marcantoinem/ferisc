`timescale 1ns/1ps

// The chip, with the pads of its bidirectional pins: an input reads what the
// chip drives, or 0 (the RP2350's pull-downs).
module tb;
    reg clk = 0;
    reg rst_n = 0;
    reg [7:0] ui_in = 0;
    wire [7:0] uo_out, uio_out, uio_oe;

    wire uart = uo_out[0];

    tt_um_marcantoinem_ferisc dut (
        .clk(clk), .rst_n(rst_n), .ena(1'b1),
        .ui_in(ui_in), .uo_out(uo_out),
        .uio_in(uio_out & uio_oe), .uio_out(uio_out), .uio_oe(uio_oe)
    );
endmodule
