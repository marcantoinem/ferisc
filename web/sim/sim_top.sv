// Simulation top for the browser simulator: the Tiny Tapeout top unchanged,
// plus read-only probes into each state machine, the IRQ flags and FSTAT
// for the debugger view. The probes only read; the chip is unchanged.
`default_nettype none

module ferisc_sim_top (
    input  wire        clk,
    input  wire        rst_n,
    input  wire [7:0]  ui_in,
    input  wire [7:0]  uio_in,
    output wire [7:0]  uo_out,
    output wire [7:0]  uio_out,
    output wire [7:0]  uio_oe,
    // Per state machine n, 192 bits at [192n +: 192], from the top:
    // X, Y, ISR, OSR, 16 zero bits, the instruction register, PC,
    // {stall, 0, isr_count}, {00, osr_count}, {000, delay}. See sim.cpp.
    output wire [767:0] sm_probe,
    output wire [7:0]  irq,
    output wire [3:0]  enable,
    output wire [31:0] fstat
);
    tt_um_marcantoinem_ferisc dut (
        .clk(clk), .rst_n(rst_n), .ena(1'b1),
        .ui_in(ui_in), .uo_out(uo_out),
        .uio_in(uio_in), .uio_out(uio_out), .uio_oe(uio_oe)
    );

    // State machine 0.
    assign sm_probe[0 +: 192] = {
        dut.\ferisc_core_0 .\slot_0 .\sm_0 .\x , dut.\ferisc_core_0 .\slot_0 .\sm_0 .\y , dut.\ferisc_core_0 .\slot_0 .\sm_0 .\isr , dut.\ferisc_core_0 .\slot_0 .\sm_0 .\osr ,
        16'b0, dut.\ferisc_core_0 .\slot_0 .\sm_0 .\instr , dut.\ferisc_core_0 .\slot_0 .\sm_0 .\pc , dut.\ferisc_core_0 .\slot_0 .\sm_0 .\stall , 1'b0, dut.\ferisc_core_0 .\slot_0 .\sm_0 .\isr_count ,
        2'b0, dut.\ferisc_core_0 .\slot_0 .\sm_0 .\osr_count , 3'b0, dut.\ferisc_core_0 .\slot_0 .\sm_0 .\delay
    };
    // State machine 1.
    assign sm_probe[192 +: 192] = {
        dut.\ferisc_core_0 .\slot_1 .\sm_0 .\x , dut.\ferisc_core_0 .\slot_1 .\sm_0 .\y , dut.\ferisc_core_0 .\slot_1 .\sm_0 .\isr , dut.\ferisc_core_0 .\slot_1 .\sm_0 .\osr ,
        16'b0, dut.\ferisc_core_0 .\slot_1 .\sm_0 .\instr , dut.\ferisc_core_0 .\slot_1 .\sm_0 .\pc , dut.\ferisc_core_0 .\slot_1 .\sm_0 .\stall , 1'b0, dut.\ferisc_core_0 .\slot_1 .\sm_0 .\isr_count ,
        2'b0, dut.\ferisc_core_0 .\slot_1 .\sm_0 .\osr_count , 3'b0, dut.\ferisc_core_0 .\slot_1 .\sm_0 .\delay
    };
    // State machine 2.
    assign sm_probe[384 +: 192] = {
        dut.\ferisc_core_0 .\slot_2 .\sm_0 .\x , dut.\ferisc_core_0 .\slot_2 .\sm_0 .\y , dut.\ferisc_core_0 .\slot_2 .\sm_0 .\isr , dut.\ferisc_core_0 .\slot_2 .\sm_0 .\osr ,
        16'b0, dut.\ferisc_core_0 .\slot_2 .\sm_0 .\instr , dut.\ferisc_core_0 .\slot_2 .\sm_0 .\pc , dut.\ferisc_core_0 .\slot_2 .\sm_0 .\stall , 1'b0, dut.\ferisc_core_0 .\slot_2 .\sm_0 .\isr_count ,
        2'b0, dut.\ferisc_core_0 .\slot_2 .\sm_0 .\osr_count , 3'b0, dut.\ferisc_core_0 .\slot_2 .\sm_0 .\delay
    };
    // State machine 3.
    assign sm_probe[576 +: 192] = {
        dut.\ferisc_core_0 .\slot_3 .\sm_0 .\x , dut.\ferisc_core_0 .\slot_3 .\sm_0 .\y , dut.\ferisc_core_0 .\slot_3 .\sm_0 .\isr , dut.\ferisc_core_0 .\slot_3 .\sm_0 .\osr ,
        16'b0, dut.\ferisc_core_0 .\slot_3 .\sm_0 .\instr , dut.\ferisc_core_0 .\slot_3 .\sm_0 .\pc , dut.\ferisc_core_0 .\slot_3 .\sm_0 .\stall , 1'b0, dut.\ferisc_core_0 .\slot_3 .\sm_0 .\isr_count ,
        2'b0, dut.\ferisc_core_0 .\slot_3 .\sm_0 .\osr_count , 3'b0, dut.\ferisc_core_0 .\slot_3 .\sm_0 .\delay
    };

    assign irq    = dut.\ferisc_core_0 .\irq ;
    assign enable = dut.\ferisc_core_0 .\enable ;
    assign fstat  = dut.\ferisc_core_0 .\fstat ;
endmodule

`default_nettype wire
