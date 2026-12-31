// chip/test/tb.v for the SDF runs: the same wrapper, plus the back-annotation of
// the SDF given with +sdf=<file> (chip/test/sdf/Makefile).
`timescale 1ns/1ps

module tb;
    reg clk = 0;
    reg rst_n = 0;
    reg ena = 1;
    reg [7:0] ui_in = 0;
    reg [7:0] uio_in = 0;
    wire [7:0] uo_out, uio_out, uio_oe;

    tt_um_marcantoinem_ferisc dut (
        .clk(clk), .rst_n(rst_n), .ena(ena),
        .ui_in(ui_in), .uo_out(uo_out),
        .uio_in(uio_in), .uio_out(uio_out), .uio_oe(uio_oe)
    );

    reg [8*512-1:0] sdf_file;
    initial begin
        if ($value$plusargs("sdf=%s", sdf_file)) begin
            $display("SDF annotating %0s", sdf_file);
            $sdf_annotate(sdf_file, tb.dut);
        end else begin
            $display("ERROR: no +sdf= file");
            $finish;
        end
    end
endmodule
