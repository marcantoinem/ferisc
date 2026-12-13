// Latches as clockless registers: Q' = E ? D : Q (reset forces the value).
(* techmap_celltype = "$_DLATCH_P_" *)
module l_p (input E, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(E ? D : Q), .Q(Q)); endmodule
(* techmap_celltype = "$_DLATCH_N_" *)
module l_n (input E, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(E ? Q : D), .Q(Q)); endmodule
(* techmap_celltype = "$_DLATCH_PP0_" *)
module l_pp0 (input E, R, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(R ? 1'b0 : E ? D : Q), .Q(Q)); endmodule
(* techmap_celltype = "$_DLATCH_PN0_" *)
module l_pn0 (input E, R, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(!R ? 1'b0 : E ? D : Q), .Q(Q)); endmodule
(* techmap_celltype = "$_DLATCH_NN0_" *)
module l_nn0 (input E, R, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(!R ? 1'b0 : E ? Q : D), .Q(Q)); endmodule
(* techmap_celltype = "$_DLATCH_NP0_" *)
module l_np0 (input E, R, D, output Q); \$_FF_ _TECHMAP_REPLACE_ (.D(R ? 1'b0 : E ? Q : D), .Q(Q)); endmodule
