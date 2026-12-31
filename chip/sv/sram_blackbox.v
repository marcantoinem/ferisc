// Port list of the IHP SRAM macro RM_IHPSG13_1P_256x16_c2_bm_bist, as the
// `vh` view of the macro in src/config.json. LibreLane's Verilator lint
// takes it as a blackbox (it has no model of the macro otherwise), and
// synthesis reads it the same way as the macro's liberty: a blackbox with
// these ports. The power pins (VDD!, VDDARRAY!, VSS!) are left out; the
// PDN connects them.
(* blackbox *)
module RM_IHPSG13_1P_256x16_c2_bm_bist (
    input  wire        A_CLK,
    input  wire        A_MEN,
    input  wire        A_WEN,
    input  wire        A_REN,
    input  wire [7:0]  A_ADDR,
    input  wire [15:0] A_DIN,
    input  wire        A_DLY,
    output wire [15:0] A_DOUT,
    input  wire [15:0] A_BM,
    input  wire        A_BIST_CLK,
    input  wire        A_BIST_EN,
    input  wire        A_BIST_MEN,
    input  wire        A_BIST_WEN,
    input  wire        A_BIST_REN,
    input  wire [7:0]  A_BIST_ADDR,
    input  wire [15:0] A_BIST_DIN,
    input  wire [15:0] A_BIST_BM
);
endmodule
