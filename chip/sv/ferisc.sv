`ifdef COCOTB_SIM
    `define COCOTB_CODE(name) \
        string __top_module; \
        string __vcd_file; \
        initial begin \
            if ($value$plusargs("TOP_MODULE=%s", __top_module) && __top_module == `"name`" && $value$plusargs("VCD_FILENAME=%s", __vcd_file)) begin \
                $dumpfile (__vcd_file); \
                $dumpvars (0, \name ); \
            end \
        end
`else
    `define COCOTB_CODE(name)
`endif


module \std::cdc::sync2[2562]  (
        input clk_i,
        input input_i,
        output output__
    );
    `COCOTB_CODE( std::cdc::sync2[2562] )
    logic \clk ;
    assign \clk  = clk_i;
    logic \input ;
    assign \input  = input_i;
    (* src = "<compiler dir>/stdlib/cdc.spade:14,14" *)
    reg \sync1 ;
    (* src = "<compiler dir>/stdlib/cdc.spade:15,14" *)
    reg \sync2 ;
    always @(posedge \clk ) begin
        \sync1  <= \input ;
    end
    always @(posedge \clk ) begin
        \sync2  <= \sync1 ;
    end
    assign output__ = \sync2 ;
endmodule


module \std::cdc::sync2_bool  (
        input clk_i,
        input input_i,
        output output__
    );
    `COCOTB_CODE( std::cdc::sync2_bool )
    logic \clk ;
    assign \clk  = clk_i;
    logic \input ;
    assign \input  = input_i;
    (* src = "<compiler dir>/stdlib/cdc.spade:31,14" *)
    logic _e_542;
    (* src = "<compiler dir>/stdlib/cdc.spade:31,14" *)
    
    \std::cdc::sync2[2562]  \sync2_0 (.clk_i(\clk ), .input_i(\input ), .output__(_e_542));
    assign output__ = _e_542;
endmodule


module \std::conv::tri_to_bool  (
        input t_i,
        output output__
    );
    `COCOTB_CODE( std::conv::tri_to_bool )
    logic \t ;
    assign \t  = t_i;
    (* src = "<compiler dir>/stdlib/conv.spade:80,5" *)
    logic _e_826;
    (* src = "<compiler dir>/stdlib/conv.spade:80,5" *)
    
    \std::conv::impl#12::as_bool  \as_bool_0 (.self_i(\t ), .output__(_e_826));
    assign output__ = _e_826;
endmodule


module \std::io::rising_edge  (
        input clk_i,
        input value_i,
        output output__
    );
    `COCOTB_CODE( std::io::rising_edge )
    logic \clk ;
    assign \clk  = clk_i;
    logic \value ;
    assign \value  = value_i;
    (* src = "<compiler dir>/stdlib/io.spade:12,14" *)
    reg \old_value ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8966;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8965;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1068;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8974;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8975;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8973;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1066;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8966 = {\old_value };
    assign _e_8965 = ~_e_8966;
    assign _e_1068 = _e_8965;
    assign _e_8974 = {\value };
    assign _e_8975 = {_e_1068};
    assign _e_8973 = _e_8974 & _e_8975;
    assign _e_1066 = _e_8973;
    assign output__ = _e_1066;
endmodule


module \std::io::falling_edge  (
        input clk_i,
        input value_i,
        output output__
    );
    `COCOTB_CODE( std::io::falling_edge )
    logic \clk ;
    assign \clk  = clk_i;
    logic \value ;
    assign \value  = value_i;
    (* src = "<compiler dir>/stdlib/io.spade:27,14" *)
    reg \old_value ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8984;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8983;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1075;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8992;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8993;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8991;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1074;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8984 = {\value };
    assign _e_8983 = ~_e_8984;
    assign _e_1075 = _e_8983;
    assign _e_8992 = {_e_1075};
    assign _e_8993 = {\old_value };
    assign _e_8991 = _e_8992 & _e_8993;
    assign _e_1074 = _e_8991;
    assign output__ = _e_1074;
endmodule


module tt_um_marcantoinem_ferisc (
        input[7:0] ui_in,
        output[7:0] uo_out,
        input[7:0] uio_in,
        output[7:0] uio_out,
        output[7:0] uio_oe,
        input ena,
        input clk,
        input rst_n
    );
    `COCOTB_CODE( tt_um_marcantoinem_ferisc )
    logic[7:0] \uo_out_mut ;
    assign uo_out = \uo_out_mut ;
    logic[7:0] \uio_out_mut ;
    assign uio_out = \uio_out_mut ;
    logic[7:0] \uio_oe_mut ;
    assign uio_oe = \uio_oe_mut ;
    localparam[0:0] _e_1766 = 1;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_9002;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_9001;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_9000;
    (* src = "src/main.spade:24,14" *)
    reg \rst ;
    localparam[7:0] _e_1772 = 3;
    (* src = "src/main.spade:26,37" *)
    logic[7:0] _e_1770;
    (* src = "src/main.spade:26,31" *)
    logic[4:0] \general_in ;
    (* src = "src/main.spade:28,39" *)
    logic[12:0] _e_1777;
    logic[15:0] _e_1776;
    (* src = "src/main.spade:28,14" *)
    reg[15:0] \in_meta ;
    (* src = "src/main.spade:29,14" *)
    reg[15:0] \in_vec ;
    localparam[7:0] _e_1786 = 1;
    logic[7:0] \lhs ;
    logic[7:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_9011;
    logic[7:0] _e_1784;
    localparam[7:0] _e_1787 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sck ;
    localparam[7:0] _e_1792 = 2;
    logic[7:0] lhs_n1;
    logic[7:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_9021;
    logic[7:0] _e_9020;
    localparam[7:0] _e_1793 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \csn ;
    localparam[7:0] _e_1798 = 2;
    (* src = "src/main.spade:33,35" *)
    logic[7:0] _e_1796;
    (* src = "src/main.spade:33,29" *)
    logic[3:0] \host_din ;
    (* src = "src/main.spade:35,16" *)
    logic[36:0] \pads ;
    (* src = "src/main.spade:37,34" *)
    logic[15:0] _e_1810;
    localparam[15:0] _e_1812 = 8;
    (* src = "src/main.spade:37,34" *)
    logic[15:0] _e_1809;
    (* src = "src/main.spade:37,28" *)
    logic[6:0] \gpio_hi ;
    (* src = "src/main.spade:39,28" *)
    logic[3:0] \gpio_lo ;
    (* src = "src/main.spade:40,36" *)
    logic[3:0] _e_1819;
    localparam[3:0] _e_1821 = 1;
    (* src = "src/main.spade:40,36" *)
    logic[3:0] _e_1818;
    (* src = "src/main.spade:40,30" *)
    logic[2:0] \lanes_out ;
    (* src = "src/main.spade:41,30" *)
    logic _e_1824;
    (* src = "src/main.spade:41,42" *)
    logic[6:0] _e_1827;
    (* src = "src/main.spade:41,27" *)
    logic[6:0] \uo_low ;
    (* src = "src/main.spade:42,31" *)
    logic[3:0] _e_1834;
    (* src = "src/main.spade:42,25" *)
    logic \miso ;
    (* src = "src/main.spade:43,18" *)
    logic[7:0] _e_1838;
    (* src = "src/main.spade:44,25" *)
    logic[15:0] _e_1843;
    (* src = "src/main.spade:44,19" *)
    logic[7:0] _e_1842;
    (* src = "src/main.spade:45,24" *)
    logic[15:0] _e_1847;
    (* src = "src/main.spade:45,18" *)
    logic[7:0] _e_1846;
    logic \_unused ;
    assign _e_9002 = {\rst_n };
    assign _e_9001 = ~_e_9002;
    assign _e_9000 = _e_9001;
    initial begin
        \rst  = 'b1;
    end
    always @(posedge \clk ) begin
        \rst  <= _e_9000;
    end
    assign _e_1770 = \ui_in  >> _e_1772;
    assign \general_in  = _e_1770[4:0];
    (* src = "src/main.spade:28,39" *)
    
    \std::num::impl#32::concat[2563]  \concat_0 (.self_i(\general_in ), .other_i(\uio_in ), .output__(_e_1777));
    assign _e_1776 = {3'b0, _e_1777};
    always @(posedge \clk ) begin
        \in_meta  <= _e_1776;
    end
    always @(posedge \clk ) begin
        \in_vec  <= \in_meta ;
    end
    assign \lhs  = \ui_in ;
    assign \rhs  = _e_1786;
    assign _e_9011 = \lhs  & \rhs ;
    assign _e_1784 = _e_9011;
    assign \sck  = _e_1784 == _e_1787;
    assign lhs_n1 = \ui_in ;
    assign rhs_n1 = _e_1792;
    assign _e_9021 = lhs_n1 & rhs_n1;
    assign _e_9020 = _e_9021;
    assign \csn  = _e_9020 == _e_1793;
    assign _e_1796 = \ui_in  >> _e_1798;
    assign \host_din  = _e_1796[3:0];
    (* src = "src/main.spade:35,16" *)
    
    \ferisc::core::ferisc_core  \ferisc_core_0 (.clk_i(\clk ), .rst_i(\rst ), .in_vec_i(\in_vec ), .host_sck_i(\sck ), .host_csn_i(\csn ), .host_din_i(\host_din ), .output__(\pads ));
    assign _e_1810 = \pads [36:21];
    assign _e_1809 = _e_1810 >> _e_1812;
    assign \gpio_hi  = _e_1809[6:0];
    assign \gpio_lo  = \gpio_hi [3:0];
    assign _e_1819 = \pads [4:1];
    assign _e_1818 = _e_1819 >> _e_1821;
    assign \lanes_out  = _e_1818[2:0];
    assign _e_1824 = \pads [0];
    (* src = "src/main.spade:41,42" *)
    
    \std::num::impl#32::concat[2566]  \concat_1 (.self_i(\lanes_out ), .other_i(\gpio_lo ), .output__(_e_1827));
    assign \uo_low  = _e_1824 ? _e_1827 : \gpio_hi ;
    assign _e_1834 = \pads [4:1];
    assign \miso  = _e_1834[0:0];
    (* src = "src/main.spade:43,18" *)
    
    \std::num::impl#32::concat[2567]  \concat_2 (.self_i(\miso ), .other_i(\uo_low ), .output__(_e_1838));
    assign \uo_out_mut  = _e_1838;
    assign _e_1843 = \pads [36:21];
    assign _e_1842 = _e_1843[7:0];
    assign \uio_out_mut  = _e_1842;
    assign _e_1847 = \pads [20:5];
    assign _e_1846 = _e_1847[7:0];
    assign \uio_oe_mut  = _e_1846;
    
    assign \_unused  = \ena ;
endmodule


module \ferisc::bits::low_mask32  (
        input[5:0] n_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::low_mask32 )
    logic[5:0] \n ;
    assign \n  = n_i;
    localparam[5:0] _e_1855 = 32;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_1853;
    localparam[31:0] _e_1857 = 32'd4294967295;
    localparam[32:0] _e_1862 = 33'd1;
    logic[32:0] _e_1863;
    (* src = "src/bits.spade:6,15" *)
    logic[32:0] _e_1861;
    localparam[32:0] _e_1865 = 33'd1;
    (* src = "src/bits.spade:6,15" *)
    logic[33:0] _e_1860;
    (* src = "src/bits.spade:6,9" *)
    logic[31:0] _e_1859;
    (* src = "src/bits.spade:3,5" *)
    logic[31:0] _e_1852;
    assign _e_1853 = \n  >= _e_1855;
    assign _e_1863 = {27'b0, \n };
    assign _e_1861 = _e_1862 << _e_1863;
    assign _e_1860 = _e_1861 - _e_1865;
    assign _e_1859 = _e_1860[31:0];
    assign _e_1852 = _e_1853 ? _e_1857 : _e_1859;
    assign output__ = _e_1852;
endmodule


module \ferisc::bits::count_mask32  (
        input[4:0] field_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::count_mask32 )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_1870 = 0;
    localparam[4:0] _e_1871 = 1;
    localparam[4:0] _e_1872 = 2;
    localparam[4:0] _e_1873 = 3;
    localparam[4:0] _e_1874 = 4;
    localparam[4:0] _e_1875 = 5;
    localparam[4:0] _e_1876 = 6;
    localparam[4:0] _e_1877 = 7;
    localparam[4:0] _e_1878 = 8;
    localparam[4:0] _e_1879 = 9;
    localparam[4:0] _e_1880 = 10;
    localparam[4:0] _e_1881 = 11;
    localparam[4:0] _e_1882 = 12;
    localparam[4:0] _e_1883 = 13;
    localparam[4:0] _e_1884 = 14;
    localparam[4:0] _e_1885 = 15;
    localparam[4:0] _e_1886 = 16;
    localparam[4:0] _e_1887 = 17;
    localparam[4:0] _e_1888 = 18;
    localparam[4:0] _e_1889 = 19;
    localparam[4:0] _e_1890 = 20;
    localparam[4:0] _e_1891 = 21;
    localparam[4:0] _e_1892 = 22;
    localparam[4:0] _e_1893 = 23;
    localparam[4:0] _e_1894 = 24;
    localparam[4:0] _e_1895 = 25;
    localparam[4:0] _e_1896 = 26;
    localparam[4:0] _e_1897 = 27;
    localparam[4:0] _e_1898 = 28;
    localparam[4:0] _e_1899 = 29;
    localparam[4:0] _e_1900 = 30;
    localparam[4:0] _e_1901 = 31;
    (* src = "src/bits.spade:13,5" *)
    logic[159:0] _e_1869;
    (* src = "src/bits.spade:15,14" *)
    logic[4:0] _e_1902;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[159:0] _e_9036;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[79:0] _e_9088;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_9161;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_9255;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9371;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9504;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9503;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9502;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9648;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9647;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9646;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9780;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9914;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9913;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9912;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10058;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10057;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10056;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_10177;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10291;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10425;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10424;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10423;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10569;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10568;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10567;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10701;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10835;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10834;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10833;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10979;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10978;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10977;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_11084;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_11178;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11293;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11426;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11425;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11424;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11570;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11569;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11568;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11703;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11836;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11835;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11834;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11980;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11979;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11978;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_12098;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12214;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12347;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12346;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12345;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12491;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12490;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12489;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12624;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12757;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12756;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12755;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12901;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12900;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12899;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n26;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n27;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n28;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n29;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[15:0] result_n30;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[79:0] _e_12992;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_13064;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_13158;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13274;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n19;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13407;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13406;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13405;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13551;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13550;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13549;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13684;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n20;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n20;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13817;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13816;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13815;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13961;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13960;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13959;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_14079;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14194;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n22;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14328;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14327;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14326;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14472;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14471;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14470;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14604;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n23;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n23;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14738;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14737;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14736;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14882;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14881;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14880;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n45;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_14987;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_15081;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15195;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n26;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n26;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15329;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15328;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15327;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n46;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15473;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15472;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15471;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n47;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n48;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15605;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n27;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n27;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15739;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15738;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15737;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n49;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15883;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15882;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15881;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n50;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n51;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n52;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_16001;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16116;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n29;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n29;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16250;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16249;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16248;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n53;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16394;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16393;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16392;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n54;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n55;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16526;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n30;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n30;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16660;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16659;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16658;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n56;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16804;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16803;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16802;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n57;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n58;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n59;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n60;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[15:0] result_n61;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[31:0] result_n62;
    (* src = "src/bits.spade:13,5" *)
    logic[31:0] _e_1867;
    logic[31:0] result_n63;
    logic[15:0] result_n64;
    logic[7:0] result_n65;
    logic[3:0] result_n66;
    logic[1:0] result_n67;
    logic result_n68;
    logic result_n69;
    logic[1:0] result_n70;
    logic result_n71;
    logic result_n72;
    logic[3:0] result_n73;
    logic[1:0] result_n74;
    logic result_n75;
    logic result_n76;
    logic[1:0] result_n77;
    logic result_n78;
    logic result_n79;
    logic[7:0] result_n80;
    logic[3:0] result_n81;
    logic[1:0] result_n82;
    logic result_n83;
    logic result_n84;
    logic[1:0] result_n85;
    logic result_n86;
    logic result_n87;
    logic[3:0] result_n88;
    logic[1:0] result_n89;
    logic result_n90;
    logic result_n91;
    logic[1:0] result_n92;
    logic result_n93;
    logic result_n94;
    logic[15:0] result_n95;
    logic[7:0] result_n96;
    logic[3:0] result_n97;
    logic[1:0] result_n98;
    logic result_n99;
    logic result_n100;
    logic[1:0] result_n101;
    logic result_n102;
    logic result_n103;
    logic[3:0] result_n104;
    logic[1:0] result_n105;
    logic result_n106;
    logic result_n107;
    logic[1:0] result_n108;
    logic result_n109;
    logic result_n110;
    logic[7:0] result_n111;
    logic[3:0] result_n112;
    logic[1:0] result_n113;
    logic result_n114;
    logic result_n115;
    logic[1:0] result_n116;
    logic result_n117;
    logic result_n118;
    logic[3:0] result_n119;
    logic[1:0] result_n120;
    logic result_n121;
    logic result_n122;
    logic[1:0] result_n123;
    logic result_n124;
    logic result_n125;
    assign _e_1869 = {_e_1901, _e_1900, _e_1899, _e_1898, _e_1897, _e_1896, _e_1895, _e_1894, _e_1893, _e_1892, _e_1891, _e_1890, _e_1889, _e_1888, _e_1887, _e_1886, _e_1885, _e_1884, _e_1883, _e_1882, _e_1881, _e_1880, _e_1879, _e_1878, _e_1877, _e_1876, _e_1875, _e_1874, _e_1873, _e_1872, _e_1871, _e_1870};
    assign _e_1902 = {\field };
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2650]  \split_at_0 (.self_i(_e_1869), .output__(_e_9036));
    assign \l  = _e_9036[159:80];
    assign \r  = _e_9036[79:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2664]  \split_at_1 (.self_i(\l ), .output__(_e_9088));
    assign l_n1 = _e_9088[79:40];
    assign r_n1 = _e_9088[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2679]  \split_at_2 (.self_i(l_n1), .output__(_e_9161));
    assign l_n2 = _e_9161[39:20];
    assign r_n2 = _e_9161[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_3 (.self_i(l_n2), .output__(_e_9255));
    assign l_n3 = _e_9255[19:10];
    assign r_n3 = _e_9255[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_4 (.self_i(l_n3), .output__(_e_9371));
    assign l_n4 = _e_9371[9:5];
    assign r_n4 = _e_9371[4:0];
    assign _e_9504 = l_n4;
    assign _e_9503 = {_e_9504};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_0 (.self_i(_e_1902), .args_i(_e_9503), .output__(_e_9502));
    assign \result  = {_e_9502};
    assign _e_9648 = r_n4;
    assign _e_9647 = {_e_9648};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_1 (.self_i(_e_1902), .args_i(_e_9647), .output__(_e_9646));
    assign result_n1 = {_e_9646};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_5 (.self_i(r_n3), .output__(_e_9780));
    assign l_n5 = _e_9780[9:5];
    assign r_n5 = _e_9780[4:0];
    assign _e_9914 = l_n5;
    assign _e_9913 = {_e_9914};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_2 (.self_i(_e_1902), .args_i(_e_9913), .output__(_e_9912));
    assign result_n3 = {_e_9912};
    assign _e_10058 = r_n5;
    assign _e_10057 = {_e_10058};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_3 (.self_i(_e_1902), .args_i(_e_10057), .output__(_e_10056));
    assign result_n4 = {_e_10056};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_6 (.self_i(r_n2), .output__(_e_10177));
    assign l_n6 = _e_10177[19:10];
    assign r_n6 = _e_10177[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_7 (.self_i(l_n6), .output__(_e_10291));
    assign l_n7 = _e_10291[9:5];
    assign r_n7 = _e_10291[4:0];
    assign _e_10425 = l_n7;
    assign _e_10424 = {_e_10425};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_4 (.self_i(_e_1902), .args_i(_e_10424), .output__(_e_10423));
    assign result_n7 = {_e_10423};
    assign _e_10569 = r_n7;
    assign _e_10568 = {_e_10569};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_5 (.self_i(_e_1902), .args_i(_e_10568), .output__(_e_10567));
    assign result_n8 = {_e_10567};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_8 (.self_i(r_n6), .output__(_e_10701));
    assign l_n8 = _e_10701[9:5];
    assign r_n8 = _e_10701[4:0];
    assign _e_10835 = l_n8;
    assign _e_10834 = {_e_10835};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_6 (.self_i(_e_1902), .args_i(_e_10834), .output__(_e_10833));
    assign result_n10 = {_e_10833};
    assign _e_10979 = r_n8;
    assign _e_10978 = {_e_10979};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_7 (.self_i(_e_1902), .args_i(_e_10978), .output__(_e_10977));
    assign result_n11 = {_e_10977};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2679]  \split_at_9 (.self_i(r_n1), .output__(_e_11084));
    assign l_n9 = _e_11084[39:20];
    assign r_n9 = _e_11084[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_10 (.self_i(l_n9), .output__(_e_11178));
    assign l_n10 = _e_11178[19:10];
    assign r_n10 = _e_11178[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_11 (.self_i(l_n10), .output__(_e_11293));
    assign l_n11 = _e_11293[9:5];
    assign r_n11 = _e_11293[4:0];
    assign _e_11426 = l_n11;
    assign _e_11425 = {_e_11426};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_8 (.self_i(_e_1902), .args_i(_e_11425), .output__(_e_11424));
    assign result_n15 = {_e_11424};
    assign _e_11570 = r_n11;
    assign _e_11569 = {_e_11570};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_9 (.self_i(_e_1902), .args_i(_e_11569), .output__(_e_11568));
    assign result_n16 = {_e_11568};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_12 (.self_i(r_n10), .output__(_e_11703));
    assign l_n12 = _e_11703[9:5];
    assign r_n12 = _e_11703[4:0];
    assign _e_11836 = l_n12;
    assign _e_11835 = {_e_11836};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_10 (.self_i(_e_1902), .args_i(_e_11835), .output__(_e_11834));
    assign result_n18 = {_e_11834};
    assign _e_11980 = r_n12;
    assign _e_11979 = {_e_11980};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_11 (.self_i(_e_1902), .args_i(_e_11979), .output__(_e_11978));
    assign result_n19 = {_e_11978};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_13 (.self_i(r_n9), .output__(_e_12098));
    assign l_n13 = _e_12098[19:10];
    assign r_n13 = _e_12098[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_14 (.self_i(l_n13), .output__(_e_12214));
    assign l_n14 = _e_12214[9:5];
    assign r_n14 = _e_12214[4:0];
    assign _e_12347 = l_n14;
    assign _e_12346 = {_e_12347};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_12 (.self_i(_e_1902), .args_i(_e_12346), .output__(_e_12345));
    assign result_n22 = {_e_12345};
    assign _e_12491 = r_n14;
    assign _e_12490 = {_e_12491};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_13 (.self_i(_e_1902), .args_i(_e_12490), .output__(_e_12489));
    assign result_n23 = {_e_12489};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_15 (.self_i(r_n13), .output__(_e_12624));
    assign l_n15 = _e_12624[9:5];
    assign r_n15 = _e_12624[4:0];
    assign _e_12757 = l_n15;
    assign _e_12756 = {_e_12757};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_14 (.self_i(_e_1902), .args_i(_e_12756), .output__(_e_12755));
    assign result_n25 = {_e_12755};
    assign _e_12901 = r_n15;
    assign _e_12900 = {_e_12901};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_15 (.self_i(_e_1902), .args_i(_e_12900), .output__(_e_12899));
    assign result_n26 = {_e_12899};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2664]  \split_at_16 (.self_i(\r ), .output__(_e_12992));
    assign l_n16 = _e_12992[79:40];
    assign r_n16 = _e_12992[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2679]  \split_at_17 (.self_i(l_n16), .output__(_e_13064));
    assign l_n17 = _e_13064[39:20];
    assign r_n17 = _e_13064[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_18 (.self_i(l_n17), .output__(_e_13158));
    assign l_n18 = _e_13158[19:10];
    assign r_n18 = _e_13158[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_19 (.self_i(l_n18), .output__(_e_13274));
    assign l_n19 = _e_13274[9:5];
    assign r_n19 = _e_13274[4:0];
    assign _e_13407 = l_n19;
    assign _e_13406 = {_e_13407};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_16 (.self_i(_e_1902), .args_i(_e_13406), .output__(_e_13405));
    assign result_n31 = {_e_13405};
    assign _e_13551 = r_n19;
    assign _e_13550 = {_e_13551};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_17 (.self_i(_e_1902), .args_i(_e_13550), .output__(_e_13549));
    assign result_n32 = {_e_13549};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_15 (.self_i(result_n31), .other_i(result_n32), .output__(result_n33));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_20 (.self_i(r_n18), .output__(_e_13684));
    assign l_n20 = _e_13684[9:5];
    assign r_n20 = _e_13684[4:0];
    assign _e_13817 = l_n20;
    assign _e_13816 = {_e_13817};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_18 (.self_i(_e_1902), .args_i(_e_13816), .output__(_e_13815));
    assign result_n34 = {_e_13815};
    assign _e_13961 = r_n20;
    assign _e_13960 = {_e_13961};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_19 (.self_i(_e_1902), .args_i(_e_13960), .output__(_e_13959));
    assign result_n35 = {_e_13959};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_16 (.self_i(result_n34), .other_i(result_n35), .output__(result_n36));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_17 (.self_i(result_n33), .other_i(result_n36), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_21 (.self_i(r_n17), .output__(_e_14079));
    assign l_n21 = _e_14079[19:10];
    assign r_n21 = _e_14079[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_22 (.self_i(l_n21), .output__(_e_14194));
    assign l_n22 = _e_14194[9:5];
    assign r_n22 = _e_14194[4:0];
    assign _e_14328 = l_n22;
    assign _e_14327 = {_e_14328};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_20 (.self_i(_e_1902), .args_i(_e_14327), .output__(_e_14326));
    assign result_n38 = {_e_14326};
    assign _e_14472 = r_n22;
    assign _e_14471 = {_e_14472};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_21 (.self_i(_e_1902), .args_i(_e_14471), .output__(_e_14470));
    assign result_n39 = {_e_14470};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_18 (.self_i(result_n38), .other_i(result_n39), .output__(result_n40));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_23 (.self_i(r_n21), .output__(_e_14604));
    assign l_n23 = _e_14604[9:5];
    assign r_n23 = _e_14604[4:0];
    assign _e_14738 = l_n23;
    assign _e_14737 = {_e_14738};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_22 (.self_i(_e_1902), .args_i(_e_14737), .output__(_e_14736));
    assign result_n41 = {_e_14736};
    assign _e_14882 = r_n23;
    assign _e_14881 = {_e_14882};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_23 (.self_i(_e_1902), .args_i(_e_14881), .output__(_e_14880));
    assign result_n42 = {_e_14880};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_19 (.self_i(result_n41), .other_i(result_n42), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_20 (.self_i(result_n40), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_21 (.self_i(result_n37), .other_i(result_n44), .output__(result_n45));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2679]  \split_at_24 (.self_i(r_n16), .output__(_e_14987));
    assign l_n24 = _e_14987[39:20];
    assign r_n24 = _e_14987[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_25 (.self_i(l_n24), .output__(_e_15081));
    assign l_n25 = _e_15081[19:10];
    assign r_n25 = _e_15081[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_26 (.self_i(l_n25), .output__(_e_15195));
    assign l_n26 = _e_15195[9:5];
    assign r_n26 = _e_15195[4:0];
    assign _e_15329 = l_n26;
    assign _e_15328 = {_e_15329};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_24 (.self_i(_e_1902), .args_i(_e_15328), .output__(_e_15327));
    assign result_n46 = {_e_15327};
    assign _e_15473 = r_n26;
    assign _e_15472 = {_e_15473};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_25 (.self_i(_e_1902), .args_i(_e_15472), .output__(_e_15471));
    assign result_n47 = {_e_15471};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_22 (.self_i(result_n46), .other_i(result_n47), .output__(result_n48));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_27 (.self_i(r_n25), .output__(_e_15605));
    assign l_n27 = _e_15605[9:5];
    assign r_n27 = _e_15605[4:0];
    assign _e_15739 = l_n27;
    assign _e_15738 = {_e_15739};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_26 (.self_i(_e_1902), .args_i(_e_15738), .output__(_e_15737));
    assign result_n49 = {_e_15737};
    assign _e_15883 = r_n27;
    assign _e_15882 = {_e_15883};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_27 (.self_i(_e_1902), .args_i(_e_15882), .output__(_e_15881));
    assign result_n50 = {_e_15881};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_23 (.self_i(result_n49), .other_i(result_n50), .output__(result_n51));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_24 (.self_i(result_n48), .other_i(result_n51), .output__(result_n52));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2688]  \split_at_28 (.self_i(r_n24), .output__(_e_16001));
    assign l_n28 = _e_16001[19:10];
    assign r_n28 = _e_16001[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_29 (.self_i(l_n28), .output__(_e_16116));
    assign l_n29 = _e_16116[9:5];
    assign r_n29 = _e_16116[4:0];
    assign _e_16250 = l_n29;
    assign _e_16249 = {_e_16250};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_28 (.self_i(_e_1902), .args_i(_e_16249), .output__(_e_16248));
    assign result_n53 = {_e_16248};
    assign _e_16394 = r_n29;
    assign _e_16393 = {_e_16394};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_29 (.self_i(_e_1902), .args_i(_e_16393), .output__(_e_16392));
    assign result_n54 = {_e_16392};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_25 (.self_i(result_n53), .other_i(result_n54), .output__(result_n55));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2696]  \split_at_30 (.self_i(r_n28), .output__(_e_16526));
    assign l_n30 = _e_16526[9:5];
    assign r_n30 = _e_16526[4:0];
    assign _e_16660 = l_n30;
    assign _e_16659 = {_e_16660};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_30 (.self_i(_e_1902), .args_i(_e_16659), .output__(_e_16658));
    assign result_n56 = {_e_16658};
    assign _e_16804 = r_n30;
    assign _e_16803 = {_e_16804};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2702]  \call_31 (.self_i(_e_1902), .args_i(_e_16803), .output__(_e_16802));
    assign result_n57 = {_e_16802};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_26 (.self_i(result_n56), .other_i(result_n57), .output__(result_n58));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_27 (.self_i(result_n55), .other_i(result_n58), .output__(result_n59));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_28 (.self_i(result_n52), .other_i(result_n59), .output__(result_n60));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_29 (.self_i(result_n45), .other_i(result_n60), .output__(result_n61));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2641]  \concat_30 (.self_i(result_n30), .other_i(result_n61), .output__(result_n62));
    (* src = "src/bits.spade:13,5" *)
    
    \std::conv::impl#9::as_uint[2570]  \as_uint_0 (.self_i(result_n62), .output__(_e_1867));
    assign result_n63 = result_n62;
    assign result_n64 = result_n30;
    assign result_n65 = result_n14;
    assign result_n66 = result_n6;
    assign result_n67 = result_n2;
    assign result_n68 = \result ;
    assign result_n69 = result_n1;
    assign result_n70 = result_n5;
    assign result_n71 = result_n3;
    assign result_n72 = result_n4;
    assign result_n73 = result_n13;
    assign result_n74 = result_n9;
    assign result_n75 = result_n7;
    assign result_n76 = result_n8;
    assign result_n77 = result_n12;
    assign result_n78 = result_n10;
    assign result_n79 = result_n11;
    assign result_n80 = result_n29;
    assign result_n81 = result_n21;
    assign result_n82 = result_n17;
    assign result_n83 = result_n15;
    assign result_n84 = result_n16;
    assign result_n85 = result_n20;
    assign result_n86 = result_n18;
    assign result_n87 = result_n19;
    assign result_n88 = result_n28;
    assign result_n89 = result_n24;
    assign result_n90 = result_n22;
    assign result_n91 = result_n23;
    assign result_n92 = result_n27;
    assign result_n93 = result_n25;
    assign result_n94 = result_n26;
    assign result_n95 = result_n61;
    assign result_n96 = result_n45;
    assign result_n97 = result_n37;
    assign result_n98 = result_n33;
    assign result_n99 = result_n31;
    assign result_n100 = result_n32;
    assign result_n101 = result_n36;
    assign result_n102 = result_n34;
    assign result_n103 = result_n35;
    assign result_n104 = result_n44;
    assign result_n105 = result_n40;
    assign result_n106 = result_n38;
    assign result_n107 = result_n39;
    assign result_n108 = result_n43;
    assign result_n109 = result_n41;
    assign result_n110 = result_n42;
    assign result_n111 = result_n60;
    assign result_n112 = result_n52;
    assign result_n113 = result_n48;
    assign result_n114 = result_n46;
    assign result_n115 = result_n47;
    assign result_n116 = result_n51;
    assign result_n117 = result_n49;
    assign result_n118 = result_n50;
    assign result_n119 = result_n59;
    assign result_n120 = result_n55;
    assign result_n121 = result_n53;
    assign result_n122 = result_n54;
    assign result_n123 = result_n58;
    assign result_n124 = result_n56;
    assign result_n125 = result_n57;
    assign output__ = _e_1867;
endmodule


module \ferisc::bits::low_mask16  (
        input[4:0] n_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::low_mask16 )
    logic[4:0] \n ;
    assign \n  = n_i;
    localparam[4:0] _e_1918 = 16;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_16856;
    localparam[15:0] _e_1920 = 65535;
    localparam[16:0] _e_1925 = 1;
    logic[16:0] _e_1926;
    (* src = "src/bits.spade:24,15" *)
    logic[16:0] _e_1924;
    localparam[16:0] _e_1928 = 1;
    (* src = "src/bits.spade:24,15" *)
    logic[17:0] _e_1923;
    (* src = "src/bits.spade:24,9" *)
    logic[15:0] _e_1922;
    (* src = "src/bits.spade:21,5" *)
    logic[15:0] _e_1915;
    assign _e_16856 = \n  >= _e_1918;
    assign _e_1926 = {12'b0, \n };
    assign _e_1924 = _e_1925 << _e_1926;
    assign _e_1923 = _e_1924 - _e_1928;
    assign _e_1922 = _e_1923[15:0];
    assign _e_1915 = _e_16856 ? _e_1920 : _e_1922;
    assign output__ = _e_1915;
endmodule


module \ferisc::bits::rotl16  (
        input[15:0] v_i,
        input[3:0] s_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::rotl16 )
    logic[15:0] \v ;
    assign \v  = v_i;
    logic[3:0] \s ;
    assign \s  = s_i;
    (* src = "src/bits.spade:30,29" *)
    logic[31:0] \doubled ;
    logic[31:0] _e_1938;
    (* src = "src/bits.spade:31,11" *)
    logic[31:0] _e_1936;
    localparam[31:0] _e_1940 = 32'd16;
    (* src = "src/bits.spade:31,11" *)
    logic[31:0] _e_1935;
    (* src = "src/bits.spade:31,5" *)
    logic[15:0] _e_1934;
    (* src = "src/bits.spade:30,29" *)
    
    \std::num::impl#32::concat[2572]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
    assign _e_1938 = {28'b0, \s };
    assign _e_1936 = \doubled  << _e_1938;
    assign _e_1935 = _e_1936 >> _e_1940;
    assign _e_1934 = _e_1935[15:0];
    assign output__ = _e_1934;
endmodule


module \ferisc::bits::rotr16  (
        input[15:0] v_i,
        input[3:0] s_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::rotr16 )
    logic[15:0] \v ;
    assign \v  = v_i;
    logic[3:0] \s ;
    assign \s  = s_i;
    (* src = "src/bits.spade:36,29" *)
    logic[31:0] \doubled ;
    logic[31:0] _e_1949;
    (* src = "src/bits.spade:37,11" *)
    logic[31:0] _e_1947;
    (* src = "src/bits.spade:37,5" *)
    logic[15:0] _e_1946;
    (* src = "src/bits.spade:36,29" *)
    
    \std::num::impl#32::concat[2572]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
    assign _e_1949 = {28'b0, \s };
    assign _e_1947 = \doubled  >> _e_1949;
    assign _e_1946 = _e_1947[15:0];
    assign output__ = _e_1946;
endmodule


module \ferisc::bits::bit5  (
        input[4:0] s_i,
        input[4:0] i_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::bit5 )
    logic[4:0] \s ;
    assign \s  = s_i;
    logic[4:0] \i ;
    assign \i  = i_i;
    (* src = "src/bits.spade:41,6" *)
    logic[4:0] _e_1954;
    localparam[4:0] _e_1957 = 1;
    logic[4:0] \lhs ;
    logic[4:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_16861;
    logic[4:0] _e_16860;
    localparam[4:0] _e_1958 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_16866;
    assign _e_1954 = \s  >> \i ;
    assign \lhs  = _e_1954;
    assign \rhs  = _e_1957;
    assign _e_16861 = \lhs  & \rhs ;
    assign _e_16860 = _e_16861;
    assign _e_16866 = _e_16860 == _e_1958;
    assign output__ = _e_16866;
endmodule


module \ferisc::bits::rotr32  (
        input[31:0] v_i,
        input[4:0] s_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::rotr32 )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[4:0] \s ;
    assign \s  = s_i;
    localparam[4:0] _e_1963 = 0;
    (* src = "src/bits.spade:47,16" *)
    logic _e_1961;
    localparam[31:0] _e_1968 = 32'd1;
    (* src = "src/bits.spade:47,31" *)
    logic[31:0] _e_1966;
    localparam[31:0] _e_1971 = 32'd31;
    (* src = "src/bits.spade:47,45" *)
    logic[31:0] _e_1969;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16871;
    logic[31:0] _e_16870;
    (* src = "src/bits.spade:47,13" *)
    logic[31:0] \a ;
    localparam[4:0] _e_1978 = 1;
    (* src = "src/bits.spade:48,16" *)
    logic _e_1976;
    localparam[31:0] _e_1983 = 32'd2;
    (* src = "src/bits.spade:48,31" *)
    logic[31:0] _e_1981;
    localparam[31:0] _e_1986 = 32'd30;
    (* src = "src/bits.spade:48,45" *)
    logic[31:0] _e_1984;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16879;
    logic[31:0] _e_1980;
    (* src = "src/bits.spade:48,13" *)
    logic[31:0] \b ;
    localparam[4:0] _e_1993 = 2;
    (* src = "src/bits.spade:49,16" *)
    logic _e_1991;
    localparam[31:0] _e_1998 = 32'd4;
    (* src = "src/bits.spade:49,31" *)
    logic[31:0] _e_1996;
    localparam[31:0] _e_2001 = 32'd28;
    (* src = "src/bits.spade:49,45" *)
    logic[31:0] _e_1999;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16887;
    logic[31:0] _e_1995;
    (* src = "src/bits.spade:49,13" *)
    logic[31:0] \c ;
    localparam[4:0] _e_2008 = 3;
    (* src = "src/bits.spade:50,16" *)
    logic _e_2006;
    localparam[31:0] _e_2013 = 32'd8;
    (* src = "src/bits.spade:50,31" *)
    logic[31:0] _e_2011;
    localparam[31:0] _e_2016 = 32'd24;
    (* src = "src/bits.spade:50,45" *)
    logic[31:0] _e_2014;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16895;
    logic[31:0] _e_16894;
    (* src = "src/bits.spade:50,13" *)
    logic[31:0] \d ;
    localparam[4:0] _e_2023 = 4;
    (* src = "src/bits.spade:51,8" *)
    logic _e_2021;
    localparam[31:0] _e_2028 = 32'd16;
    (* src = "src/bits.spade:51,23" *)
    logic[31:0] _e_2026;
    localparam[31:0] _e_2031 = 32'd16;
    (* src = "src/bits.spade:51,38" *)
    logic[31:0] _e_2029;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16903;
    logic[31:0] _e_2025;
    (* src = "src/bits.spade:51,5" *)
    logic[31:0] _e_2020;
    (* src = "src/bits.spade:47,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_1963), .output__(_e_1961));
    assign _e_1966 = \v  >> _e_1968;
    assign _e_1969 = \v  << _e_1971;
    assign \lhs  = _e_1966;
    assign \rhs  = _e_1969;
    assign _e_16871 = \lhs  | \rhs ;
    assign _e_16870 = _e_16871;
    assign \a  = _e_1961 ? _e_16870 : \v ;
    (* src = "src/bits.spade:48,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_1978), .output__(_e_1976));
    assign _e_1981 = \a  >> _e_1983;
    assign _e_1984 = \a  << _e_1986;
    assign lhs_n1 = _e_1981;
    assign rhs_n1 = _e_1984;
    assign _e_16879 = lhs_n1 | rhs_n1;
    assign _e_1980 = _e_16879;
    assign \b  = _e_1976 ? _e_1980 : \a ;
    (* src = "src/bits.spade:49,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_1993), .output__(_e_1991));
    assign _e_1996 = \b  >> _e_1998;
    assign _e_1999 = \b  << _e_2001;
    assign lhs_n2 = _e_1996;
    assign rhs_n2 = _e_1999;
    assign _e_16887 = lhs_n2 | rhs_n2;
    assign _e_1995 = _e_16887;
    assign \c  = _e_1991 ? _e_1995 : \b ;
    (* src = "src/bits.spade:50,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2008), .output__(_e_2006));
    assign _e_2011 = \c  >> _e_2013;
    assign _e_2014 = \c  << _e_2016;
    assign lhs_n3 = _e_2011;
    assign rhs_n3 = _e_2014;
    assign _e_16895 = lhs_n3 | rhs_n3;
    assign _e_16894 = _e_16895;
    assign \d  = _e_2006 ? _e_16894 : \c ;
    (* src = "src/bits.spade:51,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2023), .output__(_e_2021));
    assign _e_2026 = \d  >> _e_2028;
    assign _e_2029 = \d  << _e_2031;
    assign lhs_n4 = _e_2026;
    assign rhs_n4 = _e_2029;
    assign _e_16903 = lhs_n4 | rhs_n4;
    assign _e_2025 = _e_16903;
    assign _e_2020 = _e_2021 ? _e_2025 : \d ;
    assign output__ = _e_2020;
endmodule


module \ferisc::bits::rotl32  (
        input[31:0] v_i,
        input[4:0] s_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::rotl32 )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[4:0] \s ;
    assign \s  = s_i;
    localparam[4:0] _e_2038 = 0;
    (* src = "src/bits.spade:55,16" *)
    logic _e_2036;
    localparam[31:0] _e_2043 = 32'd1;
    (* src = "src/bits.spade:55,31" *)
    logic[31:0] _e_2041;
    localparam[31:0] _e_2046 = 32'd31;
    (* src = "src/bits.spade:55,45" *)
    logic[31:0] _e_2044;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16911;
    logic[31:0] _e_2040;
    (* src = "src/bits.spade:55,13" *)
    logic[31:0] \a ;
    localparam[4:0] _e_2053 = 1;
    (* src = "src/bits.spade:56,16" *)
    logic _e_2051;
    localparam[31:0] _e_2058 = 32'd2;
    (* src = "src/bits.spade:56,31" *)
    logic[31:0] _e_2056;
    localparam[31:0] _e_2061 = 32'd30;
    (* src = "src/bits.spade:56,45" *)
    logic[31:0] _e_2059;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16919;
    logic[31:0] _e_2055;
    (* src = "src/bits.spade:56,13" *)
    logic[31:0] \b ;
    localparam[4:0] _e_2068 = 2;
    (* src = "src/bits.spade:57,16" *)
    logic _e_2066;
    localparam[31:0] _e_2073 = 32'd4;
    (* src = "src/bits.spade:57,31" *)
    logic[31:0] _e_2071;
    localparam[31:0] _e_2076 = 32'd28;
    (* src = "src/bits.spade:57,45" *)
    logic[31:0] _e_2074;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16927;
    logic[31:0] _e_16926;
    (* src = "src/bits.spade:57,13" *)
    logic[31:0] \c ;
    localparam[4:0] _e_2083 = 3;
    (* src = "src/bits.spade:58,16" *)
    logic _e_2081;
    localparam[31:0] _e_2088 = 32'd8;
    (* src = "src/bits.spade:58,31" *)
    logic[31:0] _e_2086;
    localparam[31:0] _e_2091 = 32'd24;
    (* src = "src/bits.spade:58,45" *)
    logic[31:0] _e_2089;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16935;
    logic[31:0] _e_2085;
    (* src = "src/bits.spade:58,13" *)
    logic[31:0] \d ;
    localparam[4:0] _e_2098 = 4;
    (* src = "src/bits.spade:59,8" *)
    logic _e_2096;
    localparam[31:0] _e_2103 = 32'd16;
    (* src = "src/bits.spade:59,23" *)
    logic[31:0] _e_2101;
    localparam[31:0] _e_2106 = 32'd16;
    (* src = "src/bits.spade:59,38" *)
    logic[31:0] _e_2104;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16943;
    logic[31:0] _e_2100;
    (* src = "src/bits.spade:59,5" *)
    logic[31:0] _e_2095;
    (* src = "src/bits.spade:55,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_2038), .output__(_e_2036));
    assign _e_2041 = \v  << _e_2043;
    assign _e_2044 = \v  >> _e_2046;
    assign \lhs  = _e_2041;
    assign \rhs  = _e_2044;
    assign _e_16911 = \lhs  | \rhs ;
    assign _e_2040 = _e_16911;
    assign \a  = _e_2036 ? _e_2040 : \v ;
    (* src = "src/bits.spade:56,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_2053), .output__(_e_2051));
    assign _e_2056 = \a  << _e_2058;
    assign _e_2059 = \a  >> _e_2061;
    assign lhs_n1 = _e_2056;
    assign rhs_n1 = _e_2059;
    assign _e_16919 = lhs_n1 | rhs_n1;
    assign _e_2055 = _e_16919;
    assign \b  = _e_2051 ? _e_2055 : \a ;
    (* src = "src/bits.spade:57,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_2068), .output__(_e_2066));
    assign _e_2071 = \b  << _e_2073;
    assign _e_2074 = \b  >> _e_2076;
    assign lhs_n2 = _e_2071;
    assign rhs_n2 = _e_2074;
    assign _e_16927 = lhs_n2 | rhs_n2;
    assign _e_16926 = _e_16927;
    assign \c  = _e_2066 ? _e_16926 : \b ;
    (* src = "src/bits.spade:58,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2083), .output__(_e_2081));
    assign _e_2086 = \c  << _e_2088;
    assign _e_2089 = \c  >> _e_2091;
    assign lhs_n3 = _e_2086;
    assign rhs_n3 = _e_2089;
    assign _e_16935 = lhs_n3 | rhs_n3;
    assign _e_2085 = _e_16935;
    assign \d  = _e_2081 ? _e_2085 : \c ;
    (* src = "src/bits.spade:59,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2098), .output__(_e_2096));
    assign _e_2101 = \d  << _e_2103;
    assign _e_2104 = \d  >> _e_2106;
    assign lhs_n4 = _e_2101;
    assign rhs_n4 = _e_2104;
    assign _e_16943 = lhs_n4 | rhs_n4;
    assign _e_2100 = _e_16943;
    assign _e_2095 = _e_2096 ? _e_2100 : \d ;
    assign output__ = _e_2095;
endmodule


module \ferisc::bits::group_mask  (
        input[3:0] base_i,
        input[4:0] count_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::group_mask )
    logic[3:0] \base ;
    assign \base  = base_i;
    logic[4:0] \count ;
    assign \count  = count_i;
    localparam[3:0] _e_2113 = 0;
    localparam[3:0] _e_2114 = 1;
    localparam[3:0] _e_2115 = 2;
    localparam[3:0] _e_2116 = 3;
    localparam[3:0] _e_2117 = 4;
    localparam[3:0] _e_2118 = 5;
    localparam[3:0] _e_2119 = 6;
    localparam[3:0] _e_2120 = 7;
    localparam[3:0] _e_2121 = 8;
    localparam[3:0] _e_2122 = 9;
    localparam[3:0] _e_2123 = 10;
    localparam[3:0] _e_2124 = 11;
    localparam[3:0] _e_2125 = 12;
    localparam[3:0] _e_2126 = 13;
    localparam[3:0] _e_2127 = 14;
    localparam[3:0] _e_2128 = 15;
    (* src = "src/bits.spade:65,5" *)
    logic[63:0] _e_2112;
    (* src = "src/bits.spade:66,14" *)
    logic[8:0] _e_2129;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[63:0] _e_16954;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_17007;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_17080;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17174;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17286;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17285;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17284;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17409;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17408;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17407;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17521;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17633;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17632;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17631;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17756;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17755;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17754;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_17854;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17948;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18060;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18059;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18058;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18183;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18182;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18181;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18295;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18407;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18406;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18405;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18530;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18529;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18528;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_18614;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_18687;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18781;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18893;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18892;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18891;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19016;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19015;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19014;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19128;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19240;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19239;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19238;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19363;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19362;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19361;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_19460;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19554;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19667;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19666;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19665;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19790;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19789;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19788;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19901;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_20014;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_20013;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_20012;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_20137;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_20136;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_20135;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n26;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n27;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n28;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n29;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[15:0] result_n30;
    (* src = "src/bits.spade:65,5" *)
    logic[15:0] _e_2110;
    logic[15:0] result_n31;
    logic[7:0] result_n32;
    logic[3:0] result_n33;
    logic[1:0] result_n34;
    logic result_n35;
    logic result_n36;
    logic[1:0] result_n37;
    logic result_n38;
    logic result_n39;
    logic[3:0] result_n40;
    logic[1:0] result_n41;
    logic result_n42;
    logic result_n43;
    logic[1:0] result_n44;
    logic result_n45;
    logic result_n46;
    logic[7:0] result_n47;
    logic[3:0] result_n48;
    logic[1:0] result_n49;
    logic result_n50;
    logic result_n51;
    logic[1:0] result_n52;
    logic result_n53;
    logic result_n54;
    logic[3:0] result_n55;
    logic[1:0] result_n56;
    logic result_n57;
    logic result_n58;
    logic[1:0] result_n59;
    logic result_n60;
    logic result_n61;
    assign _e_2112 = {_e_2128, _e_2127, _e_2126, _e_2125, _e_2124, _e_2123, _e_2122, _e_2121, _e_2120, _e_2119, _e_2118, _e_2117, _e_2116, _e_2115, _e_2114, _e_2113};
    assign _e_2129 = {\base , \count };
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2652]  \split_at_0 (.self_i(_e_2112), .output__(_e_16954));
    assign \l  = _e_16954[63:32];
    assign \r  = _e_16954[31:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2666]  \split_at_1 (.self_i(\l ), .output__(_e_17007));
    assign l_n1 = _e_17007[31:16];
    assign r_n1 = _e_17007[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2681]  \split_at_2 (.self_i(l_n1), .output__(_e_17080));
    assign l_n2 = _e_17080[15:8];
    assign r_n2 = _e_17080[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_3 (.self_i(l_n2), .output__(_e_17174));
    assign l_n3 = _e_17174[7:4];
    assign r_n3 = _e_17174[3:0];
    assign _e_17286 = l_n3;
    assign _e_17285 = {_e_17286};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_0 (.self_i(_e_2129), .args_i(_e_17285), .output__(_e_17284));
    assign \result  = {_e_17284};
    assign _e_17409 = r_n3;
    assign _e_17408 = {_e_17409};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_1 (.self_i(_e_2129), .args_i(_e_17408), .output__(_e_17407));
    assign result_n1 = {_e_17407};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_4 (.self_i(r_n2), .output__(_e_17521));
    assign l_n4 = _e_17521[7:4];
    assign r_n4 = _e_17521[3:0];
    assign _e_17633 = l_n4;
    assign _e_17632 = {_e_17633};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_2 (.self_i(_e_2129), .args_i(_e_17632), .output__(_e_17631));
    assign result_n3 = {_e_17631};
    assign _e_17756 = r_n4;
    assign _e_17755 = {_e_17756};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_3 (.self_i(_e_2129), .args_i(_e_17755), .output__(_e_17754));
    assign result_n4 = {_e_17754};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2681]  \split_at_5 (.self_i(r_n1), .output__(_e_17854));
    assign l_n5 = _e_17854[15:8];
    assign r_n5 = _e_17854[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_6 (.self_i(l_n5), .output__(_e_17948));
    assign l_n6 = _e_17948[7:4];
    assign r_n6 = _e_17948[3:0];
    assign _e_18060 = l_n6;
    assign _e_18059 = {_e_18060};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_4 (.self_i(_e_2129), .args_i(_e_18059), .output__(_e_18058));
    assign result_n7 = {_e_18058};
    assign _e_18183 = r_n6;
    assign _e_18182 = {_e_18183};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_5 (.self_i(_e_2129), .args_i(_e_18182), .output__(_e_18181));
    assign result_n8 = {_e_18181};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_7 (.self_i(r_n5), .output__(_e_18295));
    assign l_n7 = _e_18295[7:4];
    assign r_n7 = _e_18295[3:0];
    assign _e_18407 = l_n7;
    assign _e_18406 = {_e_18407};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_6 (.self_i(_e_2129), .args_i(_e_18406), .output__(_e_18405));
    assign result_n10 = {_e_18405};
    assign _e_18530 = r_n7;
    assign _e_18529 = {_e_18530};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_7 (.self_i(_e_2129), .args_i(_e_18529), .output__(_e_18528));
    assign result_n11 = {_e_18528};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2666]  \split_at_8 (.self_i(\r ), .output__(_e_18614));
    assign l_n8 = _e_18614[31:16];
    assign r_n8 = _e_18614[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2681]  \split_at_9 (.self_i(l_n8), .output__(_e_18687));
    assign l_n9 = _e_18687[15:8];
    assign r_n9 = _e_18687[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_10 (.self_i(l_n9), .output__(_e_18781));
    assign l_n10 = _e_18781[7:4];
    assign r_n10 = _e_18781[3:0];
    assign _e_18893 = l_n10;
    assign _e_18892 = {_e_18893};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_8 (.self_i(_e_2129), .args_i(_e_18892), .output__(_e_18891));
    assign result_n15 = {_e_18891};
    assign _e_19016 = r_n10;
    assign _e_19015 = {_e_19016};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_9 (.self_i(_e_2129), .args_i(_e_19015), .output__(_e_19014));
    assign result_n16 = {_e_19014};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_11 (.self_i(r_n9), .output__(_e_19128));
    assign l_n11 = _e_19128[7:4];
    assign r_n11 = _e_19128[3:0];
    assign _e_19240 = l_n11;
    assign _e_19239 = {_e_19240};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_10 (.self_i(_e_2129), .args_i(_e_19239), .output__(_e_19238));
    assign result_n18 = {_e_19238};
    assign _e_19363 = r_n11;
    assign _e_19362 = {_e_19363};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_11 (.self_i(_e_2129), .args_i(_e_19362), .output__(_e_19361));
    assign result_n19 = {_e_19361};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2681]  \split_at_12 (.self_i(r_n8), .output__(_e_19460));
    assign l_n12 = _e_19460[15:8];
    assign r_n12 = _e_19460[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_13 (.self_i(l_n12), .output__(_e_19554));
    assign l_n13 = _e_19554[7:4];
    assign r_n13 = _e_19554[3:0];
    assign _e_19667 = l_n13;
    assign _e_19666 = {_e_19667};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_12 (.self_i(_e_2129), .args_i(_e_19666), .output__(_e_19665));
    assign result_n22 = {_e_19665};
    assign _e_19790 = r_n13;
    assign _e_19789 = {_e_19790};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_13 (.self_i(_e_2129), .args_i(_e_19789), .output__(_e_19788));
    assign result_n23 = {_e_19788};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2690]  \split_at_14 (.self_i(r_n12), .output__(_e_19901));
    assign l_n14 = _e_19901[7:4];
    assign r_n14 = _e_19901[3:0];
    assign _e_20014 = l_n14;
    assign _e_20013 = {_e_20014};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_14 (.self_i(_e_2129), .args_i(_e_20013), .output__(_e_20012));
    assign result_n25 = {_e_20012};
    assign _e_20137 = r_n14;
    assign _e_20136 = {_e_20137};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2698]  \call_15 (.self_i(_e_2129), .args_i(_e_20136), .output__(_e_20135));
    assign result_n26 = {_e_20135};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "src/bits.spade:65,5" *)
    
    \std::conv::impl#9::as_uint[2577]  \as_uint_0 (.self_i(result_n30), .output__(_e_2110));
    assign result_n31 = result_n30;
    assign result_n32 = result_n14;
    assign result_n33 = result_n6;
    assign result_n34 = result_n2;
    assign result_n35 = \result ;
    assign result_n36 = result_n1;
    assign result_n37 = result_n5;
    assign result_n38 = result_n3;
    assign result_n39 = result_n4;
    assign result_n40 = result_n13;
    assign result_n41 = result_n9;
    assign result_n42 = result_n7;
    assign result_n43 = result_n8;
    assign result_n44 = result_n12;
    assign result_n45 = result_n10;
    assign result_n46 = result_n11;
    assign result_n47 = result_n29;
    assign result_n48 = result_n21;
    assign result_n49 = result_n17;
    assign result_n50 = result_n15;
    assign result_n51 = result_n16;
    assign result_n52 = result_n20;
    assign result_n53 = result_n18;
    assign result_n54 = result_n19;
    assign result_n55 = result_n28;
    assign result_n56 = result_n24;
    assign result_n57 = result_n22;
    assign result_n58 = result_n23;
    assign result_n59 = result_n27;
    assign result_n60 = result_n25;
    assign result_n61 = result_n26;
    assign output__ = _e_2110;
endmodule


module \ferisc::bits::reverse32  (
        input[31:0] v_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::reverse32 )
    logic[31:0] \v ;
    assign \v  = v_i;
    (* src = "src/bits.spade:71,5" *)
    logic[31:0] _e_2143;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[31:0] _e_20185;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_20216;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_20258;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20314;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20380;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20605;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20824;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20891;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21116;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_21330;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21384;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21452;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21676;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21895;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21962;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22187;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n26;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_22395;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_22438;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_22492;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22559;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n27;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n28;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n29;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22785;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n30;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23003;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23071;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23296;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_23508;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23564;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23630;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23855;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24074;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24141;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n45;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n46;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n47;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24366;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n48;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n49;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n50;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n51;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n52;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[31:0] result_n53;
    (* src = "src/bits.spade:71,5" *)
    logic[31:0] _e_2141;
    logic l_n20;
    logic result_n54;
    logic l_n21;
    logic r_n19;
    logic l_n22;
    logic result_n55;
    logic l_n23;
    logic result_n56;
    logic l_n24;
    logic r_n20;
    logic l_n25;
    logic r_n21;
    logic l_n26;
    logic result_n57;
    logic l_n27;
    logic r_n22;
    logic l_n28;
    logic r_n23;
    logic result_n58;
    logic r_n24;
    logic l_n29;
    logic r_n25;
    logic result_n59;
    logic r_n26;
    logic result_n60;
    logic r_n27;
    logic result_n61;
    logic r_n28;
    logic l_n30;
    logic r_n29;
    logic result_n62;
    logic r_n30;
    (* src = "src/bits.spade:71,5" *)
    
    \std::conv::impl#14::as_bits[2578]  \as_bits_0 (.self_i(\v ), .output__(_e_2143));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2640]  \split_at_0 (.self_i(_e_2143), .output__(_e_20185));
    assign \l  = _e_20185[31:16];
    assign \r  = _e_20185[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2642]  \split_at_1 (.self_i(\r ), .output__(_e_20216));
    assign l_n1 = _e_20216[15:8];
    assign r_n1 = _e_20216[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_2 (.self_i(r_n1), .output__(_e_20258));
    assign l_n2 = _e_20258[7:4];
    assign r_n2 = _e_20258[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_3 (.self_i(r_n2), .output__(_e_20314));
    assign l_n3 = _e_20314[3:2];
    assign r_n3 = _e_20314[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_4 (.self_i(r_n3), .output__(_e_20380));
    assign \result  = _e_20380[1];
    assign r_n4 = _e_20380[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_0 (.self_i(r_n4), .other_i(\result ), .output__(result_n1));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_5 (.self_i(l_n3), .output__(_e_20605));
    assign result_n2 = _e_20605[1];
    assign result_n3 = _e_20605[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_1 (.self_i(result_n3), .other_i(result_n2), .output__(result_n4));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_2 (.self_i(result_n1), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_6 (.self_i(l_n2), .output__(_e_20824));
    assign l_n4 = _e_20824[3:2];
    assign r_n5 = _e_20824[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_7 (.self_i(r_n5), .output__(_e_20891));
    assign result_n6 = _e_20891[1];
    assign r_n6 = _e_20891[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_3 (.self_i(r_n6), .other_i(result_n6), .output__(result_n7));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_8 (.self_i(l_n4), .output__(_e_21116));
    assign result_n8 = _e_21116[1];
    assign r_n7 = _e_21116[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_4 (.self_i(r_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_5 (.self_i(result_n7), .other_i(result_n9), .output__(result_n10));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_6 (.self_i(result_n5), .other_i(result_n10), .output__(result_n11));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_9 (.self_i(l_n1), .output__(_e_21330));
    assign l_n5 = _e_21330[7:4];
    assign r_n8 = _e_21330[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_10 (.self_i(r_n8), .output__(_e_21384));
    assign l_n6 = _e_21384[3:2];
    assign r_n9 = _e_21384[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_11 (.self_i(r_n9), .output__(_e_21452));
    assign result_n12 = _e_21452[1];
    assign result_n13 = _e_21452[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_7 (.self_i(result_n13), .other_i(result_n12), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_12 (.self_i(l_n6), .output__(_e_21676));
    assign result_n15 = _e_21676[1];
    assign result_n16 = _e_21676[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_8 (.self_i(result_n16), .other_i(result_n15), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_9 (.self_i(result_n14), .other_i(result_n17), .output__(result_n18));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_13 (.self_i(l_n5), .output__(_e_21895));
    assign l_n7 = _e_21895[3:2];
    assign r_n10 = _e_21895[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_14 (.self_i(r_n10), .output__(_e_21962));
    assign result_n19 = _e_21962[1];
    assign r_n11 = _e_21962[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_10 (.self_i(r_n11), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_15 (.self_i(l_n7), .output__(_e_22187));
    assign result_n21 = _e_22187[1];
    assign result_n22 = _e_22187[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_11 (.self_i(result_n22), .other_i(result_n21), .output__(result_n23));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_12 (.self_i(result_n20), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_13 (.self_i(result_n18), .other_i(result_n24), .output__(result_n25));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_14 (.self_i(result_n11), .other_i(result_n25), .output__(result_n26));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2642]  \split_at_16 (.self_i(\l ), .output__(_e_22395));
    assign l_n8 = _e_22395[15:8];
    assign r_n12 = _e_22395[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_17 (.self_i(r_n12), .output__(_e_22438));
    assign l_n9 = _e_22438[7:4];
    assign r_n13 = _e_22438[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_18 (.self_i(r_n13), .output__(_e_22492));
    assign l_n10 = _e_22492[3:2];
    assign r_n14 = _e_22492[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_19 (.self_i(r_n14), .output__(_e_22559));
    assign result_n27 = _e_22559[1];
    assign result_n28 = _e_22559[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_15 (.self_i(result_n28), .other_i(result_n27), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_20 (.self_i(l_n10), .output__(_e_22785));
    assign l_n11 = _e_22785[1];
    assign result_n30 = _e_22785[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_16 (.self_i(result_n30), .other_i(l_n11), .output__(result_n31));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_17 (.self_i(result_n29), .other_i(result_n31), .output__(result_n32));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_21 (.self_i(l_n9), .output__(_e_23003));
    assign l_n12 = _e_23003[3:2];
    assign r_n15 = _e_23003[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_22 (.self_i(r_n15), .output__(_e_23071));
    assign result_n33 = _e_23071[1];
    assign result_n34 = _e_23071[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_18 (.self_i(result_n34), .other_i(result_n33), .output__(result_n35));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_23 (.self_i(l_n12), .output__(_e_23296));
    assign l_n13 = _e_23296[1];
    assign result_n36 = _e_23296[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_19 (.self_i(result_n36), .other_i(l_n13), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_20 (.self_i(result_n35), .other_i(result_n37), .output__(result_n38));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_21 (.self_i(result_n32), .other_i(result_n38), .output__(result_n39));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_24 (.self_i(l_n8), .output__(_e_23508));
    assign l_n14 = _e_23508[7:4];
    assign r_n16 = _e_23508[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_25 (.self_i(r_n16), .output__(_e_23564));
    assign l_n15 = _e_23564[3:2];
    assign r_n17 = _e_23564[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_26 (.self_i(r_n17), .output__(_e_23630));
    assign l_n16 = _e_23630[1];
    assign result_n40 = _e_23630[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_22 (.self_i(result_n40), .other_i(l_n16), .output__(result_n41));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_27 (.self_i(l_n15), .output__(_e_23855));
    assign l_n17 = _e_23855[1];
    assign result_n42 = _e_23855[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_23 (.self_i(result_n42), .other_i(l_n17), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_24 (.self_i(result_n41), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_28 (.self_i(l_n14), .output__(_e_24074));
    assign l_n18 = _e_24074[3:2];
    assign r_n18 = _e_24074[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_29 (.self_i(r_n18), .output__(_e_24141));
    assign result_n45 = _e_24141[1];
    assign result_n46 = _e_24141[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_25 (.self_i(result_n46), .other_i(result_n45), .output__(result_n47));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_30 (.self_i(l_n18), .output__(_e_24366));
    assign l_n19 = _e_24366[1];
    assign result_n48 = _e_24366[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_26 (.self_i(result_n48), .other_i(l_n19), .output__(result_n49));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_27 (.self_i(result_n47), .other_i(result_n49), .output__(result_n50));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_28 (.self_i(result_n44), .other_i(result_n50), .output__(result_n51));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_29 (.self_i(result_n39), .other_i(result_n51), .output__(result_n52));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2641]  \concat_30 (.self_i(result_n26), .other_i(result_n52), .output__(result_n53));
    (* src = "src/bits.spade:71,5" *)
    
    \std::conv::impl#9::as_uint[2570]  \as_uint_0 (.self_i(result_n53), .output__(_e_2141));
    assign l_n20 = \result ;
    assign result_n54 = r_n4;
    assign l_n21 = result_n2;
    assign r_n19 = result_n3;
    assign l_n22 = result_n6;
    assign result_n55 = r_n6;
    assign l_n23 = result_n8;
    assign result_n56 = r_n7;
    assign l_n24 = result_n12;
    assign r_n20 = result_n13;
    assign l_n25 = result_n15;
    assign r_n21 = result_n16;
    assign l_n26 = result_n19;
    assign result_n57 = r_n11;
    assign l_n27 = result_n21;
    assign r_n22 = result_n22;
    assign l_n28 = result_n27;
    assign r_n23 = result_n28;
    assign result_n58 = l_n11;
    assign r_n24 = result_n30;
    assign l_n29 = result_n33;
    assign r_n25 = result_n34;
    assign result_n59 = l_n13;
    assign r_n26 = result_n36;
    assign result_n60 = l_n16;
    assign r_n27 = result_n40;
    assign result_n61 = l_n17;
    assign r_n28 = result_n42;
    assign l_n30 = result_n45;
    assign r_n29 = result_n46;
    assign result_n62 = l_n19;
    assign r_n30 = result_n48;
    assign output__ = _e_2141;
endmodule


module \ferisc::bits::reverse16  (
        input[15:0] v_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::reverse16 )
    logic[15:0] \v ;
    assign \v  = v_i;
    (* src = "src/bits.spade:75,5" *)
    logic[15:0] _e_2148;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_24557;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_24587;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24631;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24686;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24874;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25058;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25113;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25302;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_25478;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25521;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25576;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25765;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25948;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_26004;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_26193;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n17;
    (* src = "src/bits.spade:75,5" *)
    logic[15:0] _e_2146;
    logic result_n18;
    logic r_n14;
    logic l_n13;
    logic result_n19;
    logic result_n20;
    logic result_n21;
    logic result_n22;
    logic result_n23;
    logic result_n24;
    logic result_n25;
    logic l_n14;
    logic result_n26;
    logic result_n27;
    logic result_n28;
    logic result_n29;
    logic result_n30;
    (* src = "src/bits.spade:75,5" *)
    
    \std::conv::impl#14::as_bits[2580]  \as_bits_0 (.self_i(\v ), .output__(_e_2148));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2642]  \split_at_0 (.self_i(_e_2148), .output__(_e_24557));
    assign \l  = _e_24557[15:8];
    assign \r  = _e_24557[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_1 (.self_i(\r ), .output__(_e_24587));
    assign l_n1 = _e_24587[7:4];
    assign r_n1 = _e_24587[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_2 (.self_i(r_n1), .output__(_e_24631));
    assign l_n2 = _e_24631[3:2];
    assign r_n2 = _e_24631[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_3 (.self_i(r_n2), .output__(_e_24686));
    assign l_n3 = _e_24686[1];
    assign \result  = _e_24686[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_0 (.self_i(\result ), .other_i(l_n3), .output__(result_n1));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_4 (.self_i(l_n2), .output__(_e_24874));
    assign result_n2 = _e_24874[1];
    assign r_n3 = _e_24874[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_1 (.self_i(r_n3), .other_i(result_n2), .output__(result_n3));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_2 (.self_i(result_n1), .other_i(result_n3), .output__(result_n4));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_5 (.self_i(l_n1), .output__(_e_25058));
    assign l_n4 = _e_25058[3:2];
    assign r_n4 = _e_25058[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_6 (.self_i(r_n4), .output__(_e_25113));
    assign l_n5 = _e_25113[1];
    assign r_n5 = _e_25113[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_3 (.self_i(r_n5), .other_i(l_n5), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_7 (.self_i(l_n4), .output__(_e_25302));
    assign l_n6 = _e_25302[1];
    assign r_n6 = _e_25302[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_4 (.self_i(r_n6), .other_i(l_n6), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_5 (.self_i(result_n5), .other_i(result_n6), .output__(result_n7));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_6 (.self_i(result_n4), .other_i(result_n7), .output__(result_n8));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2658]  \split_at_8 (.self_i(\l ), .output__(_e_25478));
    assign l_n7 = _e_25478[7:4];
    assign r_n7 = _e_25478[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_9 (.self_i(r_n7), .output__(_e_25521));
    assign l_n8 = _e_25521[3:2];
    assign r_n8 = _e_25521[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_10 (.self_i(r_n8), .output__(_e_25576));
    assign l_n9 = _e_25576[1];
    assign r_n9 = _e_25576[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_7 (.self_i(r_n9), .other_i(l_n9), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_11 (.self_i(l_n8), .output__(_e_25765));
    assign result_n10 = _e_25765[1];
    assign r_n10 = _e_25765[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_8 (.self_i(r_n10), .other_i(result_n10), .output__(result_n11));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_9 (.self_i(result_n9), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2668]  \split_at_12 (.self_i(l_n7), .output__(_e_25948));
    assign l_n10 = _e_25948[3:2];
    assign r_n11 = _e_25948[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_13 (.self_i(r_n11), .output__(_e_26004));
    assign l_n11 = _e_26004[1];
    assign r_n12 = _e_26004[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_10 (.self_i(r_n12), .other_i(l_n11), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2676]  \split_at_14 (.self_i(l_n10), .output__(_e_26193));
    assign l_n12 = _e_26193[1];
    assign r_n13 = _e_26193[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2678]  \concat_11 (.self_i(r_n13), .other_i(l_n12), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2670]  \concat_12 (.self_i(result_n13), .other_i(result_n14), .output__(result_n15));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2660]  \concat_13 (.self_i(result_n12), .other_i(result_n15), .output__(result_n16));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2644]  \concat_14 (.self_i(result_n8), .other_i(result_n16), .output__(result_n17));
    (* src = "src/bits.spade:75,5" *)
    
    \std::conv::impl#9::as_uint[2577]  \as_uint_0 (.self_i(result_n17), .output__(_e_2146));
    assign result_n18 = l_n3;
    assign r_n14 = \result ;
    assign l_n13 = result_n2;
    assign result_n19 = r_n3;
    assign result_n20 = l_n5;
    assign result_n21 = r_n5;
    assign result_n22 = l_n6;
    assign result_n23 = r_n6;
    assign result_n24 = l_n9;
    assign result_n25 = r_n9;
    assign l_n14 = result_n10;
    assign result_n26 = r_n10;
    assign result_n27 = l_n11;
    assign result_n28 = r_n12;
    assign result_n29 = l_n12;
    assign result_n30 = r_n13;
    assign output__ = _e_2146;
endmodule


module \ferisc::bits::bit16  (
        input[15:0] v_i,
        input[3:0] i_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::bit16 )
    logic[15:0] \v ;
    assign \v  = v_i;
    logic[3:0] \i ;
    assign \i  = i_i;
    logic[15:0] _e_2155;
    (* src = "src/bits.spade:79,6" *)
    logic[15:0] _e_2153;
    localparam[15:0] _e_2157 = 1;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26353;
    logic[15:0] _e_26352;
    localparam[15:0] _e_2158 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26358;
    assign _e_2155 = {12'b0, \i };
    assign _e_2153 = \v  >> _e_2155;
    assign \lhs  = _e_2153;
    assign \rhs  = _e_2157;
    assign _e_26353 = \lhs  & \rhs ;
    assign _e_26352 = _e_26353;
    assign _e_26358 = _e_26352 == _e_2158;
    assign output__ = _e_26358;
endmodule


module \ferisc::bits::bit8  (
        input[7:0] v_i,
        input[2:0] i_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::bit8 )
    logic[7:0] \v ;
    assign \v  = v_i;
    logic[2:0] \i ;
    assign \i  = i_i;
    logic[7:0] _e_2164;
    (* src = "src/bits.spade:83,6" *)
    logic[7:0] _e_2162;
    localparam[7:0] _e_2166 = 1;
    logic[7:0] \lhs ;
    logic[7:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_26363;
    logic[7:0] _e_26362;
    localparam[7:0] _e_2167 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2160;
    assign _e_2164 = {5'b0, \i };
    assign _e_2162 = \v  >> _e_2164;
    assign \lhs  = _e_2162;
    assign \rhs  = _e_2166;
    assign _e_26363 = \lhs  & \rhs ;
    assign _e_26362 = _e_26363;
    assign _e_2160 = _e_26362 == _e_2167;
    assign output__ = _e_2160;
endmodule


module \ferisc::bits::onehot8  (
        input[2:0] i_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::bits::onehot8 )
    logic[2:0] \i ;
    assign \i  = i_i;
    localparam[7:0] _e_2170 = 1;
    logic[7:0] _e_2171;
    (* src = "src/bits.spade:87,5" *)
    logic[7:0] _e_2169;
    assign _e_2171 = {5'b0, \i };
    assign _e_2169 = _e_2170 << _e_2171;
    assign output__ = _e_2169;
endmodule


module \ferisc::bits::sat_add32  (
        input[5:0] a_i,
        input[5:0] b_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::bits::sat_add32 )
    logic[5:0] \a ;
    assign \a  = a_i;
    logic[5:0] \b ;
    assign \b  = b_i;
    (* src = "src/bits.spade:92,24" *)
    logic[6:0] \sum ;
    localparam[6:0] _e_2181 = 32;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_2179;
    localparam[5:0] _e_2183 = 32;
    (* src = "src/bits.spade:96,9" *)
    logic[5:0] _e_2185;
    (* src = "src/bits.spade:93,5" *)
    logic[5:0] _e_2178;
    assign \sum  = \a  + \b ;
    assign _e_2179 = \sum  >= _e_2181;
    assign _e_2185 = \sum [5:0];
    assign _e_2178 = _e_2179 ? _e_2183 : _e_2185;
    assign output__ = _e_2178;
endmodule


module \ferisc::bits::field[2636]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::bits::field[2636] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/bits.spade:102,11" *)
    logic[31:0] _e_2189;
    (* src = "src/bits.spade:102,5" *)
    logic[1:0] _e_2188;
    assign _e_2189 = \v  >> \lsb ;
    assign _e_2188 = _e_2189[1:0];
    assign output__ = _e_2188;
endmodule


module \ferisc::bits::field[2628]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::bits::field[2628] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/bits.spade:102,11" *)
    logic[31:0] _e_2189;
    (* src = "src/bits.spade:102,5" *)
    logic[2:0] _e_2188;
    assign _e_2189 = \v  >> \lsb ;
    assign _e_2188 = _e_2189[2:0];
    assign output__ = _e_2188;
endmodule


module \ferisc::bits::field[2626]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[3:0] output__
    );
    `COCOTB_CODE( ferisc::bits::field[2626] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/bits.spade:102,11" *)
    logic[31:0] _e_2189;
    (* src = "src/bits.spade:102,5" *)
    logic[3:0] _e_2188;
    assign _e_2189 = \v  >> \lsb ;
    assign _e_2188 = _e_2189[3:0];
    assign output__ = _e_2188;
endmodule


module \ferisc::bits::field[2627]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[4:0] output__
    );
    `COCOTB_CODE( ferisc::bits::field[2627] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/bits.spade:102,11" *)
    logic[31:0] _e_2189;
    (* src = "src/bits.spade:102,5" *)
    logic[4:0] _e_2188;
    assign _e_2189 = \v  >> \lsb ;
    assign _e_2188 = _e_2189[4:0];
    assign output__ = _e_2188;
endmodule


module \ferisc::bits::field[2625]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::bits::field[2625] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/bits.spade:102,11" *)
    logic[31:0] _e_2189;
    (* src = "src/bits.spade:102,5" *)
    logic[7:0] _e_2188;
    assign _e_2189 = \v  >> \lsb ;
    assign _e_2188 = _e_2189[7:0];
    assign output__ = _e_2188;
endmodule


module \ferisc::bits::flag  (
        input[31:0] v_i,
        input[31:0] b_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::flag )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \b ;
    assign \b  = b_i;
    (* src = "src/bits.spade:106,6" *)
    logic[31:0] _e_2195;
    localparam[31:0] _e_2198 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26375;
    logic[31:0] _e_2194;
    localparam[31:0] _e_2199 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2193;
    assign _e_2195 = \v  >> \b ;
    assign \lhs  = _e_2195;
    assign \rhs  = _e_2198;
    assign _e_26375 = \lhs  & \rhs ;
    assign _e_2194 = _e_26375;
    assign _e_2193 = _e_2194 == _e_2199;
    assign output__ = _e_2193;
endmodule


module \ferisc::bits::bit4  (
        input[3:0] v_i,
        input[31:0] i_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::bit4 )
    logic[3:0] \v ;
    assign \v  = v_i;
    logic[31:0] \i ;
    assign \i  = i_i;
    logic[31:0] _e_2204;
    (* src = "src/bits.spade:110,6" *)
    logic[31:0] _e_2203;
    localparam[31:0] _e_2207 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26385;
    logic[31:0] _e_26384;
    localparam[31:0] _e_2208 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2201;
    assign _e_2204 = {28'b0, \v };
    assign _e_2203 = _e_2204 >> \i ;
    assign \lhs  = _e_2203;
    assign \rhs  = _e_2207;
    assign _e_26385 = \lhs  & \rhs ;
    assign _e_26384 = _e_26385;
    assign _e_2201 = _e_26384 == _e_2208;
    assign output__ = _e_2201;
endmodule


module \ferisc::core::pads::merge  (
        input[15:0] v_i,
        input[31:0] w_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::core::pads::merge )
    logic[15:0] \v ;
    assign \v  = v_i;
    logic[31:0] \w ;
    assign \w  = w_i;
    (* src = "src/core/pads.spade:13,11" *)
    logic[15:0] _e_2214;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_26394;
    logic[15:0] _e_2213;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26401;
    logic[15:0] _e_26400;
    (* src = "src/core/pads.spade:13,22" *)
    logic[15:0] _e_2217;
    (* src = "src/core/pads.spade:13,30" *)
    logic[15:0] _e_2219;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26409;
    logic[15:0] _e_2216;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26417;
    logic[15:0] _e_26416;
    assign _e_2214 = \w [31:16];
    assign \bits  = _e_2214;
    assign _e_26394 = ~\bits ;
    assign _e_2213 = _e_26394;
    assign \lhs  = \v ;
    assign \rhs  = _e_2213;
    assign _e_26401 = \lhs  & \rhs ;
    assign _e_26400 = _e_26401;
    assign _e_2217 = \w [15:0];
    assign _e_2219 = \w [31:16];
    assign lhs_n1 = _e_2217;
    assign rhs_n1 = _e_2219;
    assign _e_26409 = lhs_n1 & rhs_n1;
    assign _e_2216 = _e_26409;
    assign lhs_n2 = _e_26400;
    assign rhs_n2 = _e_2216;
    assign _e_26417 = lhs_n2 | rhs_n2;
    assign _e_26416 = _e_26417;
    assign output__ = _e_26416;
endmodule


module \ferisc::core::pads::combine  (
        input[15:0] lo_mask_i,
        input[15:0] lo_val_i,
        input[15:0] hi_mask_i,
        input[15:0] hi_val_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::pads::combine )
    logic[15:0] \lo_mask ;
    assign \lo_mask  = lo_mask_i;
    logic[15:0] \lo_val ;
    assign \lo_val  = lo_val_i;
    logic[15:0] \hi_mask ;
    assign \hi_mask  = hi_mask_i;
    logic[15:0] \hi_val ;
    assign \hi_val  = hi_val_i;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26425;
    logic[15:0] _e_26424;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26433;
    logic[15:0] _e_2228;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_26440;
    logic[15:0] _e_2231;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26447;
    logic[15:0] _e_26446;
    logic[15:0] lhs_n3;
    logic[15:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26455;
    logic[15:0] _e_26454;
    logic[15:0] lhs_n4;
    logic[15:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26463;
    logic[15:0] _e_2226;
    (* src = "src/core/pads.spade:18,5" *)
    logic[31:0] _e_2222;
    assign \lhs  = \lo_mask ;
    assign \rhs  = \hi_mask ;
    assign _e_26425 = \lhs  | \rhs ;
    assign _e_26424 = _e_26425;
    assign lhs_n1 = \lo_val ;
    assign rhs_n1 = \lo_mask ;
    assign _e_26433 = lhs_n1 & rhs_n1;
    assign _e_2228 = _e_26433;
    assign \bits  = \hi_mask ;
    assign _e_26440 = ~\bits ;
    assign _e_2231 = _e_26440;
    assign lhs_n2 = _e_2228;
    assign rhs_n2 = _e_2231;
    assign _e_26447 = lhs_n2 & rhs_n2;
    assign _e_26446 = _e_26447;
    assign lhs_n3 = \hi_val ;
    assign rhs_n3 = \hi_mask ;
    assign _e_26455 = lhs_n3 & rhs_n3;
    assign _e_26454 = _e_26455;
    assign lhs_n4 = _e_26446;
    assign rhs_n4 = _e_26454;
    assign _e_26463 = lhs_n4 | rhs_n4;
    assign _e_2226 = _e_26463;
    assign _e_2222 = {_e_26424, _e_2226};
    assign output__ = _e_2222;
endmodule


module \ferisc::core::pads::out_write  (
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::pads::out_write )
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/pads.spade:30,30" *)
    logic[134:0] _e_2239;
    (* src = "src/core/pads.spade:30,30" *)
    logic[15:0] _e_2238;
    (* src = "src/core/pads.spade:30,46" *)
    logic[134:0] _e_2242;
    (* src = "src/core/pads.spade:30,46" *)
    logic[15:0] _e_2241;
    (* src = "src/core/pads.spade:30,61" *)
    logic[134:0] _e_2245;
    (* src = "src/core/pads.spade:30,61" *)
    logic[15:0] _e_2244;
    (* src = "src/core/pads.spade:30,77" *)
    logic[134:0] _e_2248;
    (* src = "src/core/pads.spade:30,77" *)
    logic[15:0] _e_2247;
    (* src = "src/core/pads.spade:30,22" *)
    logic[31:0] _e_2252;
    (* src = "src/core/pads.spade:30,9" *)
    logic[15:0] \m01 ;
    (* src = "src/core/pads.spade:30,9" *)
    logic[15:0] \v01 ;
    (* src = "src/core/pads.spade:31,30" *)
    logic[134:0] _e_2255;
    (* src = "src/core/pads.spade:31,30" *)
    logic[15:0] _e_2254;
    (* src = "src/core/pads.spade:31,46" *)
    logic[134:0] _e_2258;
    (* src = "src/core/pads.spade:31,46" *)
    logic[15:0] _e_2257;
    (* src = "src/core/pads.spade:31,61" *)
    logic[134:0] _e_2261;
    (* src = "src/core/pads.spade:31,61" *)
    logic[15:0] _e_2260;
    (* src = "src/core/pads.spade:31,77" *)
    logic[134:0] _e_2264;
    (* src = "src/core/pads.spade:31,77" *)
    logic[15:0] _e_2263;
    (* src = "src/core/pads.spade:31,22" *)
    logic[31:0] _e_2253;
    (* src = "src/core/pads.spade:31,9" *)
    logic[15:0] \m23 ;
    (* src = "src/core/pads.spade:31,9" *)
    logic[15:0] \v23 ;
    (* src = "src/core/pads.spade:32,23" *)
    logic[31:0] _e_2276;
    (* src = "src/core/pads.spade:32,9" *)
    logic[15:0] \mask ;
    (* src = "src/core/pads.spade:32,9" *)
    logic[15:0] \val ;
    (* src = "src/core/pads.spade:33,5" *)
    logic[31:0] _e_2277;
    assign _e_2239 = \s0 [397:263];
    assign _e_2238 = _e_2239[117:102];
    assign _e_2242 = \s0 [397:263];
    assign _e_2241 = _e_2242[101:86];
    assign _e_2245 = \s1 [397:263];
    assign _e_2244 = _e_2245[117:102];
    assign _e_2248 = \s1 [397:263];
    assign _e_2247 = _e_2248[101:86];
    (* src = "src/core/pads.spade:30,22" *)
    
    \ferisc::core::pads::combine  \combine_0 (.lo_mask_i(_e_2238), .lo_val_i(_e_2241), .hi_mask_i(_e_2244), .hi_val_i(_e_2247), .output__(_e_2252));
    assign \m01  = _e_2252[31:16];
    assign \v01  = _e_2252[15:0];
    assign _e_2255 = \s2 [397:263];
    assign _e_2254 = _e_2255[117:102];
    assign _e_2258 = \s2 [397:263];
    assign _e_2257 = _e_2258[101:86];
    assign _e_2261 = \s3 [397:263];
    assign _e_2260 = _e_2261[117:102];
    assign _e_2264 = \s3 [397:263];
    assign _e_2263 = _e_2264[101:86];
    (* src = "src/core/pads.spade:31,22" *)
    
    \ferisc::core::pads::combine  \combine_1 (.lo_mask_i(_e_2254), .lo_val_i(_e_2257), .hi_mask_i(_e_2260), .hi_val_i(_e_2263), .output__(_e_2253));
    assign \m23  = _e_2253[31:16];
    assign \v23  = _e_2253[15:0];
    (* src = "src/core/pads.spade:32,23" *)
    
    \ferisc::core::pads::combine  \combine_2 (.lo_mask_i(\m01 ), .lo_val_i(\v01 ), .hi_mask_i(\m23 ), .hi_val_i(\v23 ), .output__(_e_2276));
    assign \mask  = _e_2276[31:16];
    assign \val  = _e_2276[15:0];
    assign _e_2277 = {\mask , \val };
    assign output__ = _e_2277;
endmodule


module \ferisc::core::pads::dir_write  (
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::pads::dir_write )
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/pads.spade:37,30" *)
    logic[134:0] _e_2283;
    (* src = "src/core/pads.spade:37,30" *)
    logic[15:0] _e_2282;
    (* src = "src/core/pads.spade:37,46" *)
    logic[134:0] _e_2286;
    (* src = "src/core/pads.spade:37,46" *)
    logic[15:0] _e_2285;
    (* src = "src/core/pads.spade:37,61" *)
    logic[134:0] _e_2289;
    (* src = "src/core/pads.spade:37,61" *)
    logic[15:0] _e_2288;
    (* src = "src/core/pads.spade:37,77" *)
    logic[134:0] _e_2292;
    (* src = "src/core/pads.spade:37,77" *)
    logic[15:0] _e_2291;
    (* src = "src/core/pads.spade:37,22" *)
    logic[31:0] _e_2296;
    (* src = "src/core/pads.spade:37,9" *)
    logic[15:0] \m01 ;
    (* src = "src/core/pads.spade:37,9" *)
    logic[15:0] \v01 ;
    (* src = "src/core/pads.spade:38,30" *)
    logic[134:0] _e_2299;
    (* src = "src/core/pads.spade:38,30" *)
    logic[15:0] _e_2298;
    (* src = "src/core/pads.spade:38,46" *)
    logic[134:0] _e_2302;
    (* src = "src/core/pads.spade:38,46" *)
    logic[15:0] _e_2301;
    (* src = "src/core/pads.spade:38,61" *)
    logic[134:0] _e_2305;
    (* src = "src/core/pads.spade:38,61" *)
    logic[15:0] _e_2304;
    (* src = "src/core/pads.spade:38,77" *)
    logic[134:0] _e_2308;
    (* src = "src/core/pads.spade:38,77" *)
    logic[15:0] _e_2307;
    (* src = "src/core/pads.spade:38,22" *)
    logic[31:0] _e_2312;
    (* src = "src/core/pads.spade:38,9" *)
    logic[15:0] \m23 ;
    (* src = "src/core/pads.spade:38,9" *)
    logic[15:0] \v23 ;
    (* src = "src/core/pads.spade:39,23" *)
    logic[31:0] _e_2313;
    (* src = "src/core/pads.spade:39,9" *)
    logic[15:0] \mask ;
    (* src = "src/core/pads.spade:39,9" *)
    logic[15:0] \val ;
    (* src = "src/core/pads.spade:40,5" *)
    logic[31:0] _e_2321;
    assign _e_2283 = \s0 [397:263];
    assign _e_2282 = _e_2283[85:70];
    assign _e_2286 = \s0 [397:263];
    assign _e_2285 = _e_2286[69:54];
    assign _e_2289 = \s1 [397:263];
    assign _e_2288 = _e_2289[85:70];
    assign _e_2292 = \s1 [397:263];
    assign _e_2291 = _e_2292[69:54];
    (* src = "src/core/pads.spade:37,22" *)
    
    \ferisc::core::pads::combine  \combine_0 (.lo_mask_i(_e_2282), .lo_val_i(_e_2285), .hi_mask_i(_e_2288), .hi_val_i(_e_2291), .output__(_e_2296));
    assign \m01  = _e_2296[31:16];
    assign \v01  = _e_2296[15:0];
    assign _e_2299 = \s2 [397:263];
    assign _e_2298 = _e_2299[85:70];
    assign _e_2302 = \s2 [397:263];
    assign _e_2301 = _e_2302[69:54];
    assign _e_2305 = \s3 [397:263];
    assign _e_2304 = _e_2305[85:70];
    assign _e_2308 = \s3 [397:263];
    assign _e_2307 = _e_2308[69:54];
    (* src = "src/core/pads.spade:38,22" *)
    
    \ferisc::core::pads::combine  \combine_1 (.lo_mask_i(_e_2298), .lo_val_i(_e_2301), .hi_mask_i(_e_2304), .hi_val_i(_e_2307), .output__(_e_2312));
    assign \m23  = _e_2312[31:16];
    assign \v23  = _e_2312[15:0];
    (* src = "src/core/pads.spade:39,23" *)
    
    \ferisc::core::pads::combine  \combine_2 (.lo_mask_i(\m01 ), .lo_val_i(\v01 ), .hi_mask_i(\m23 ), .hi_val_i(\v23 ), .output__(_e_2313));
    assign \mask  = _e_2313[31:16];
    assign \val  = _e_2313[15:0];
    assign _e_2321 = {\mask , \val };
    assign output__ = _e_2321;
endmodule


module \ferisc::core::link::link_from  (
        input[397:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link::link_from )
    logic[397:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core/link.spade:12,5" *)
    logic _e_2326;
    (* src = "src/core/link.spade:12,18" *)
    logic[1:0] _e_2329;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26468;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26472;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26473;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26471;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2325;
    assign _e_2326 = \s [2];
    assign _e_2329 = \s [1:0];
    assign _e_26468 = _e_2329 == \m ;
    assign _e_26472 = {_e_2326};
    assign _e_26473 = {_e_26468};
    assign _e_26471 = _e_26472 & _e_26473;
    assign _e_2325 = _e_26471;
    assign output__ = _e_2325;
endmodule


module \ferisc::core::link::link_room  (
        input[397:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link::link_room )
    logic[397:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core/link.spade:17,6" *)
    logic _e_2335;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26482;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26481;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2334;
    (* src = "src/core/link.spade:17,26" *)
    logic[33:0] _e_2340;
    (* src = "src/core/link.spade:17,26" *)
    logic _e_2339;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26490;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26489;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26488;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26498;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26499;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26497;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_2333;
    (* src = "src/core/link.spade:17,6" *)
    
    \ferisc::core::link::link_from  \link_from_0 (.s_i(\s ), .m_i(\m ), .output__(_e_2335));
    assign _e_26482 = {_e_2335};
    assign _e_26481 = ~_e_26482;
    assign _e_2334 = _e_26481;
    assign _e_2340 = \s [262:229];
    assign _e_2339 = _e_2340[0];
    assign _e_26490 = {_e_2339};
    assign _e_26489 = ~_e_26490;
    assign _e_26488 = _e_26489;
    assign _e_26498 = {_e_2334};
    assign _e_26499 = {_e_26488};
    assign _e_26497 = _e_26498 | _e_26499;
    assign _e_2333 = _e_26497;
    assign output__ = _e_2333;
endmodule


module \ferisc::core::link::rx_link  (
        input[1:0] m_i,
        input turn_i,
        input[33:0] rx_i,
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::core::link::rx_link )
    logic[1:0] \m ;
    assign \m  = m_i;
    logic \turn ;
    assign \turn  = turn_i;
    logic[33:0] \rx ;
    assign \rx  = rx_i;
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/link.spade:31,18" *)
    logic _e_2346;
    (* src = "src/core/link.spade:31,38" *)
    logic _e_2349;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26508;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26509;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26507;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26506;
    (* src = "src/core/link.spade:31,58" *)
    logic _e_2352;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26518;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26519;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26517;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26516;
    (* src = "src/core/link.spade:31,78" *)
    logic _e_2355;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26528;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26529;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26527;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \linked ;
    (* src = "src/core/link.spade:32,16" *)
    logic _e_2362;
    (* src = "src/core/link.spade:32,36" *)
    logic _e_2365;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26538;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26539;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26537;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26536;
    (* src = "src/core/link.spade:32,56" *)
    logic _e_2368;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26548;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26549;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26547;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2360;
    (* src = "src/core/link.spade:32,76" *)
    logic _e_2371;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26558;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26559;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26557;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \room ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26568;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26569;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26567;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2379;
    (* src = "src/core/link.spade:33,46" *)
    logic _e_2383;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26578;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26577;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2382;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26586;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26587;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26585;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26584;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26596;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26597;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26595;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2377;
    (* src = "src/core/link.spade:33,5" *)
    logic[1:0] _e_2375;
    (* src = "src/core/link.spade:31,18" *)
    
    \ferisc::core::link::link_from  \link_from_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_2346));
    (* src = "src/core/link.spade:31,38" *)
    
    \ferisc::core::link::link_from  \link_from_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_2349));
    assign _e_26508 = {_e_2346};
    assign _e_26509 = {_e_2349};
    assign _e_26507 = _e_26508 | _e_26509;
    assign _e_26506 = _e_26507;
    (* src = "src/core/link.spade:31,58" *)
    
    \ferisc::core::link::link_from  \link_from_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_2352));
    assign _e_26518 = {_e_26506};
    assign _e_26519 = {_e_2352};
    assign _e_26517 = _e_26518 | _e_26519;
    assign _e_26516 = _e_26517;
    (* src = "src/core/link.spade:31,78" *)
    
    \ferisc::core::link::link_from  \link_from_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_2355));
    assign _e_26528 = {_e_26516};
    assign _e_26529 = {_e_2355};
    assign _e_26527 = _e_26528 | _e_26529;
    assign \linked  = _e_26527;
    (* src = "src/core/link.spade:32,16" *)
    
    \ferisc::core::link::link_room  \link_room_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_2362));
    (* src = "src/core/link.spade:32,36" *)
    
    \ferisc::core::link::link_room  \link_room_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_2365));
    assign _e_26538 = {_e_2362};
    assign _e_26539 = {_e_2365};
    assign _e_26537 = _e_26538 & _e_26539;
    assign _e_26536 = _e_26537;
    (* src = "src/core/link.spade:32,56" *)
    
    \ferisc::core::link::link_room  \link_room_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_2368));
    assign _e_26548 = {_e_26536};
    assign _e_26549 = {_e_2368};
    assign _e_26547 = _e_26548 & _e_26549;
    assign _e_2360 = _e_26547;
    (* src = "src/core/link.spade:32,76" *)
    
    \ferisc::core::link::link_room  \link_room_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_2371));
    assign _e_26558 = {_e_2360};
    assign _e_26559 = {_e_2371};
    assign _e_26557 = _e_26558 & _e_26559;
    assign \room  = _e_26557;
    assign _e_26568 = {\turn };
    assign _e_26569 = {\linked };
    assign _e_26567 = _e_26568 & _e_26569;
    assign _e_2379 = _e_26567;
    assign _e_2383 = \rx [1];
    assign _e_26578 = {_e_2383};
    assign _e_26577 = ~_e_26578;
    assign _e_2382 = _e_26577;
    assign _e_26586 = {_e_2379};
    assign _e_26587 = {_e_2382};
    assign _e_26585 = _e_26586 & _e_26587;
    assign _e_26584 = _e_26585;
    assign _e_26596 = {_e_26584};
    assign _e_26597 = {\room };
    assign _e_26595 = _e_26596 & _e_26597;
    assign _e_2377 = _e_26595;
    assign _e_2375 = {\linked , _e_2377};
    assign output__ = _e_2375;
endmodule


module \ferisc::core::link::tx_link_take  (
        input[397:0] s_i,
        input[1:0] l0_i,
        input[1:0] l1_i,
        input[1:0] l2_i,
        input[1:0] l3_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link::tx_link_take )
    logic[397:0] \s ;
    assign \s  = s_i;
    logic[1:0] \l0 ;
    assign \l0  = l0_i;
    logic[1:0] \l1 ;
    assign \l1  = l1_i;
    logic[1:0] \l2 ;
    assign \l2  = l2_i;
    logic[1:0] \l3 ;
    assign \l3  = l3_i;
    (* src = "src/core/link.spade:38,5" *)
    logic _e_2388;
    (* src = "src/core/link.spade:38,24" *)
    logic[1:0] \_ ;
    localparam[1:0] _e_6994 = 0;
    logic _e_6993;
    (* src = "src/core/link.spade:38,40" *)
    logic _e_2394;
    localparam[1:0] _e_6996 = 1;
    logic _e_6995;
    (* src = "src/core/link.spade:38,54" *)
    logic _e_2397;
    localparam[1:0] _e_6998 = 2;
    logic _e_6997;
    (* src = "src/core/link.spade:38,68" *)
    logic _e_2400;
    localparam[0:0] _e_6999 = 1;
    (* src = "src/core/link.spade:38,82" *)
    logic _e_2403;
    (* src = "src/core/link.spade:38,18" *)
    logic _e_2390;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26606;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26607;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26605;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2387;
    assign _e_2388 = \s [2];
    assign \_  = \s [1:0];
    assign _e_6993 = \_  == _e_6994;
    assign _e_2394 = \l0 [0];
    assign _e_6995 = \_  == _e_6996;
    assign _e_2397 = \l1 [0];
    assign _e_6997 = \_  == _e_6998;
    assign _e_2400 = \l2 [0];
    assign _e_2403 = \l3 [0];
    always_comb begin
        priority casez ({_e_6993, _e_6995, _e_6997, _e_6999})
            4'b1???: _e_2390 = _e_2394;
            4'b01??: _e_2390 = _e_2397;
            4'b001?: _e_2390 = _e_2400;
            4'b0001: _e_2390 = _e_2403;
            4'b?: _e_2390 = 1'dx;
        endcase
    end
    assign _e_26606 = {_e_2388};
    assign _e_26607 = {_e_2390};
    assign _e_26605 = _e_26606 & _e_26607;
    assign _e_2387 = _e_26605;
    assign output__ = _e_2387;
endmodule


module \ferisc::core::link::rx_pop  (
        input[1:0] l_i,
        input host_pop_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link::rx_pop )
    logic[1:0] \l ;
    assign \l  = l_i;
    logic \host_pop ;
    assign \host_pop  = host_pop_i;
    (* src = "src/core/link.spade:42,8" *)
    logic _e_2407;
    (* src = "src/core/link.spade:42,19" *)
    logic _e_2410;
    (* src = "src/core/link.spade:42,5" *)
    logic _e_2406;
    assign _e_2407 = \l [1];
    assign _e_2410 = \l [0];
    assign _e_2406 = _e_2407 ? _e_2410 : \host_pop ;
    assign output__ = _e_2406;
endmodule


module \ferisc::core::ferisc_core  (
        input clk_i,
        input rst_i,
        input[15:0] in_vec_i,
        input host_sck_i,
        input host_csn_i,
        input[3:0] host_din_i,
        output[36:0] output__
    );
    `COCOTB_CODE( ferisc::core::ferisc_core )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic[15:0] \in_vec ;
    assign \in_vec  = in_vec_i;
    logic \host_sck ;
    assign \host_sck  = host_sck_i;
    logic \host_csn ;
    assign \host_csn  = host_csn_i;
    logic[3:0] \host_din ;
    assign \host_din  = host_din_i;
    (* src = "src/core/main.spade:52,17" *)
    logic[39:0] \write ;
    (* src = "src/core/main.spade:53,33" *)
    logic[38:0] _e_2422;
    (* src = "src/core/main.spade:53,38" *)
    logic[6:0] \a ;
    (* src = "src/core/main.spade:53,38" *)
    logic[31:0] \_ ;
    logic _e_7001;
    localparam[0:0] _e_7003 = 1;
    localparam[0:0] _e_7004 = 1;
    logic _e_7005;
    logic _e_7006;
    (* src = "src/core/main.spade:53,49" *)
    logic[7:0] _e_2424;
    logic _e_7008;
    (* src = "src/core/main.spade:53,66" *)
    logic[7:0] _e_2427;
    (* src = "src/core/main.spade:53,19" *)
    logic[7:0] \wr_addr ;
    (* src = "src/core/main.spade:54,33" *)
    logic[38:0] _e_2433;
    (* src = "src/core/main.spade:54,38" *)
    logic[6:0] __n1;
    (* src = "src/core/main.spade:54,38" *)
    logic[31:0] \d ;
    logic _e_7010;
    localparam[0:0] _e_7012 = 1;
    localparam[0:0] _e_7013 = 1;
    logic _e_7014;
    logic _e_7015;
    logic _e_7017;
    localparam[31:0] _e_2437 = 32'd0;
    (* src = "src/core/main.spade:54,19" *)
    logic[31:0] \wr_data ;
    localparam[31:0] _e_2442 = 32'd0;
    (* src = "src/core/main.spade:58,28" *)
    logic[6:0] _e_2447;
    (* src = "src/core/main.spade:58,23" *)
    logic[7:0] _e_2446;
    (* src = "src/core/main.spade:58,12" *)
    logic _e_2444;
    localparam[31:0] _e_2451 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26617;
    logic[31:0] _e_2449;
    (* src = "src/core/main.spade:58,9" *)
    logic[31:0] _e_2443;
    (* src = "src/core/main.spade:57,14" *)
    reg[31:0] \host_cfg ;
    localparam[31:0] _e_2456 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \quad ;
    (* src = "src/core/main.spade:60,44" *)
    logic[7:0] _e_2461;
    (* src = "src/core/main.spade:61,28" *)
    logic[6:0] _e_2466;
    (* src = "src/core/main.spade:61,23" *)
    logic[7:0] _e_2465;
    (* src = "src/core/main.spade:61,12" *)
    logic _e_2463;
    (* src = "src/core/main.spade:61,48" *)
    logic[7:0] _e_2468;
    (* src = "src/core/main.spade:61,9" *)
    logic[7:0] _e_2462;
    (* src = "src/core/main.spade:60,14" *)
    reg[7:0] \imem_page ;
    (* src = "src/core/main.spade:64,39" *)
    logic[7:0] _e_2474;
    (* src = "src/core/main.spade:64,18" *)
    logic[15:0] \access ;
    (* src = "src/core/main.spade:65,31" *)
    logic[15:0] \host_data ;
    localparam[1:0] _e_2483 = 0;
    (* src = "src/core/main.spade:66,16" *)
    logic \use0 ;
    localparam[1:0] _e_2487 = 1;
    (* src = "src/core/main.spade:67,16" *)
    logic \use1 ;
    localparam[1:0] _e_2491 = 2;
    (* src = "src/core/main.spade:68,16" *)
    logic \use2 ;
    localparam[1:0] _e_2495 = 3;
    (* src = "src/core/main.spade:69,16" *)
    logic \use3 ;
    (* src = "src/core/main.spade:70,29" *)
    logic _e_2500;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26626;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26627;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26625;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2499;
    (* src = "src/core/main.spade:70,61" *)
    logic[7:0] _e_2506;
    (* src = "src/core/main.spade:70,82" *)
    logic[134:0] _e_2510;
    (* src = "src/core/main.spade:70,82" *)
    logic[7:0] _e_2509;
    (* src = "src/core/main.spade:70,51" *)
    logic[7:0] _e_2503;
    (* src = "src/core/main.spade:70,14" *)
    logic[15:0] \q0 ;
    (* src = "src/core/main.spade:71,29" *)
    logic _e_2517;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26636;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26637;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26635;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26634;
    (* src = "src/core/main.spade:71,61" *)
    logic[7:0] _e_2523;
    (* src = "src/core/main.spade:71,82" *)
    logic[134:0] _e_2527;
    (* src = "src/core/main.spade:71,82" *)
    logic[7:0] _e_2526;
    (* src = "src/core/main.spade:71,51" *)
    logic[7:0] _e_2520;
    (* src = "src/core/main.spade:71,14" *)
    logic[15:0] \q1 ;
    (* src = "src/core/main.spade:72,29" *)
    logic _e_2534;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26646;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26647;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26645;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2533;
    (* src = "src/core/main.spade:72,61" *)
    logic[7:0] _e_2540;
    (* src = "src/core/main.spade:72,82" *)
    logic[134:0] _e_2544;
    (* src = "src/core/main.spade:72,82" *)
    logic[7:0] _e_2543;
    (* src = "src/core/main.spade:72,51" *)
    logic[7:0] _e_2537;
    (* src = "src/core/main.spade:72,14" *)
    logic[15:0] \q2 ;
    (* src = "src/core/main.spade:73,29" *)
    logic _e_2551;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26656;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26657;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26655;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26654;
    (* src = "src/core/main.spade:73,61" *)
    logic[7:0] _e_2557;
    (* src = "src/core/main.spade:73,82" *)
    logic[134:0] _e_2561;
    (* src = "src/core/main.spade:73,82" *)
    logic[7:0] _e_2560;
    (* src = "src/core/main.spade:73,51" *)
    logic[7:0] _e_2554;
    (* src = "src/core/main.spade:73,14" *)
    logic[15:0] \q3 ;
    localparam[0:0] _e_2568 = 1;
    (* src = "src/core/main.spade:75,14" *)
    reg \hold0 ;
    localparam[0:0] _e_2573 = 1;
    (* src = "src/core/main.spade:76,14" *)
    reg \hold1 ;
    localparam[0:0] _e_2578 = 1;
    (* src = "src/core/main.spade:77,14" *)
    reg \hold2 ;
    localparam[0:0] _e_2583 = 1;
    (* src = "src/core/main.spade:78,14" *)
    reg \hold3 ;
    (* src = "src/core/main.spade:79,35" *)
    logic _e_2588;
    (* src = "src/core/main.spade:79,49" *)
    logic[1:0] _e_2591;
    (* src = "src/core/main.spade:79,32" *)
    logic[1:0] _e_2587;
    (* src = "src/core/main.spade:79,14" *)
    reg[1:0] __n2;
    localparam[1:0] _e_7019 = 0;
    logic _e_7018;
    localparam[1:0] _e_7021 = 1;
    logic _e_7020;
    localparam[1:0] _e_7023 = 2;
    logic _e_7022;
    localparam[0:0] _e_7024 = 1;
    (* src = "src/core/main.spade:80,34" *)
    logic[15:0] \imem_rd_data ;
    localparam[31:0] _e_2609 = 32'd0;
    localparam[31:0] _e_2612 = 32'd1;
    (* src = "src/core/main.spade:83,48" *)
    logic[31:0] _e_2610;
    (* src = "src/core/main.spade:83,14" *)
    reg[31:0] \time ;
    (* src = "src/core/main.spade:85,38" *)
    logic[6:0] _e_2616;
    (* src = "src/core/main.spade:85,33" *)
    logic[7:0] _e_2615;
    (* src = "src/core/main.spade:85,22" *)
    logic \ctrl_write ;
    localparam[31:0] _e_2624 = 32'd4;
    (* src = "src/core/main.spade:86,50" *)
    logic[31:0] _e_2622;
    (* src = "src/core/main.spade:86,44" *)
    logic[3:0] _e_2621;
    localparam[3:0] _e_2626 = 0;
    (* src = "src/core/main.spade:86,28" *)
    logic[3:0] \restart ;
    localparam[3:0] _e_2631 = 0;
    (* src = "src/core/main.spade:88,25" *)
    logic[3:0] _e_2635;
    (* src = "src/core/main.spade:88,9" *)
    logic[3:0] _e_2632;
    (* src = "src/core/main.spade:87,14" *)
    reg[3:0] \enable ;
    (* src = "src/core/main.spade:92,34" *)
    logic[7:0] _e_2642;
    (* src = "src/core/main.spade:92,48" *)
    logic[7:0] _e_2644;
    (* src = "src/core/main.spade:92,18" *)
    logic[7:0] \popped ;
    localparam[1:0] _e_2650 = 0;
    localparam[1:0] _e_2654 = 1;
    (* src = "src/core/main.spade:95,57" *)
    logic[2:0] _e_2652;
    (* src = "src/core/main.spade:95,51" *)
    logic[1:0] _e_2651;
    (* src = "src/core/main.spade:95,14" *)
    reg[1:0] __n3;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[38:0] __n4;
    logic _e_26669;
    localparam[0:0] _e_26670 = 1;
    logic _e_26671;
    localparam[0:0] _e_26666 = 1;
    logic _e_26672;
    localparam[0:0] _e_26668 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26664;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26680;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26679;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \link_free ;
    localparam[1:0] _e_2660 = 0;
    localparam[1:0] _e_2665 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2663;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26690;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26691;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26689;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2661;
    (* src = "src/core/main.spade:97,58" *)
    logic[33:0] _e_2666;
    (* src = "src/core/main.spade:97,14" *)
    logic[1:0] \l0 ;
    localparam[1:0] _e_2674 = 1;
    localparam[1:0] _e_2679 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2677;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26702;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26703;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26701;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2675;
    (* src = "src/core/main.spade:98,58" *)
    logic[33:0] _e_2680;
    (* src = "src/core/main.spade:98,14" *)
    logic[1:0] \l1 ;
    localparam[1:0] _e_2688 = 2;
    localparam[1:0] _e_2693 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26710;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26714;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26715;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26713;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26712;
    (* src = "src/core/main.spade:99,58" *)
    logic[33:0] _e_2694;
    (* src = "src/core/main.spade:99,14" *)
    logic[1:0] \l2 ;
    localparam[1:0] _e_2702 = 3;
    localparam[1:0] _e_2707 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2705;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26726;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26727;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26725;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26724;
    (* src = "src/core/main.spade:100,58" *)
    logic[33:0] _e_2708;
    (* src = "src/core/main.spade:100,14" *)
    logic[1:0] \l3 ;
    localparam[1:0] _e_7026 = 0;
    logic _e_7025;
    (* src = "src/core/main.spade:101,44" *)
    logic[33:0] _e_2719;
    (* src = "src/core/main.spade:101,44" *)
    logic[31:0] _e_2718;
    localparam[1:0] _e_7028 = 1;
    logic _e_7027;
    (* src = "src/core/main.spade:101,61" *)
    logic[33:0] _e_2723;
    (* src = "src/core/main.spade:101,61" *)
    logic[31:0] _e_2722;
    localparam[1:0] _e_7030 = 2;
    logic _e_7029;
    (* src = "src/core/main.spade:101,78" *)
    logic[33:0] _e_2727;
    (* src = "src/core/main.spade:101,78" *)
    logic[31:0] _e_2726;
    localparam[0:0] _e_7031 = 1;
    (* src = "src/core/main.spade:101,95" *)
    logic[33:0] _e_2731;
    (* src = "src/core/main.spade:101,95" *)
    logic[31:0] _e_2730;
    (* src = "src/core/main.spade:101,21" *)
    logic[31:0] \link_word ;
    (* src = "src/core/main.spade:102,29" *)
    logic[38:0] _e_2738;
    (* src = "src/core/main.spade:102,34" *)
    logic[6:0] __n5;
    (* src = "src/core/main.spade:102,34" *)
    logic[31:0] d_n1;
    logic _e_7033;
    localparam[0:0] _e_7035 = 1;
    localparam[0:0] _e_7036 = 1;
    logic _e_7037;
    logic _e_7038;
    logic _e_7040;
    (* src = "src/core/main.spade:102,15" *)
    logic[31:0] \bus ;
    localparam[3:0] _e_2746 = 8;
    localparam[1:0] _e_2748 = 0;
    (* src = "src/core/main.spade:104,92" *)
    logic[6:0] _e_2756;
    (* src = "src/core/main.spade:104,87" *)
    logic[7:0] _e_2755;
    (* src = "src/core/main.spade:104,77" *)
    logic _e_2753;
    (* src = "src/core/main.spade:104,66" *)
    logic _e_2751;
    (* src = "src/core/main.spade:105,9" *)
    logic _e_2757;
    localparam[31:0] _e_2765 = 32'd0;
    (* src = "src/core/main.spade:106,9" *)
    logic _e_2763;
    localparam[31:0] _e_2768 = 32'd0;
    (* src = "src/core/main.spade:106,29" *)
    logic _e_2766;
    (* src = "src/core/main.spade:106,80" *)
    logic[6:0] _e_2774;
    (* src = "src/core/main.spade:104,14" *)
    logic[397:0] \s0 ;
    localparam[3:0] _e_2779 = 8;
    localparam[1:0] _e_2781 = 1;
    (* src = "src/core/main.spade:107,92" *)
    logic[6:0] _e_2790;
    localparam[6:0] _e_2791 = 1;
    (* src = "src/core/main.spade:107,92" *)
    logic[6:0] _e_2789;
    (* src = "src/core/main.spade:107,87" *)
    logic[7:0] _e_2788;
    (* src = "src/core/main.spade:107,77" *)
    logic _e_2786;
    (* src = "src/core/main.spade:107,66" *)
    logic _e_2784;
    (* src = "src/core/main.spade:108,9" *)
    logic _e_2792;
    localparam[31:0] _e_2800 = 32'd1;
    (* src = "src/core/main.spade:109,9" *)
    logic _e_2798;
    localparam[31:0] _e_2803 = 32'd1;
    (* src = "src/core/main.spade:109,29" *)
    logic _e_2801;
    (* src = "src/core/main.spade:109,80" *)
    logic[6:0] _e_2809;
    (* src = "src/core/main.spade:107,14" *)
    logic[397:0] \s1 ;
    localparam[3:0] _e_2814 = 8;
    localparam[1:0] _e_2816 = 2;
    (* src = "src/core/main.spade:110,92" *)
    logic[6:0] _e_2825;
    localparam[6:0] _e_2826 = 2;
    (* src = "src/core/main.spade:110,92" *)
    logic[6:0] _e_2824;
    (* src = "src/core/main.spade:110,87" *)
    logic[7:0] _e_2823;
    (* src = "src/core/main.spade:110,77" *)
    logic _e_2821;
    (* src = "src/core/main.spade:110,66" *)
    logic _e_2819;
    (* src = "src/core/main.spade:111,9" *)
    logic _e_2827;
    localparam[31:0] _e_2835 = 32'd2;
    (* src = "src/core/main.spade:112,9" *)
    logic _e_2833;
    localparam[31:0] _e_2838 = 32'd2;
    (* src = "src/core/main.spade:112,29" *)
    logic _e_2836;
    (* src = "src/core/main.spade:112,80" *)
    logic[6:0] _e_2844;
    (* src = "src/core/main.spade:110,14" *)
    logic[397:0] \s2 ;
    localparam[3:0] _e_2849 = 8;
    localparam[1:0] _e_2851 = 3;
    (* src = "src/core/main.spade:113,92" *)
    logic[6:0] _e_2860;
    localparam[6:0] _e_2861 = 3;
    (* src = "src/core/main.spade:113,92" *)
    logic[6:0] _e_2859;
    (* src = "src/core/main.spade:113,87" *)
    logic[7:0] _e_2858;
    (* src = "src/core/main.spade:113,77" *)
    logic _e_2856;
    (* src = "src/core/main.spade:113,66" *)
    logic _e_2854;
    (* src = "src/core/main.spade:114,9" *)
    logic _e_2862;
    localparam[31:0] _e_2870 = 32'd3;
    (* src = "src/core/main.spade:115,9" *)
    logic _e_2868;
    localparam[31:0] _e_2873 = 32'd3;
    (* src = "src/core/main.spade:115,29" *)
    logic _e_2871;
    (* src = "src/core/main.spade:115,80" *)
    logic[6:0] _e_2879;
    (* src = "src/core/main.spade:113,14" *)
    logic[397:0] \s3 ;
    (* src = "src/core/main.spade:118,48" *)
    logic[6:0] _e_2886;
    (* src = "src/core/main.spade:118,43" *)
    logic[7:0] _e_2885;
    (* src = "src/core/main.spade:118,32" *)
    logic _e_2883;
    (* src = "src/core/main.spade:118,62" *)
    logic[7:0] _e_2888;
    localparam[7:0] _e_2891 = 0;
    (* src = "src/core/main.spade:118,29" *)
    logic[7:0] \host_clr ;
    (* src = "src/core/main.spade:119,48" *)
    logic[6:0] _e_2897;
    (* src = "src/core/main.spade:119,43" *)
    logic[7:0] _e_2896;
    (* src = "src/core/main.spade:119,32" *)
    logic _e_2894;
    (* src = "src/core/main.spade:119,68" *)
    logic[7:0] _e_2899;
    localparam[7:0] _e_2902 = 0;
    (* src = "src/core/main.spade:119,29" *)
    logic[7:0] \host_set ;
    (* src = "src/core/main.spade:120,19" *)
    logic[134:0] _e_2910;
    (* src = "src/core/main.spade:120,19" *)
    logic[7:0] _e_2909;
    (* src = "src/core/main.spade:120,35" *)
    logic[134:0] _e_2913;
    (* src = "src/core/main.spade:120,35" *)
    logic[7:0] _e_2912;
    logic[7:0] lhs_n1;
    logic[7:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26737;
    logic[7:0] _e_2908;
    (* src = "src/core/main.spade:120,51" *)
    logic[134:0] _e_2916;
    (* src = "src/core/main.spade:120,51" *)
    logic[7:0] _e_2915;
    logic[7:0] lhs_n2;
    logic[7:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26745;
    logic[7:0] _e_2907;
    (* src = "src/core/main.spade:120,67" *)
    logic[134:0] _e_2919;
    (* src = "src/core/main.spade:120,67" *)
    logic[7:0] _e_2918;
    logic[7:0] lhs_n3;
    logic[7:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26753;
    logic[7:0] _e_26752;
    logic[7:0] lhs_n4;
    logic[7:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26761;
    logic[7:0] _e_26760;
    (* src = "src/core/main.spade:120,94" *)
    logic[7:0] _e_2922;
    logic[7:0] lhs_n5;
    logic[7:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26769;
    logic[7:0] \irq_set ;
    (* src = "src/core/main.spade:121,19" *)
    logic[134:0] _e_2933;
    (* src = "src/core/main.spade:121,19" *)
    logic[7:0] _e_2932;
    (* src = "src/core/main.spade:121,35" *)
    logic[134:0] _e_2936;
    (* src = "src/core/main.spade:121,35" *)
    logic[7:0] _e_2935;
    logic[7:0] lhs_n6;
    logic[7:0] rhs_n6;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26777;
    logic[7:0] _e_26776;
    (* src = "src/core/main.spade:121,51" *)
    logic[134:0] _e_2939;
    (* src = "src/core/main.spade:121,51" *)
    logic[7:0] _e_2938;
    logic[7:0] lhs_n7;
    logic[7:0] rhs_n7;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26785;
    logic[7:0] _e_2930;
    (* src = "src/core/main.spade:121,67" *)
    logic[134:0] _e_2942;
    (* src = "src/core/main.spade:121,67" *)
    logic[7:0] _e_2941;
    logic[7:0] lhs_n8;
    logic[7:0] rhs_n8;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26793;
    logic[7:0] _e_2929;
    logic[7:0] lhs_n9;
    logic[7:0] rhs_n9;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26801;
    logic[7:0] \irq_clr ;
    localparam[7:0] _e_2949 = 0;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[7:0] _e_26808;
    logic[7:0] _e_2953;
    logic[7:0] lhs_n10;
    logic[7:0] rhs_n10;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_26815;
    logic[7:0] _e_2951;
    logic[7:0] lhs_n11;
    logic[7:0] rhs_n11;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26823;
    logic[7:0] _e_26822;
    (* src = "src/core/main.spade:122,14" *)
    reg[7:0] \irq ;
    localparam[15:0] _e_2959 = 0;
    (* src = "src/core/main.spade:125,66" *)
    logic[31:0] _e_2962;
    (* src = "src/core/main.spade:125,51" *)
    logic[15:0] _e_2960;
    (* src = "src/core/main.spade:125,14" *)
    reg[15:0] \pad_out ;
    localparam[15:0] _e_2970 = 0;
    (* src = "src/core/main.spade:126,66" *)
    logic[31:0] _e_2973;
    (* src = "src/core/main.spade:126,51" *)
    logic[15:0] _e_2971;
    (* src = "src/core/main.spade:126,14" *)
    reg[15:0] \pad_dir ;
    (* src = "src/core/main.spade:129,13" *)
    logic[6:0] a_n1;
    localparam[0:0] _e_2984 = 0;
    (* src = "src/core/main.spade:130,54" *)
    logic _e_2986;
    (* src = "src/core/main.spade:130,66" *)
    logic _e_2989;
    (* src = "src/core/main.spade:130,51" *)
    logic _e_2985;
    (* src = "src/core/main.spade:130,14" *)
    reg \read_empty ;
    (* src = "src/core/main.spade:133,38" *)
    logic[7:0] _e_3000;
    (* src = "src/core/main.spade:133,62" *)
    logic[7:0] _e_3003;
    (* src = "src/core/main.spade:133,22" *)
    logic[7:0] \under_read ;
    (* src = "src/core/main.spade:134,41" *)
    logic[6:0] _e_3009;
    (* src = "src/core/main.spade:134,36" *)
    logic[7:0] _e_3008;
    (* src = "src/core/main.spade:134,25" *)
    logic _e_3006;
    localparam[31:0] _e_3013 = 32'd0;
    (* src = "src/core/main.spade:134,22" *)
    logic[31:0] \fdebug_clr ;
    localparam[31:0] _e_3018 = 32'd0;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_26830;
    logic[31:0] _e_3022;
    logic[31:0] lhs_n12;
    logic[31:0] rhs_n12;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26837;
    logic[31:0] _e_26836;
    (* src = "src/core/main.spade:135,75" *)
    logic[31:0] _e_3024;
    logic[31:0] lhs_n13;
    logic[31:0] rhs_n13;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26845;
    logic[31:0] _e_26844;
    (* src = "src/core/main.spade:135,14" *)
    reg[31:0] \fdebug ;
    (* src = "src/core/main.spade:136,17" *)
    logic[31:0] \fstat ;
    (* src = "src/core/main.spade:137,22" *)
    logic _e_3038;
    logic[31:0] _e_3041;
    (* src = "src/core/main.spade:139,20" *)
    logic[6:0] _e_3046;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3044;
    logic[31:0] _e_3048;
    (* src = "src/core/main.spade:141,20" *)
    logic[6:0] _e_3053;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3051;
    (* src = "src/core/main.spade:143,20" *)
    logic[6:0] _e_3059;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26854;
    logic[31:0] _e_3061;
    (* src = "src/core/main.spade:145,20" *)
    logic[6:0] _e_3066;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3064;
    (* src = "src/core/main.spade:146,14" *)
    logic[31:0] _e_3069;
    logic[31:0] _e_3068;
    (* src = "src/core/main.spade:147,20" *)
    logic[6:0] _e_3075;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26858;
    logic[31:0] _e_3077;
    (* src = "src/core/main.spade:149,20" *)
    logic[6:0] _e_3082;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3080;
    (* src = "src/core/main.spade:150,9" *)
    logic[31:0] _e_3084;
    (* src = "src/core/main.spade:151,20" *)
    logic[6:0] _e_3088;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3086;
    (* src = "src/core/main.spade:153,20" *)
    logic[6:0] _e_3094;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3092;
    logic[31:0] _e_3096;
    (* src = "src/core/main.spade:155,20" *)
    logic[6:0] _e_3101;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3099;
    (* src = "src/core/main.spade:157,20" *)
    logic[6:0] _e_3107;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26868;
    (* src = "src/core/main.spade:161,9" *)
    logic[31:0] _e_3114;
    (* src = "src/core/main.spade:161,17" *)
    logic[31:0] _e_3116;
    logic[31:0] lhs_n14;
    logic[31:0] rhs_n14;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26873;
    logic[31:0] _e_26872;
    (* src = "src/core/main.spade:161,25" *)
    logic[31:0] _e_3118;
    logic[31:0] lhs_n15;
    logic[31:0] rhs_n15;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26881;
    logic[31:0] _e_26880;
    (* src = "src/core/main.spade:161,33" *)
    logic[31:0] _e_3120;
    logic[31:0] lhs_n16;
    logic[31:0] rhs_n16;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26889;
    logic[31:0] _e_3111;
    (* src = "src/core/main.spade:157,12" *)
    logic[31:0] _e_3104;
    (* src = "src/core/main.spade:155,12" *)
    logic[31:0] _e_3098;
    (* src = "src/core/main.spade:153,12" *)
    logic[31:0] _e_3091;
    (* src = "src/core/main.spade:151,12" *)
    logic[31:0] _e_3085;
    (* src = "src/core/main.spade:149,12" *)
    logic[31:0] _e_3079;
    (* src = "src/core/main.spade:147,12" *)
    logic[31:0] _e_3072;
    (* src = "src/core/main.spade:145,12" *)
    logic[31:0] _e_3063;
    (* src = "src/core/main.spade:143,12" *)
    logic[31:0] _e_3056;
    (* src = "src/core/main.spade:141,12" *)
    logic[31:0] _e_3050;
    (* src = "src/core/main.spade:139,12" *)
    logic[31:0] _e_3043;
    (* src = "src/core/main.spade:137,19" *)
    logic[31:0] \rd_data ;
    (* src = "src/core/main.spade:164,16" *)
    logic[67:0] \host ;
    (* src = "src/core/main.spade:166,45" *)
    logic[3:0] _e_3135;
    (* src = "src/core/main.spade:166,5" *)
    logic[36:0] _e_3132;
    logic[1:0] \link_turn ;
    logic[1:0] \rd_sel ;
    assign \write  = \host [60:21];
    assign _e_2422 = \write [38:0];
    assign \a  = _e_2422[38:32];
    assign \_  = _e_2422[31:0];
    assign _e_7001 = \write [39] == 1'd1;
    assign _e_7005 = _e_7003 && _e_7004;
    assign _e_7006 = _e_7001 && _e_7005;
    assign _e_2424 = {1'd1, \a };
    assign _e_7008 = \write [39] == 1'd0;
    assign _e_2427 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_7006, _e_7008})
            2'b1?: \wr_addr  = _e_2424;
            2'b01: \wr_addr  = _e_2427;
            2'b?: \wr_addr  = 8'dx;
        endcase
    end
    assign _e_2433 = \write [38:0];
    assign __n1 = _e_2433[38:32];
    assign \d  = _e_2433[31:0];
    assign _e_7010 = \write [39] == 1'd1;
    assign _e_7014 = _e_7012 && _e_7013;
    assign _e_7015 = _e_7010 && _e_7014;
    assign _e_7017 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_7015, _e_7017})
            2'b1?: \wr_data  = \d ;
            2'b01: \wr_data  = _e_2437;
            2'b?: \wr_data  = 32'dx;
        endcase
    end
    (* src = "src/core/main.spade:58,28" *)
    
    \ferisc::core::regmap::addr_host_cfg  \addr_host_cfg_0 (.output__(_e_2447));
    assign _e_2446 = {1'd1, _e_2447};
    (* src = "src/core/main.spade:58,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_2446), .output__(_e_2444));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_2451;
    assign _e_26617 = \lhs  & \rhs ;
    assign _e_2449 = _e_26617;
    assign _e_2443 = _e_2444 ? _e_2449 : \host_cfg ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \host_cfg  <= _e_2442;
        end
        else begin
            \host_cfg  <= _e_2443;
        end
    end
    assign \quad  = \host_cfg  == _e_2456;
    (* src = "src/core/main.spade:60,44" *)
    
    \ferisc::core::regmap::reset_imem_page  \reset_imem_page_0 (.output__(_e_2461));
    (* src = "src/core/main.spade:61,28" *)
    
    \ferisc::core::regmap::addr_imem_page  \addr_imem_page_0 (.output__(_e_2466));
    assign _e_2465 = {1'd1, _e_2466};
    (* src = "src/core/main.spade:61,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_2465), .output__(_e_2463));
    assign _e_2468 = \wr_data [7:0];
    assign _e_2462 = _e_2463 ? _e_2468 : \imem_page ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \imem_page  <= _e_2461;
        end
        else begin
            \imem_page  <= _e_2462;
        end
    end
    assign _e_2474 = \host [20:13];
    (* src = "src/core/main.spade:64,18" *)
    
    \ferisc::core::imem_port::imem_access  \imem_access_0 (.wr_addr_i(\wr_addr ), .read_req_i(_e_2474), .imem_page_i(\imem_page ), .output__(\access ));
    assign \host_data  = \wr_data [15:0];
    (* src = "src/core/main.spade:66,16" *)
    
    \ferisc::core::imem_port::takes_port  \takes_port_0 (.access_i(\access ), .n_i(_e_2483), .output__(\use0 ));
    (* src = "src/core/main.spade:67,16" *)
    
    \ferisc::core::imem_port::takes_port  \takes_port_1 (.access_i(\access ), .n_i(_e_2487), .output__(\use1 ));
    (* src = "src/core/main.spade:68,16" *)
    
    \ferisc::core::imem_port::takes_port  \takes_port_2 (.access_i(\access ), .n_i(_e_2491), .output__(\use2 ));
    (* src = "src/core/main.spade:69,16" *)
    
    \ferisc::core::imem_port::takes_port  \takes_port_3 (.access_i(\access ), .n_i(_e_2495), .output__(\use3 ));
    assign _e_2500 = \access [15];
    assign _e_26626 = {_e_2500};
    assign _e_26627 = {\use0 };
    assign _e_26625 = _e_26626 & _e_26627;
    assign _e_2499 = _e_26625;
    assign _e_2506 = \access [13:6];
    assign _e_2510 = \s0 [397:263];
    assign _e_2509 = _e_2510[125:118];
    assign _e_2503 = \use0  ? _e_2506 : _e_2509;
    (* src = "src/core/main.spade:70,14" *)
    
    \ferisc::ram::imem  \imem_0 (.clk_i(\clk ), .we_i(_e_2499), .addr_i(_e_2503), .data_i(\host_data ), .output__(\q0 ));
    assign _e_2517 = \access [15];
    assign _e_26636 = {_e_2517};
    assign _e_26637 = {\use1 };
    assign _e_26635 = _e_26636 & _e_26637;
    assign _e_26634 = _e_26635;
    assign _e_2523 = \access [13:6];
    assign _e_2527 = \s1 [397:263];
    assign _e_2526 = _e_2527[125:118];
    assign _e_2520 = \use1  ? _e_2523 : _e_2526;
    (* src = "src/core/main.spade:71,14" *)
    
    \ferisc::ram::imem  \imem_1 (.clk_i(\clk ), .we_i(_e_26634), .addr_i(_e_2520), .data_i(\host_data ), .output__(\q1 ));
    assign _e_2534 = \access [15];
    assign _e_26646 = {_e_2534};
    assign _e_26647 = {\use2 };
    assign _e_26645 = _e_26646 & _e_26647;
    assign _e_2533 = _e_26645;
    assign _e_2540 = \access [13:6];
    assign _e_2544 = \s2 [397:263];
    assign _e_2543 = _e_2544[125:118];
    assign _e_2537 = \use2  ? _e_2540 : _e_2543;
    (* src = "src/core/main.spade:72,14" *)
    
    \ferisc::ram::imem  \imem_2 (.clk_i(\clk ), .we_i(_e_2533), .addr_i(_e_2537), .data_i(\host_data ), .output__(\q2 ));
    assign _e_2551 = \access [15];
    assign _e_26656 = {_e_2551};
    assign _e_26657 = {\use3 };
    assign _e_26655 = _e_26656 & _e_26657;
    assign _e_26654 = _e_26655;
    assign _e_2557 = \access [13:6];
    assign _e_2561 = \s3 [397:263];
    assign _e_2560 = _e_2561[125:118];
    assign _e_2554 = \use3  ? _e_2557 : _e_2560;
    (* src = "src/core/main.spade:73,14" *)
    
    \ferisc::ram::imem  \imem_3 (.clk_i(\clk ), .we_i(_e_26654), .addr_i(_e_2554), .data_i(\host_data ), .output__(\q3 ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold0  <= _e_2568;
        end
        else begin
            \hold0  <= \use0 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold1  <= _e_2573;
        end
        else begin
            \hold1  <= \use1 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold2  <= _e_2578;
        end
        else begin
            \hold2  <= \use2 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold3  <= _e_2583;
        end
        else begin
            \hold3  <= \use3 ;
        end
    end
    assign _e_2588 = \access [14];
    assign _e_2591 = \access [1:0];
    assign _e_2587 = _e_2588 ? _e_2591 : __n2;
    always @(posedge \clk ) begin
        __n2 <= _e_2587;
    end
    assign _e_7018 = __n2 == _e_7019;
    assign _e_7020 = __n2 == _e_7021;
    assign _e_7022 = __n2 == _e_7023;
    always_comb begin
        priority casez ({_e_7018, _e_7020, _e_7022, _e_7024})
            4'b1???: \imem_rd_data  = \q0 ;
            4'b01??: \imem_rd_data  = \q1 ;
            4'b001?: \imem_rd_data  = \q2 ;
            4'b0001: \imem_rd_data  = \q3 ;
            4'b?: \imem_rd_data  = 16'dx;
        endcase
    end
    (* src = "src/core/main.spade:83,48" *)
    
    \core::ops::impl#79::wrapping_add[2591]  \wrapping_add_0 (.self_i(\time ), .rhs_i(_e_2612), .output__(_e_2610));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \time  <= _e_2609;
        end
        else begin
            \time  <= _e_2610;
        end
    end
    (* src = "src/core/main.spade:85,38" *)
    
    \ferisc::core::regmap::addr_ctrl  \addr_ctrl_0 (.output__(_e_2616));
    assign _e_2615 = {1'd1, _e_2616};
    (* src = "src/core/main.spade:85,22" *)
    
    \std::option::impl#42::eq[2590]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_2615), .output__(\ctrl_write ));
    assign _e_2622 = \wr_data  >> _e_2624;
    assign _e_2621 = _e_2622[3:0];
    assign \restart  = \ctrl_write  ? _e_2621 : _e_2626;
    assign _e_2635 = \wr_data [3:0];
    assign _e_2632 = \ctrl_write  ? _e_2635 : \enable ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \enable  <= _e_2631;
        end
        else begin
            \enable  <= _e_2632;
        end
    end
    assign _e_2642 = {1'd0, 7'bX};
    assign _e_2644 = \host [11:4];
    assign \popped  = \read_empty  ? _e_2642 : _e_2644;
    assign _e_2652 = __n3 + _e_2654;
    assign _e_2651 = _e_2652[1:0];
    always @(posedge \clk ) begin
        if (\rst ) begin
            __n3 <= _e_2650;
        end
        else begin
            __n3 <= _e_2651;
        end
    end
    assign __n4 = \write [38:0];
    assign _e_26669 = \write [39] == 1'd1;
    assign _e_26671 = _e_26669 && _e_26670;
    assign _e_26672 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_26671, _e_26672})
            2'b1?: _e_26664 = _e_26666;
            2'b01: _e_26664 = _e_26668;
            2'b?: _e_26664 = 1'dx;
        endcase
    end
    assign _e_26680 = {_e_26664};
    assign _e_26679 = ~_e_26680;
    assign \link_free  = _e_26679;
    assign _e_2663 = __n3 == _e_2665;
    assign _e_26690 = {\link_free };
    assign _e_26691 = {_e_2663};
    assign _e_26689 = _e_26690 & _e_26691;
    assign _e_2661 = _e_26689;
    assign _e_2666 = \s0 [228:195];
    (* src = "src/core/main.spade:97,14" *)
    
    \ferisc::core::link::rx_link  \rx_link_0 (.m_i(_e_2660), .turn_i(_e_2661), .rx_i(_e_2666), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l0 ));
    assign _e_2677 = __n3 == _e_2679;
    assign _e_26702 = {\link_free };
    assign _e_26703 = {_e_2677};
    assign _e_26701 = _e_26702 & _e_26703;
    assign _e_2675 = _e_26701;
    assign _e_2680 = \s1 [228:195];
    (* src = "src/core/main.spade:98,14" *)
    
    \ferisc::core::link::rx_link  \rx_link_1 (.m_i(_e_2674), .turn_i(_e_2675), .rx_i(_e_2680), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l1 ));
    assign _e_26710 = __n3 == _e_2693;
    assign _e_26714 = {\link_free };
    assign _e_26715 = {_e_26710};
    assign _e_26713 = _e_26714 & _e_26715;
    assign _e_26712 = _e_26713;
    assign _e_2694 = \s2 [228:195];
    (* src = "src/core/main.spade:99,14" *)
    
    \ferisc::core::link::rx_link  \rx_link_2 (.m_i(_e_2688), .turn_i(_e_26712), .rx_i(_e_2694), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l2 ));
    assign _e_2705 = __n3 == _e_2707;
    assign _e_26726 = {\link_free };
    assign _e_26727 = {_e_2705};
    assign _e_26725 = _e_26726 & _e_26727;
    assign _e_26724 = _e_26725;
    assign _e_2708 = \s3 [228:195];
    (* src = "src/core/main.spade:100,14" *)
    
    \ferisc::core::link::rx_link  \rx_link_3 (.m_i(_e_2702), .turn_i(_e_26724), .rx_i(_e_2708), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l3 ));
    assign _e_7025 = __n3 == _e_7026;
    assign _e_2719 = \s0 [228:195];
    assign _e_2718 = _e_2719[33:2];
    assign _e_7027 = __n3 == _e_7028;
    assign _e_2723 = \s1 [228:195];
    assign _e_2722 = _e_2723[33:2];
    assign _e_7029 = __n3 == _e_7030;
    assign _e_2727 = \s2 [228:195];
    assign _e_2726 = _e_2727[33:2];
    assign _e_2731 = \s3 [228:195];
    assign _e_2730 = _e_2731[33:2];
    always_comb begin
        priority casez ({_e_7025, _e_7027, _e_7029, _e_7031})
            4'b1???: \link_word  = _e_2718;
            4'b01??: \link_word  = _e_2722;
            4'b001?: \link_word  = _e_2726;
            4'b0001: \link_word  = _e_2730;
            4'b?: \link_word  = 32'dx;
        endcase
    end
    assign _e_2738 = \write [38:0];
    assign __n5 = _e_2738[38:32];
    assign d_n1 = _e_2738[31:0];
    assign _e_7033 = \write [39] == 1'd1;
    assign _e_7037 = _e_7035 && _e_7036;
    assign _e_7038 = _e_7033 && _e_7037;
    assign _e_7040 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_7038, _e_7040})
            2'b1?: \bus  = d_n1;
            2'b01: \bus  = \link_word ;
            2'b?: \bus  = 32'dx;
        endcase
    end
    (* src = "src/core/main.spade:104,92" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_0 (.output__(_e_2756));
    assign _e_2755 = {1'd1, _e_2756};
    (* src = "src/core/main.spade:104,77" *)
    
    \std::option::impl#42::eq[2590]  \eq_3 (.self_i(\popped ), .rhs_i(_e_2755), .output__(_e_2753));
    (* src = "src/core/main.spade:104,66" *)
    
    \ferisc::core::link::rx_pop  \rx_pop_0 (.l_i(\l0 ), .host_pop_i(_e_2753), .output__(_e_2751));
    (* src = "src/core/main.spade:105,9" *)
    
    \ferisc::core::link::tx_link_take  \tx_link_take_0 (.s_i(\s0 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_2757));
    (* src = "src/core/main.spade:106,9" *)
    
    \ferisc::bits::bit4  \bit4_0 (.v_i(\enable ), .i_i(_e_2765), .output__(_e_2763));
    (* src = "src/core/main.spade:106,29" *)
    
    \ferisc::bits::bit4  \bit4_1 (.v_i(\restart ), .i_i(_e_2768), .output__(_e_2766));
    assign _e_2774 = \host [67:61];
    (* src = "src/core/main.spade:104,14" *)
    
    \ferisc::core::sm_slot::slot[2593]  \slot_0 (.clk_i(\clk ), .depth_i(_e_2746), .rst_i(\rst ), .n_i(_e_2748), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_2751), .link_take_i(_e_2757), .enable_i(_e_2763), .restart_i(_e_2766), .fetched_i(\q0 ), .hold_i(\hold0 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_2774), .output__(\s0 ));
    (* src = "src/core/main.spade:107,92" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_1 (.output__(_e_2790));
    (* src = "src/core/main.spade:107,92" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_1 (.self_i(_e_2790), .rhs_i(_e_2791), .output__(_e_2789));
    assign _e_2788 = {1'd1, _e_2789};
    (* src = "src/core/main.spade:107,77" *)
    
    \std::option::impl#42::eq[2590]  \eq_4 (.self_i(\popped ), .rhs_i(_e_2788), .output__(_e_2786));
    (* src = "src/core/main.spade:107,66" *)
    
    \ferisc::core::link::rx_pop  \rx_pop_1 (.l_i(\l1 ), .host_pop_i(_e_2786), .output__(_e_2784));
    (* src = "src/core/main.spade:108,9" *)
    
    \ferisc::core::link::tx_link_take  \tx_link_take_1 (.s_i(\s1 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_2792));
    (* src = "src/core/main.spade:109,9" *)
    
    \ferisc::bits::bit4  \bit4_2 (.v_i(\enable ), .i_i(_e_2800), .output__(_e_2798));
    (* src = "src/core/main.spade:109,29" *)
    
    \ferisc::bits::bit4  \bit4_3 (.v_i(\restart ), .i_i(_e_2803), .output__(_e_2801));
    assign _e_2809 = \host [67:61];
    (* src = "src/core/main.spade:107,14" *)
    
    \ferisc::core::sm_slot::slot[2593]  \slot_1 (.clk_i(\clk ), .depth_i(_e_2779), .rst_i(\rst ), .n_i(_e_2781), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_2784), .link_take_i(_e_2792), .enable_i(_e_2798), .restart_i(_e_2801), .fetched_i(\q1 ), .hold_i(\hold1 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_2809), .output__(\s1 ));
    (* src = "src/core/main.spade:110,92" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_2 (.output__(_e_2825));
    (* src = "src/core/main.spade:110,92" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_2 (.self_i(_e_2825), .rhs_i(_e_2826), .output__(_e_2824));
    assign _e_2823 = {1'd1, _e_2824};
    (* src = "src/core/main.spade:110,77" *)
    
    \std::option::impl#42::eq[2590]  \eq_5 (.self_i(\popped ), .rhs_i(_e_2823), .output__(_e_2821));
    (* src = "src/core/main.spade:110,66" *)
    
    \ferisc::core::link::rx_pop  \rx_pop_2 (.l_i(\l2 ), .host_pop_i(_e_2821), .output__(_e_2819));
    (* src = "src/core/main.spade:111,9" *)
    
    \ferisc::core::link::tx_link_take  \tx_link_take_2 (.s_i(\s2 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_2827));
    (* src = "src/core/main.spade:112,9" *)
    
    \ferisc::bits::bit4  \bit4_4 (.v_i(\enable ), .i_i(_e_2835), .output__(_e_2833));
    (* src = "src/core/main.spade:112,29" *)
    
    \ferisc::bits::bit4  \bit4_5 (.v_i(\restart ), .i_i(_e_2838), .output__(_e_2836));
    assign _e_2844 = \host [67:61];
    (* src = "src/core/main.spade:110,14" *)
    
    \ferisc::core::sm_slot::slot[2593]  \slot_2 (.clk_i(\clk ), .depth_i(_e_2814), .rst_i(\rst ), .n_i(_e_2816), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_2819), .link_take_i(_e_2827), .enable_i(_e_2833), .restart_i(_e_2836), .fetched_i(\q2 ), .hold_i(\hold2 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_2844), .output__(\s2 ));
    (* src = "src/core/main.spade:113,92" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_3 (.output__(_e_2860));
    (* src = "src/core/main.spade:113,92" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_3 (.self_i(_e_2860), .rhs_i(_e_2861), .output__(_e_2859));
    assign _e_2858 = {1'd1, _e_2859};
    (* src = "src/core/main.spade:113,77" *)
    
    \std::option::impl#42::eq[2590]  \eq_6 (.self_i(\popped ), .rhs_i(_e_2858), .output__(_e_2856));
    (* src = "src/core/main.spade:113,66" *)
    
    \ferisc::core::link::rx_pop  \rx_pop_3 (.l_i(\l3 ), .host_pop_i(_e_2856), .output__(_e_2854));
    (* src = "src/core/main.spade:114,9" *)
    
    \ferisc::core::link::tx_link_take  \tx_link_take_3 (.s_i(\s3 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_2862));
    (* src = "src/core/main.spade:115,9" *)
    
    \ferisc::bits::bit4  \bit4_6 (.v_i(\enable ), .i_i(_e_2870), .output__(_e_2868));
    (* src = "src/core/main.spade:115,29" *)
    
    \ferisc::bits::bit4  \bit4_7 (.v_i(\restart ), .i_i(_e_2873), .output__(_e_2871));
    assign _e_2879 = \host [67:61];
    (* src = "src/core/main.spade:113,14" *)
    
    \ferisc::core::sm_slot::slot[2593]  \slot_3 (.clk_i(\clk ), .depth_i(_e_2849), .rst_i(\rst ), .n_i(_e_2851), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_2854), .link_take_i(_e_2862), .enable_i(_e_2868), .restart_i(_e_2871), .fetched_i(\q3 ), .hold_i(\hold3 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_2879), .output__(\s3 ));
    (* src = "src/core/main.spade:118,48" *)
    
    \ferisc::core::regmap::addr_irq  \addr_irq_0 (.output__(_e_2886));
    assign _e_2885 = {1'd1, _e_2886};
    (* src = "src/core/main.spade:118,32" *)
    
    \std::option::impl#42::eq[2590]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_2885), .output__(_e_2883));
    assign _e_2888 = \wr_data [7:0];
    assign \host_clr  = _e_2883 ? _e_2888 : _e_2891;
    (* src = "src/core/main.spade:119,48" *)
    
    \ferisc::core::regmap::addr_irq_force  \addr_irq_force_0 (.output__(_e_2897));
    assign _e_2896 = {1'd1, _e_2897};
    (* src = "src/core/main.spade:119,32" *)
    
    \std::option::impl#42::eq[2590]  \eq_8 (.self_i(\wr_addr ), .rhs_i(_e_2896), .output__(_e_2894));
    assign _e_2899 = \wr_data [7:0];
    assign \host_set  = _e_2894 ? _e_2899 : _e_2902;
    assign _e_2910 = \s0 [397:263];
    assign _e_2909 = _e_2910[19:12];
    assign _e_2913 = \s1 [397:263];
    assign _e_2912 = _e_2913[19:12];
    assign lhs_n1 = _e_2909;
    assign rhs_n1 = _e_2912;
    assign _e_26737 = lhs_n1 | rhs_n1;
    assign _e_2908 = _e_26737;
    assign _e_2916 = \s2 [397:263];
    assign _e_2915 = _e_2916[19:12];
    assign lhs_n2 = _e_2908;
    assign rhs_n2 = _e_2915;
    assign _e_26745 = lhs_n2 | rhs_n2;
    assign _e_2907 = _e_26745;
    assign _e_2919 = \s3 [397:263];
    assign _e_2918 = _e_2919[19:12];
    assign lhs_n3 = _e_2907;
    assign rhs_n3 = _e_2918;
    assign _e_26753 = lhs_n3 | rhs_n3;
    assign _e_26752 = _e_26753;
    assign lhs_n4 = _e_26752;
    assign rhs_n4 = \host_set ;
    assign _e_26761 = lhs_n4 | rhs_n4;
    assign _e_26760 = _e_26761;
    (* src = "src/core/main.spade:120,94" *)
    
    \ferisc::core::status::stuff_flags  \stuff_flags_0 (.s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(_e_2922));
    assign lhs_n5 = _e_26760;
    assign rhs_n5 = _e_2922;
    assign _e_26769 = lhs_n5 | rhs_n5;
    assign \irq_set  = _e_26769;
    assign _e_2933 = \s0 [397:263];
    assign _e_2932 = _e_2933[11:4];
    assign _e_2936 = \s1 [397:263];
    assign _e_2935 = _e_2936[11:4];
    assign lhs_n6 = _e_2932;
    assign rhs_n6 = _e_2935;
    assign _e_26777 = lhs_n6 | rhs_n6;
    assign _e_26776 = _e_26777;
    assign _e_2939 = \s2 [397:263];
    assign _e_2938 = _e_2939[11:4];
    assign lhs_n7 = _e_26776;
    assign rhs_n7 = _e_2938;
    assign _e_26785 = lhs_n7 | rhs_n7;
    assign _e_2930 = _e_26785;
    assign _e_2942 = \s3 [397:263];
    assign _e_2941 = _e_2942[11:4];
    assign lhs_n8 = _e_2930;
    assign rhs_n8 = _e_2941;
    assign _e_26793 = lhs_n8 | rhs_n8;
    assign _e_2929 = _e_26793;
    assign lhs_n9 = _e_2929;
    assign rhs_n9 = \host_clr ;
    assign _e_26801 = lhs_n9 | rhs_n9;
    assign \irq_clr  = _e_26801;
    assign \bits  = \irq_clr ;
    assign _e_26808 = ~\bits ;
    assign _e_2953 = _e_26808;
    assign lhs_n10 = \irq ;
    assign rhs_n10 = _e_2953;
    assign _e_26815 = lhs_n10 & rhs_n10;
    assign _e_2951 = _e_26815;
    assign lhs_n11 = _e_2951;
    assign rhs_n11 = \irq_set ;
    assign _e_26823 = lhs_n11 | rhs_n11;
    assign _e_26822 = _e_26823;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \irq  <= _e_2949;
        end
        else begin
            \irq  <= _e_26822;
        end
    end
    (* src = "src/core/main.spade:125,66" *)
    
    \ferisc::core::pads::out_write  \out_write_0 (.s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(_e_2962));
    (* src = "src/core/main.spade:125,51" *)
    
    \ferisc::core::pads::merge  \merge_0 (.v_i(\pad_out ), .w_i(_e_2962), .output__(_e_2960));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_out  <= _e_2959;
        end
        else begin
            \pad_out  <= _e_2960;
        end
    end
    (* src = "src/core/main.spade:126,66" *)
    
    \ferisc::core::pads::dir_write  \dir_write_0 (.s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(_e_2973));
    (* src = "src/core/main.spade:126,51" *)
    
    \ferisc::core::pads::merge  \merge_1 (.v_i(\pad_dir ), .w_i(_e_2973), .output__(_e_2971));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_dir  <= _e_2970;
        end
        else begin
            \pad_dir  <= _e_2971;
        end
    end
    assign a_n1 = \host [67:61];
    assign _e_2986 = \host [12];
    (* src = "src/core/main.spade:130,66" *)
    
    \ferisc::core::status::rx_empty_at  \rx_empty_at_0 (.addr_i(a_n1), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(_e_2989));
    assign _e_2985 = _e_2986 ? _e_2989 : \read_empty ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \read_empty  <= _e_2984;
        end
        else begin
            \read_empty  <= _e_2985;
        end
    end
    assign _e_3000 = \host [11:4];
    assign _e_3003 = {1'd0, 7'bX};
    assign \under_read  = \read_empty  ? _e_3000 : _e_3003;
    (* src = "src/core/main.spade:134,41" *)
    
    \ferisc::core::regmap::addr_fdebug  \addr_fdebug_0 (.output__(_e_3009));
    assign _e_3008 = {1'd1, _e_3009};
    (* src = "src/core/main.spade:134,25" *)
    
    \std::option::impl#42::eq[2590]  \eq_9 (.self_i(\wr_addr ), .rhs_i(_e_3008), .output__(_e_3006));
    assign \fdebug_clr  = _e_3006 ? \wr_data  : _e_3013;
    assign bits_n1 = \fdebug_clr ;
    assign _e_26830 = ~bits_n1;
    assign _e_3022 = _e_26830;
    assign lhs_n12 = \fdebug ;
    assign rhs_n12 = _e_3022;
    assign _e_26837 = lhs_n12 & rhs_n12;
    assign _e_26836 = _e_26837;
    (* src = "src/core/main.spade:135,75" *)
    
    \ferisc::core::status::debug_events  \debug_events_0 (.under_read_i(\under_read ), .wr_addr_i(\wr_addr ), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(_e_3024));
    assign lhs_n13 = _e_26836;
    assign rhs_n13 = _e_3024;
    assign _e_26845 = lhs_n13 | rhs_n13;
    assign _e_26844 = _e_26845;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \fdebug  <= _e_3018;
        end
        else begin
            \fdebug  <= _e_26844;
        end
    end
    (* src = "src/core/main.spade:136,17" *)
    
    \ferisc::core::status::fifo_status  \fifo_status_0 (.s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\fstat ));
    (* src = "src/core/main.spade:137,22" *)
    
    \ferisc::core::imem_port::is_imem_addr  \is_imem_addr_0 (.addr_i(a_n1), .output__(_e_3038));
    assign _e_3041 = {16'b0, \imem_rd_data };
    (* src = "src/core/main.spade:139,20" *)
    
    \ferisc::core::regmap::addr_ctrl  \addr_ctrl_1 (.output__(_e_3046));
    assign _e_3044 = a_n1 == _e_3046;
    assign _e_3048 = {28'b0, \enable };
    (* src = "src/core/main.spade:141,20" *)
    
    \ferisc::core::regmap::addr_fstat  \addr_fstat_0 (.output__(_e_3053));
    assign _e_3051 = a_n1 == _e_3053;
    (* src = "src/core/main.spade:143,20" *)
    
    \ferisc::core::regmap::addr_irq  \addr_irq_1 (.output__(_e_3059));
    assign _e_26854 = a_n1 == _e_3059;
    assign _e_3061 = {24'b0, \irq };
    (* src = "src/core/main.spade:145,20" *)
    
    \ferisc::core::regmap::addr_padout  \addr_padout_0 (.output__(_e_3066));
    assign _e_3064 = a_n1 == _e_3066;
    (* src = "src/core/main.spade:146,14" *)
    
    \std::num::impl#32::concat[2572]  \concat_0 (.self_i(\pad_dir ), .other_i(\pad_out ), .output__(_e_3069));
    assign _e_3068 = _e_3069;
    (* src = "src/core/main.spade:147,20" *)
    
    \ferisc::core::regmap::addr_padin  \addr_padin_0 (.output__(_e_3075));
    assign _e_26858 = a_n1 == _e_3075;
    assign _e_3077 = {16'b0, \in_vec };
    (* src = "src/core/main.spade:149,20" *)
    
    \ferisc::core::regmap::addr_id  \addr_id_0 (.output__(_e_3082));
    assign _e_3080 = a_n1 == _e_3082;
    (* src = "src/core/main.spade:150,9" *)
    
    \ferisc::core::regmap::id_value  \id_value_0 (.output__(_e_3084));
    (* src = "src/core/main.spade:151,20" *)
    
    \ferisc::core::regmap::addr_fdebug  \addr_fdebug_1 (.output__(_e_3088));
    assign _e_3086 = a_n1 == _e_3088;
    (* src = "src/core/main.spade:153,20" *)
    
    \ferisc::core::regmap::addr_imem_page  \addr_imem_page_1 (.output__(_e_3094));
    assign _e_3092 = a_n1 == _e_3094;
    assign _e_3096 = {24'b0, \imem_page };
    (* src = "src/core/main.spade:155,20" *)
    
    \ferisc::core::regmap::addr_host_cfg  \addr_host_cfg_1 (.output__(_e_3101));
    assign _e_3099 = a_n1 == _e_3101;
    (* src = "src/core/main.spade:157,20" *)
    
    \ferisc::core::regmap::addr_time  \addr_time_0 (.output__(_e_3107));
    assign _e_26868 = a_n1 == _e_3107;
    assign _e_3114 = \s0 [34:3];
    assign _e_3116 = \s1 [34:3];
    assign lhs_n14 = _e_3114;
    assign rhs_n14 = _e_3116;
    assign _e_26873 = lhs_n14 | rhs_n14;
    assign _e_26872 = _e_26873;
    assign _e_3118 = \s2 [34:3];
    assign lhs_n15 = _e_26872;
    assign rhs_n15 = _e_3118;
    assign _e_26881 = lhs_n15 | rhs_n15;
    assign _e_26880 = _e_26881;
    assign _e_3120 = \s3 [34:3];
    assign lhs_n16 = _e_26880;
    assign rhs_n16 = _e_3120;
    assign _e_26889 = lhs_n16 | rhs_n16;
    assign _e_3111 = _e_26889;
    assign _e_3104 = _e_26868 ? \time  : _e_3111;
    assign _e_3098 = _e_3099 ? \host_cfg  : _e_3104;
    assign _e_3091 = _e_3092 ? _e_3096 : _e_3098;
    assign _e_3085 = _e_3086 ? \fdebug  : _e_3091;
    assign _e_3079 = _e_3080 ? _e_3084 : _e_3085;
    assign _e_3072 = _e_26858 ? _e_3077 : _e_3079;
    assign _e_3063 = _e_3064 ? _e_3068 : _e_3072;
    assign _e_3056 = _e_26854 ? _e_3061 : _e_3063;
    assign _e_3050 = _e_3051 ? \fstat  : _e_3056;
    assign _e_3043 = _e_3044 ? _e_3048 : _e_3050;
    assign \rd_data  = _e_3038 ? _e_3041 : _e_3043;
    (* src = "src/core/main.spade:164,16" *)
    
    \ferisc::host::host_spi  \host_spi_0 (.clk_i(\clk ), .rst_i(\rst ), .sck_i(\host_sck ), .csn_i(\host_csn ), .din_i(\host_din ), .quad_i(\quad ), .rd_data_i(\rd_data ), .output__(\host ));
    assign _e_3135 = \host [3:0];
    assign _e_3132 = {\pad_out , \pad_dir , _e_3135, \quad };
    assign \link_turn  = __n3;
    assign \rd_sel  = __n2;
    assign output__ = _e_3132;
endmodule


module \ferisc::core::imem_port::is_imem_addr  (
        input[6:0] addr_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::imem_port::is_imem_addr )
    logic[6:0] \addr ;
    assign \addr  = addr_i;
    localparam[6:0] _e_3141 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_26894;
    assign _e_26894 = \addr  < _e_3141;
    assign output__ = _e_26894;
endmodule


module \ferisc::core::imem_port::imem_access  (
        input[7:0] wr_addr_i,
        input[7:0] read_req_i,
        input[7:0] imem_page_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::core::imem_port::imem_access )
    logic[7:0] \wr_addr ;
    assign \wr_addr  = wr_addr_i;
    logic[7:0] \read_req ;
    assign \read_req  = read_req_i;
    logic[7:0] \imem_page ;
    assign \imem_page  = imem_page_i;
    (* src = "src/core/imem_port.spade:22,25" *)
    logic[2:0] \page ;
    localparam[7:0] _e_3149 = 4;
    (* src = "src/core/imem_port.spade:23,31" *)
    logic[7:0] _e_3147;
    (* src = "src/core/imem_port.spade:23,25" *)
    logic[3:0] \mask ;
    (* src = "src/core/imem_port.spade:24,36" *)
    logic[6:0] \a ;
    logic _e_7042;
    localparam[0:0] _e_7043 = 1;
    logic _e_7044;
    (* src = "src/core/imem_port.spade:24,50" *)
    logic _e_3156;
    (* src = "src/core/imem_port.spade:24,68" *)
    logic[7:0] _e_3159;
    (* src = "src/core/imem_port.spade:24,85" *)
    logic[7:0] _e_3162;
    (* src = "src/core/imem_port.spade:24,47" *)
    logic[7:0] _e_3155;
    logic _e_7046;
    (* src = "src/core/imem_port.spade:24,101" *)
    logic[7:0] _e_3164;
    (* src = "src/core/imem_port.spade:24,19" *)
    logic[7:0] \rd_addr ;
    (* src = "src/core/imem_port.spade:25,41" *)
    logic[6:0] a_n1;
    logic _e_7048;
    localparam[0:0] _e_7049 = 1;
    logic _e_7050;
    logic _e_7052;
    localparam[6:0] _e_3174 = 0;
    (* src = "src/core/imem_port.spade:25,63" *)
    logic[6:0] _e_3172;
    (* src = "src/core/imem_port.spade:25,25" *)
    logic[6:0] \word ;
    (* src = "src/core/imem_port.spade:27,32" *)
    logic[6:0] a_n2;
    logic _e_7054;
    localparam[0:0] _e_7055 = 1;
    logic _e_7056;
    (* src = "src/core/imem_port.spade:27,43" *)
    logic _e_3181;
    logic _e_7058;
    localparam[0:0] _e_3184 = 0;
    (* src = "src/core/imem_port.spade:27,16" *)
    logic _e_3177;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] \_ ;
    logic _e_26901;
    localparam[0:0] _e_26902 = 1;
    logic _e_26903;
    localparam[0:0] _e_26898 = 1;
    logic _e_26904;
    localparam[0:0] _e_26900 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3185;
    (* src = "src/core/imem_port.spade:29,27" *)
    logic[4:0] _e_3189;
    (* src = "src/core/imem_port.spade:29,15" *)
    logic[7:0] _e_3187;
    localparam[31:0] _e_3195 = 32'd0;
    (* src = "src/core/imem_port.spade:31,19" *)
    logic _e_3193;
    localparam[1:0] _e_3197 = 0;
    localparam[31:0] _e_3201 = 32'd1;
    (* src = "src/core/imem_port.spade:32,21" *)
    logic _e_3199;
    localparam[1:0] _e_3203 = 1;
    localparam[31:0] _e_3207 = 32'd2;
    (* src = "src/core/imem_port.spade:33,21" *)
    logic _e_3205;
    localparam[1:0] _e_3209 = 2;
    localparam[31:0] _e_3213 = 32'd3;
    (* src = "src/core/imem_port.spade:34,21" *)
    logic _e_3211;
    localparam[1:0] _e_3215 = 3;
    localparam[1:0] _e_3217 = 0;
    (* src = "src/core/imem_port.spade:34,18" *)
    logic[1:0] _e_3210;
    (* src = "src/core/imem_port.spade:33,18" *)
    logic[1:0] _e_3204;
    (* src = "src/core/imem_port.spade:32,18" *)
    logic[1:0] _e_3198;
    (* src = "src/core/imem_port.spade:31,16" *)
    logic[1:0] _e_3192;
    (* src = "src/core/imem_port.spade:26,5" *)
    logic[15:0] _e_3176;
    assign \page  = \imem_page [2:0];
    assign _e_3147 = \imem_page  >> _e_3149;
    assign \mask  = _e_3147[3:0];
    assign \a  = \read_req [6:0];
    assign _e_7042 = \read_req [7] == 1'd1;
    assign _e_7044 = _e_7042 && _e_7043;
    (* src = "src/core/imem_port.spade:24,50" *)
    
    \ferisc::core::imem_port::is_imem_addr  \is_imem_addr_0 (.addr_i(\a ), .output__(_e_3156));
    assign _e_3159 = {1'd1, \a };
    assign _e_3162 = {1'd0, 7'bX};
    assign _e_3155 = _e_3156 ? _e_3159 : _e_3162;
    assign _e_7046 = \read_req [7] == 1'd0;
    assign _e_3164 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_7044, _e_7046})
            2'b1?: \rd_addr  = _e_3155;
            2'b01: \rd_addr  = _e_3164;
            2'b?: \rd_addr  = 8'dx;
        endcase
    end
    assign a_n1 = \rd_addr [6:0];
    assign _e_7048 = \rd_addr [7] == 1'd1;
    assign _e_7050 = _e_7048 && _e_7049;
    assign _e_7052 = \rd_addr [7] == 1'd0;
    (* src = "src/core/imem_port.spade:25,63" *)
    
    \std::option::impl#40::unwrap_or[2600]  \unwrap_or_0 (.self_i(\wr_addr ), .default_i(_e_3174), .output__(_e_3172));
    always_comb begin
        priority casez ({_e_7050, _e_7052})
            2'b1?: \word  = a_n1;
            2'b01: \word  = _e_3172;
            2'b?: \word  = 7'dx;
        endcase
    end
    assign a_n2 = \wr_addr [6:0];
    assign _e_7054 = \wr_addr [7] == 1'd1;
    assign _e_7056 = _e_7054 && _e_7055;
    (* src = "src/core/imem_port.spade:27,43" *)
    
    \ferisc::core::imem_port::is_imem_addr  \is_imem_addr_1 (.addr_i(a_n2), .output__(_e_3181));
    assign _e_7058 = \wr_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_7056, _e_7058})
            2'b1?: _e_3177 = _e_3181;
            2'b01: _e_3177 = _e_3184;
            2'b?: _e_3177 = 1'dx;
        endcase
    end
    assign \_  = \rd_addr [6:0];
    assign _e_26901 = \rd_addr [7] == 1'd1;
    assign _e_26903 = _e_26901 && _e_26902;
    assign _e_26904 = \rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26903, _e_26904})
            2'b1?: _e_3185 = _e_26898;
            2'b01: _e_3185 = _e_26900;
            2'b?: _e_3185 = 1'dx;
        endcase
    end
    assign _e_3189 = \word [4:0];
    (* src = "src/core/imem_port.spade:29,15" *)
    
    \std::num::impl#32::concat[2602]  \concat_0 (.self_i(\page ), .other_i(_e_3189), .output__(_e_3187));
    (* src = "src/core/imem_port.spade:31,19" *)
    
    \ferisc::bits::bit4  \bit4_0 (.v_i(\mask ), .i_i(_e_3195), .output__(_e_3193));
    (* src = "src/core/imem_port.spade:32,21" *)
    
    \ferisc::bits::bit4  \bit4_1 (.v_i(\mask ), .i_i(_e_3201), .output__(_e_3199));
    (* src = "src/core/imem_port.spade:33,21" *)
    
    \ferisc::bits::bit4  \bit4_2 (.v_i(\mask ), .i_i(_e_3207), .output__(_e_3205));
    (* src = "src/core/imem_port.spade:34,21" *)
    
    \ferisc::bits::bit4  \bit4_3 (.v_i(\mask ), .i_i(_e_3213), .output__(_e_3211));
    assign _e_3210 = _e_3211 ? _e_3215 : _e_3217;
    assign _e_3204 = _e_3205 ? _e_3209 : _e_3210;
    assign _e_3198 = _e_3199 ? _e_3203 : _e_3204;
    assign _e_3192 = _e_3193 ? _e_3197 : _e_3198;
    assign _e_3176 = {_e_3177, _e_3185, _e_3187, \mask , _e_3192};
    assign output__ = _e_3176;
endmodule


module \ferisc::core::imem_port::takes_port  (
        input[15:0] access_i,
        input[1:0] n_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::imem_port::takes_port )
    logic[15:0] \access ;
    assign \access  = access_i;
    logic[1:0] \n ;
    assign \n  = n_i;
    (* src = "src/core/imem_port.spade:41,6" *)
    logic _e_3221;
    (* src = "src/core/imem_port.spade:41,27" *)
    logic[3:0] _e_3224;
    logic[31:0] _e_3226;
    (* src = "src/core/imem_port.spade:41,22" *)
    logic _e_3223;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26912;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26913;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26911;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3220;
    (* src = "src/core/imem_port.spade:41,54" *)
    logic _e_3229;
    (* src = "src/core/imem_port.spade:41,69" *)
    logic[1:0] _e_3232;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26920;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26924;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26925;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26923;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3228;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26934;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26935;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26933;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26932;
    assign _e_3221 = \access [15];
    assign _e_3224 = \access [5:2];
    assign _e_3226 = {30'b0, \n };
    (* src = "src/core/imem_port.spade:41,22" *)
    
    \ferisc::bits::bit4  \bit4_0 (.v_i(_e_3224), .i_i(_e_3226), .output__(_e_3223));
    assign _e_26912 = {_e_3221};
    assign _e_26913 = {_e_3223};
    assign _e_26911 = _e_26912 & _e_26913;
    assign _e_3220 = _e_26911;
    assign _e_3229 = \access [14];
    assign _e_3232 = \access [1:0];
    assign _e_26920 = _e_3232 == \n ;
    assign _e_26924 = {_e_3229};
    assign _e_26925 = {_e_26920};
    assign _e_26923 = _e_26924 & _e_26925;
    assign _e_3228 = _e_26923;
    assign _e_26934 = {_e_3220};
    assign _e_26935 = {_e_3228};
    assign _e_26933 = _e_26934 | _e_26935;
    assign _e_26932 = _e_26933;
    assign output__ = _e_26932;
endmodule


module \ferisc::core::status::bit_at  (
        input v_i,
        input[31:0] s_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::status::bit_at )
    logic \v ;
    assign \v  = v_i;
    logic[31:0] \s ;
    assign \s  = s_i;
    localparam[31:0] _e_3240 = 32'd1;
    (* src = "src/core/status.spade:6,12" *)
    logic[31:0] _e_3239;
    localparam[31:0] _e_3243 = 32'd0;
    (* src = "src/core/status.spade:6,5" *)
    logic[31:0] _e_3236;
    assign _e_3239 = _e_3240 << \s ;
    assign _e_3236 = \v  ? _e_3239 : _e_3243;
    assign output__ = _e_3236;
endmodule


module \ferisc::core::status::per_sm  (
        input b0_i,
        input b1_i,
        input b2_i,
        input b3_i,
        input[31:0] lsb_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::status::per_sm )
    logic \b0 ;
    assign \b0  = b0_i;
    logic \b1 ;
    assign \b1  = b1_i;
    logic \b2 ;
    assign \b2  = b2_i;
    logic \b3 ;
    assign \b3  = b3_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    localparam[31:0] _e_3251 = 32'd0;
    (* src = "src/core/status.spade:11,6" *)
    logic[31:0] _e_3249;
    localparam[31:0] _e_3254 = 32'd1;
    (* src = "src/core/status.spade:11,25" *)
    logic[31:0] _e_3252;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26945;
    logic[31:0] _e_3248;
    localparam[31:0] _e_3257 = 32'd2;
    (* src = "src/core/status.spade:11,44" *)
    logic[31:0] _e_3255;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26953;
    logic[31:0] _e_26952;
    localparam[31:0] _e_3260 = 32'd3;
    (* src = "src/core/status.spade:11,63" *)
    logic[31:0] _e_3258;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26961;
    logic[31:0] _e_26960;
    (* src = "src/core/status.spade:11,5" *)
    logic[31:0] _e_3245;
    (* src = "src/core/status.spade:11,6" *)
    
    \ferisc::core::status::bit_at  \bit_at_0 (.v_i(\b0 ), .s_i(_e_3251), .output__(_e_3249));
    (* src = "src/core/status.spade:11,25" *)
    
    \ferisc::core::status::bit_at  \bit_at_1 (.v_i(\b1 ), .s_i(_e_3254), .output__(_e_3252));
    assign \lhs  = _e_3249;
    assign \rhs  = _e_3252;
    assign _e_26945 = \lhs  | \rhs ;
    assign _e_3248 = _e_26945;
    (* src = "src/core/status.spade:11,44" *)
    
    \ferisc::core::status::bit_at  \bit_at_2 (.v_i(\b2 ), .s_i(_e_3257), .output__(_e_3255));
    assign lhs_n1 = _e_3248;
    assign rhs_n1 = _e_3255;
    assign _e_26953 = lhs_n1 | rhs_n1;
    assign _e_26952 = _e_26953;
    (* src = "src/core/status.spade:11,63" *)
    
    \ferisc::core::status::bit_at  \bit_at_3 (.v_i(\b3 ), .s_i(_e_3260), .output__(_e_3258));
    assign lhs_n2 = _e_26952;
    assign rhs_n2 = _e_3258;
    assign _e_26961 = lhs_n2 | rhs_n2;
    assign _e_26960 = _e_26961;
    assign _e_3245 = _e_26960 << \lsb ;
    assign output__ = _e_3245;
endmodule


module \ferisc::core::status::stuff_flags  (
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::core::status::stuff_flags )
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/status.spade:16,18" *)
    logic[134:0] _e_3266;
    (* src = "src/core/status.spade:16,18" *)
    logic _e_3265;
    (* src = "src/core/status.spade:16,35" *)
    logic[134:0] _e_3269;
    (* src = "src/core/status.spade:16,35" *)
    logic _e_3268;
    (* src = "src/core/status.spade:16,52" *)
    logic[134:0] _e_3272;
    (* src = "src/core/status.spade:16,52" *)
    logic _e_3271;
    (* src = "src/core/status.spade:16,69" *)
    logic[134:0] _e_3275;
    (* src = "src/core/status.spade:16,69" *)
    logic _e_3274;
    localparam[31:0] _e_3277 = 32'd4;
    (* src = "src/core/status.spade:16,11" *)
    logic[31:0] _e_3264;
    (* src = "src/core/status.spade:16,5" *)
    logic[7:0] _e_3263;
    assign _e_3266 = \s0 [397:263];
    assign _e_3265 = _e_3266[2];
    assign _e_3269 = \s1 [397:263];
    assign _e_3268 = _e_3269[2];
    assign _e_3272 = \s2 [397:263];
    assign _e_3271 = _e_3272[2];
    assign _e_3275 = \s3 [397:263];
    assign _e_3274 = _e_3275[2];
    (* src = "src/core/status.spade:16,11" *)
    
    \ferisc::core::status::per_sm  \per_sm_0 (.b0_i(_e_3265), .b1_i(_e_3268), .b2_i(_e_3271), .b3_i(_e_3274), .lsb_i(_e_3277), .output__(_e_3264));
    assign _e_3263 = _e_3264[7:0];
    assign output__ = _e_3263;
endmodule


module \ferisc::core::status::rx_empty_at  (
        input[6:0] addr_i,
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::status::rx_empty_at )
    logic[6:0] \addr ;
    assign \addr  = addr_i;
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/status.spade:21,14" *)
    logic[6:0] _e_3285;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3283;
    (* src = "src/core/status.spade:21,28" *)
    logic[33:0] _e_3287;
    (* src = "src/core/status.spade:21,28" *)
    logic _e_3286;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26970;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26971;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26969;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3282;
    (* src = "src/core/status.spade:21,53" *)
    logic[6:0] _e_3293;
    localparam[6:0] _e_3294 = 1;
    (* src = "src/core/status.spade:21,53" *)
    logic[6:0] _e_3292;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26978;
    (* src = "src/core/status.spade:21,74" *)
    logic[33:0] _e_3296;
    (* src = "src/core/status.spade:21,74" *)
    logic _e_3295;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26982;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26983;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26981;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26980;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26992;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26993;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26991;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3281;
    (* src = "src/core/status.spade:22,21" *)
    logic[6:0] _e_3302;
    localparam[6:0] _e_3303 = 2;
    (* src = "src/core/status.spade:22,21" *)
    logic[6:0] _e_3301;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3299;
    (* src = "src/core/status.spade:22,42" *)
    logic[33:0] _e_3305;
    (* src = "src/core/status.spade:22,42" *)
    logic _e_3304;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27004;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27005;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27003;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3298;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27014;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27015;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27013;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3280;
    (* src = "src/core/status.spade:22,67" *)
    logic[6:0] _e_3311;
    localparam[6:0] _e_3312 = 3;
    (* src = "src/core/status.spade:22,67" *)
    logic[6:0] _e_3310;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3308;
    (* src = "src/core/status.spade:22,88" *)
    logic[33:0] _e_3314;
    (* src = "src/core/status.spade:22,88" *)
    logic _e_3313;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27026;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27027;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27025;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3307;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27036;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27037;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27035;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27034;
    (* src = "src/core/status.spade:21,14" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_0 (.output__(_e_3285));
    assign _e_3283 = \addr  == _e_3285;
    assign _e_3287 = \s0 [228:195];
    assign _e_3286 = _e_3287[1];
    assign _e_26970 = {_e_3283};
    assign _e_26971 = {_e_3286};
    assign _e_26969 = _e_26970 & _e_26971;
    assign _e_3282 = _e_26969;
    (* src = "src/core/status.spade:21,53" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_1 (.output__(_e_3293));
    (* src = "src/core/status.spade:21,53" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_0 (.self_i(_e_3293), .rhs_i(_e_3294), .output__(_e_3292));
    assign _e_26978 = \addr  == _e_3292;
    assign _e_3296 = \s1 [228:195];
    assign _e_3295 = _e_3296[1];
    assign _e_26982 = {_e_26978};
    assign _e_26983 = {_e_3295};
    assign _e_26981 = _e_26982 & _e_26983;
    assign _e_26980 = _e_26981;
    assign _e_26992 = {_e_3282};
    assign _e_26993 = {_e_26980};
    assign _e_26991 = _e_26992 | _e_26993;
    assign _e_3281 = _e_26991;
    (* src = "src/core/status.spade:22,21" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_2 (.output__(_e_3302));
    (* src = "src/core/status.spade:22,21" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_1 (.self_i(_e_3302), .rhs_i(_e_3303), .output__(_e_3301));
    assign _e_3299 = \addr  == _e_3301;
    assign _e_3305 = \s2 [228:195];
    assign _e_3304 = _e_3305[1];
    assign _e_27004 = {_e_3299};
    assign _e_27005 = {_e_3304};
    assign _e_27003 = _e_27004 & _e_27005;
    assign _e_3298 = _e_27003;
    assign _e_27014 = {_e_3281};
    assign _e_27015 = {_e_3298};
    assign _e_27013 = _e_27014 | _e_27015;
    assign _e_3280 = _e_27013;
    (* src = "src/core/status.spade:22,67" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_3 (.output__(_e_3311));
    (* src = "src/core/status.spade:22,67" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_2 (.self_i(_e_3311), .rhs_i(_e_3312), .output__(_e_3310));
    assign _e_3308 = \addr  == _e_3310;
    assign _e_3314 = \s3 [228:195];
    assign _e_3313 = _e_3314[1];
    assign _e_27026 = {_e_3308};
    assign _e_27027 = {_e_3313};
    assign _e_27025 = _e_27026 & _e_27027;
    assign _e_3307 = _e_27025;
    assign _e_27036 = {_e_3280};
    assign _e_27037 = {_e_3307};
    assign _e_27035 = _e_27036 | _e_27037;
    assign _e_27034 = _e_27035;
    assign output__ = _e_27034;
endmodule


module \ferisc::core::status::fifo_status  (
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::status::fifo_status )
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/status.spade:27,12" *)
    logic[33:0] _e_3322;
    (* src = "src/core/status.spade:27,12" *)
    logic _e_3321;
    (* src = "src/core/status.spade:27,24" *)
    logic[33:0] _e_3325;
    (* src = "src/core/status.spade:27,24" *)
    logic _e_3324;
    (* src = "src/core/status.spade:27,36" *)
    logic[33:0] _e_3328;
    (* src = "src/core/status.spade:27,36" *)
    logic _e_3327;
    (* src = "src/core/status.spade:27,48" *)
    logic[33:0] _e_3331;
    (* src = "src/core/status.spade:27,48" *)
    logic _e_3330;
    localparam[31:0] _e_3333 = 32'd0;
    (* src = "src/core/status.spade:27,5" *)
    logic[31:0] _e_3320;
    (* src = "src/core/status.spade:28,18" *)
    logic[33:0] _e_3336;
    (* src = "src/core/status.spade:28,18" *)
    logic _e_3335;
    (* src = "src/core/status.spade:28,31" *)
    logic[33:0] _e_3339;
    (* src = "src/core/status.spade:28,31" *)
    logic _e_3338;
    (* src = "src/core/status.spade:28,44" *)
    logic[33:0] _e_3342;
    (* src = "src/core/status.spade:28,44" *)
    logic _e_3341;
    (* src = "src/core/status.spade:28,57" *)
    logic[33:0] _e_3345;
    (* src = "src/core/status.spade:28,57" *)
    logic _e_3344;
    localparam[31:0] _e_3347 = 32'd8;
    (* src = "src/core/status.spade:28,11" *)
    logic[31:0] _e_3334;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27047;
    logic[31:0] _e_27046;
    (* src = "src/core/status.spade:29,18" *)
    logic[33:0] _e_3350;
    (* src = "src/core/status.spade:29,18" *)
    logic _e_3349;
    (* src = "src/core/status.spade:29,30" *)
    logic[33:0] _e_3353;
    (* src = "src/core/status.spade:29,30" *)
    logic _e_3352;
    (* src = "src/core/status.spade:29,42" *)
    logic[33:0] _e_3356;
    (* src = "src/core/status.spade:29,42" *)
    logic _e_3355;
    (* src = "src/core/status.spade:29,54" *)
    logic[33:0] _e_3359;
    (* src = "src/core/status.spade:29,54" *)
    logic _e_3358;
    localparam[31:0] _e_3361 = 32'd16;
    (* src = "src/core/status.spade:29,11" *)
    logic[31:0] _e_3348;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27055;
    logic[31:0] _e_3318;
    (* src = "src/core/status.spade:30,18" *)
    logic[33:0] _e_3364;
    (* src = "src/core/status.spade:30,18" *)
    logic _e_3363;
    (* src = "src/core/status.spade:30,31" *)
    logic[33:0] _e_3367;
    (* src = "src/core/status.spade:30,31" *)
    logic _e_3366;
    (* src = "src/core/status.spade:30,44" *)
    logic[33:0] _e_3370;
    (* src = "src/core/status.spade:30,44" *)
    logic _e_3369;
    (* src = "src/core/status.spade:30,57" *)
    logic[33:0] _e_3373;
    (* src = "src/core/status.spade:30,57" *)
    logic _e_3372;
    localparam[31:0] _e_3375 = 32'd24;
    (* src = "src/core/status.spade:30,11" *)
    logic[31:0] _e_3362;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27063;
    logic[31:0] _e_3317;
    assign _e_3322 = \s0 [228:195];
    assign _e_3321 = _e_3322[0];
    assign _e_3325 = \s1 [228:195];
    assign _e_3324 = _e_3325[0];
    assign _e_3328 = \s2 [228:195];
    assign _e_3327 = _e_3328[0];
    assign _e_3331 = \s3 [228:195];
    assign _e_3330 = _e_3331[0];
    (* src = "src/core/status.spade:27,5" *)
    
    \ferisc::core::status::per_sm  \per_sm_0 (.b0_i(_e_3321), .b1_i(_e_3324), .b2_i(_e_3327), .b3_i(_e_3330), .lsb_i(_e_3333), .output__(_e_3320));
    assign _e_3336 = \s0 [228:195];
    assign _e_3335 = _e_3336[1];
    assign _e_3339 = \s1 [228:195];
    assign _e_3338 = _e_3339[1];
    assign _e_3342 = \s2 [228:195];
    assign _e_3341 = _e_3342[1];
    assign _e_3345 = \s3 [228:195];
    assign _e_3344 = _e_3345[1];
    (* src = "src/core/status.spade:28,11" *)
    
    \ferisc::core::status::per_sm  \per_sm_1 (.b0_i(_e_3335), .b1_i(_e_3338), .b2_i(_e_3341), .b3_i(_e_3344), .lsb_i(_e_3347), .output__(_e_3334));
    assign \lhs  = _e_3320;
    assign \rhs  = _e_3334;
    assign _e_27047 = \lhs  | \rhs ;
    assign _e_27046 = _e_27047;
    assign _e_3350 = \s0 [262:229];
    assign _e_3349 = _e_3350[0];
    assign _e_3353 = \s1 [262:229];
    assign _e_3352 = _e_3353[0];
    assign _e_3356 = \s2 [262:229];
    assign _e_3355 = _e_3356[0];
    assign _e_3359 = \s3 [262:229];
    assign _e_3358 = _e_3359[0];
    (* src = "src/core/status.spade:29,11" *)
    
    \ferisc::core::status::per_sm  \per_sm_2 (.b0_i(_e_3349), .b1_i(_e_3352), .b2_i(_e_3355), .b3_i(_e_3358), .lsb_i(_e_3361), .output__(_e_3348));
    assign lhs_n1 = _e_27046;
    assign rhs_n1 = _e_3348;
    assign _e_27055 = lhs_n1 | rhs_n1;
    assign _e_3318 = _e_27055;
    assign _e_3364 = \s0 [262:229];
    assign _e_3363 = _e_3364[1];
    assign _e_3367 = \s1 [262:229];
    assign _e_3366 = _e_3367[1];
    assign _e_3370 = \s2 [262:229];
    assign _e_3369 = _e_3370[1];
    assign _e_3373 = \s3 [262:229];
    assign _e_3372 = _e_3373[1];
    (* src = "src/core/status.spade:30,11" *)
    
    \ferisc::core::status::per_sm  \per_sm_3 (.b0_i(_e_3363), .b1_i(_e_3366), .b2_i(_e_3369), .b3_i(_e_3372), .lsb_i(_e_3375), .output__(_e_3362));
    assign lhs_n2 = _e_3318;
    assign rhs_n2 = _e_3362;
    assign _e_27063 = lhs_n2 | rhs_n2;
    assign _e_3317 = _e_27063;
    assign output__ = _e_3317;
endmodule


module \ferisc::core::status::debug_events  (
        input[7:0] under_read_i,
        input[7:0] wr_addr_i,
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::status::debug_events )
    logic[7:0] \under_read ;
    assign \under_read  = under_read_i;
    logic[7:0] \wr_addr ;
    assign \wr_addr  = wr_addr_i;
    logic[397:0] \s0 ;
    assign \s0  = s0_i;
    logic[397:0] \s1 ;
    assign \s1  = s1_i;
    logic[397:0] \s2 ;
    assign \s2  = s2_i;
    logic[397:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core/status.spade:39,15" *)
    logic[6:0] \rxf ;
    (* src = "src/core/status.spade:40,15" *)
    logic[6:0] \txf ;
    (* src = "src/core/status.spade:41,42" *)
    logic[7:0] _e_3384;
    (* src = "src/core/status.spade:41,28" *)
    logic _e_3382;
    localparam[6:0] _e_3391 = 1;
    (* src = "src/core/status.spade:41,72" *)
    logic[6:0] _e_3389;
    (* src = "src/core/status.spade:41,67" *)
    logic[7:0] _e_3388;
    (* src = "src/core/status.spade:41,53" *)
    logic _e_3386;
    localparam[6:0] _e_3397 = 2;
    (* src = "src/core/status.spade:42,28" *)
    logic[6:0] _e_3395;
    (* src = "src/core/status.spade:42,23" *)
    logic[7:0] _e_3394;
    (* src = "src/core/status.spade:42,9" *)
    logic _e_3392;
    localparam[6:0] _e_3403 = 3;
    (* src = "src/core/status.spade:42,60" *)
    logic[6:0] _e_3401;
    (* src = "src/core/status.spade:42,55" *)
    logic[7:0] _e_3400;
    (* src = "src/core/status.spade:42,41" *)
    logic _e_3398;
    localparam[31:0] _e_3404 = 32'd0;
    (* src = "src/core/status.spade:41,21" *)
    logic[31:0] \underflow ;
    (* src = "src/core/status.spade:43,23" *)
    logic[134:0] _e_3408;
    (* src = "src/core/status.spade:43,23" *)
    logic _e_3407;
    (* src = "src/core/status.spade:43,35" *)
    logic[134:0] _e_3411;
    (* src = "src/core/status.spade:43,35" *)
    logic _e_3410;
    (* src = "src/core/status.spade:43,47" *)
    logic[134:0] _e_3414;
    (* src = "src/core/status.spade:43,47" *)
    logic _e_3413;
    (* src = "src/core/status.spade:43,59" *)
    logic[134:0] _e_3417;
    (* src = "src/core/status.spade:43,59" *)
    logic _e_3416;
    localparam[31:0] _e_3419 = 32'd4;
    (* src = "src/core/status.spade:43,16" *)
    logic[31:0] \late ;
    (* src = "src/core/status.spade:44,27" *)
    logic[134:0] _e_3423;
    (* src = "src/core/status.spade:44,27" *)
    logic _e_3422;
    (* src = "src/core/status.spade:44,43" *)
    logic[134:0] _e_3426;
    (* src = "src/core/status.spade:44,43" *)
    logic _e_3425;
    (* src = "src/core/status.spade:44,59" *)
    logic[134:0] _e_3429;
    (* src = "src/core/status.spade:44,59" *)
    logic _e_3428;
    (* src = "src/core/status.spade:44,75" *)
    logic[134:0] _e_3432;
    (* src = "src/core/status.spade:44,75" *)
    logic _e_3431;
    localparam[31:0] _e_3434 = 32'd8;
    (* src = "src/core/status.spade:44,20" *)
    logic[31:0] \rx_stall ;
    (* src = "src/core/status.spade:45,38" *)
    logic[7:0] _e_3440;
    (* src = "src/core/status.spade:45,27" *)
    logic _e_3438;
    (* src = "src/core/status.spade:45,51" *)
    logic[33:0] _e_3443;
    (* src = "src/core/status.spade:45,51" *)
    logic _e_3442;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27070;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27071;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27069;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3437;
    localparam[6:0] _e_3451 = 1;
    (* src = "src/core/status.spade:45,79" *)
    logic[6:0] _e_3449;
    (* src = "src/core/status.spade:45,74" *)
    logic[7:0] _e_3448;
    (* src = "src/core/status.spade:45,63" *)
    logic _e_3446;
    (* src = "src/core/status.spade:45,94" *)
    logic[33:0] _e_3453;
    (* src = "src/core/status.spade:45,94" *)
    logic _e_3452;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27080;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27081;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27079;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27078;
    localparam[6:0] _e_3461 = 2;
    (* src = "src/core/status.spade:46,25" *)
    logic[6:0] _e_3459;
    (* src = "src/core/status.spade:46,20" *)
    logic[7:0] _e_3458;
    (* src = "src/core/status.spade:46,9" *)
    logic _e_3456;
    (* src = "src/core/status.spade:46,40" *)
    logic[33:0] _e_3463;
    (* src = "src/core/status.spade:46,40" *)
    logic _e_3462;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27090;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27091;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27089;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27088;
    localparam[6:0] _e_3471 = 3;
    (* src = "src/core/status.spade:46,68" *)
    logic[6:0] _e_3469;
    (* src = "src/core/status.spade:46,63" *)
    logic[7:0] _e_3468;
    (* src = "src/core/status.spade:46,52" *)
    logic _e_3466;
    (* src = "src/core/status.spade:46,83" *)
    logic[33:0] _e_3473;
    (* src = "src/core/status.spade:46,83" *)
    logic _e_3472;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27100;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27101;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27099;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27098;
    localparam[31:0] _e_3475 = 32'd16;
    (* src = "src/core/status.spade:45,20" *)
    logic[31:0] \overflow ;
    (* src = "src/core/status.spade:47,27" *)
    logic[134:0] _e_3479;
    (* src = "src/core/status.spade:47,27" *)
    logic _e_3478;
    (* src = "src/core/status.spade:47,43" *)
    logic[134:0] _e_3482;
    (* src = "src/core/status.spade:47,43" *)
    logic _e_3481;
    (* src = "src/core/status.spade:47,59" *)
    logic[134:0] _e_3485;
    (* src = "src/core/status.spade:47,59" *)
    logic _e_3484;
    (* src = "src/core/status.spade:47,75" *)
    logic[134:0] _e_3488;
    (* src = "src/core/status.spade:47,75" *)
    logic _e_3487;
    localparam[31:0] _e_3490 = 32'd24;
    (* src = "src/core/status.spade:47,20" *)
    logic[31:0] \tx_stall ;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27111;
    logic[31:0] _e_3495;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27119;
    logic[31:0] _e_3494;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27127;
    logic[31:0] _e_27126;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27135;
    logic[31:0] _e_3492;
    (* src = "src/core/status.spade:39,15" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_0 (.output__(\rxf ));
    (* src = "src/core/status.spade:40,15" *)
    
    \ferisc::core::regmap::addr_txf  \addr_txf_0 (.output__(\txf ));
    assign _e_3384 = {1'd1, \rxf };
    (* src = "src/core/status.spade:41,28" *)
    
    \std::option::impl#42::eq[2590]  \eq_0 (.self_i(\under_read ), .rhs_i(_e_3384), .output__(_e_3382));
    (* src = "src/core/status.spade:41,72" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_0 (.self_i(\rxf ), .rhs_i(_e_3391), .output__(_e_3389));
    assign _e_3388 = {1'd1, _e_3389};
    (* src = "src/core/status.spade:41,53" *)
    
    \std::option::impl#42::eq[2590]  \eq_1 (.self_i(\under_read ), .rhs_i(_e_3388), .output__(_e_3386));
    (* src = "src/core/status.spade:42,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_1 (.self_i(\rxf ), .rhs_i(_e_3397), .output__(_e_3395));
    assign _e_3394 = {1'd1, _e_3395};
    (* src = "src/core/status.spade:42,9" *)
    
    \std::option::impl#42::eq[2590]  \eq_2 (.self_i(\under_read ), .rhs_i(_e_3394), .output__(_e_3392));
    (* src = "src/core/status.spade:42,60" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_2 (.self_i(\rxf ), .rhs_i(_e_3403), .output__(_e_3401));
    assign _e_3400 = {1'd1, _e_3401};
    (* src = "src/core/status.spade:42,41" *)
    
    \std::option::impl#42::eq[2590]  \eq_3 (.self_i(\under_read ), .rhs_i(_e_3400), .output__(_e_3398));
    (* src = "src/core/status.spade:41,21" *)
    
    \ferisc::core::status::per_sm  \per_sm_0 (.b0_i(_e_3382), .b1_i(_e_3386), .b2_i(_e_3392), .b3_i(_e_3398), .lsb_i(_e_3404), .output__(\underflow ));
    assign _e_3408 = \s0 [397:263];
    assign _e_3407 = _e_3408[134];
    assign _e_3411 = \s1 [397:263];
    assign _e_3410 = _e_3411[134];
    assign _e_3414 = \s2 [397:263];
    assign _e_3413 = _e_3414[134];
    assign _e_3417 = \s3 [397:263];
    assign _e_3416 = _e_3417[134];
    (* src = "src/core/status.spade:43,16" *)
    
    \ferisc::core::status::per_sm  \per_sm_1 (.b0_i(_e_3407), .b1_i(_e_3410), .b2_i(_e_3413), .b3_i(_e_3416), .lsb_i(_e_3419), .output__(\late ));
    assign _e_3423 = \s0 [397:263];
    assign _e_3422 = _e_3423[1];
    assign _e_3426 = \s1 [397:263];
    assign _e_3425 = _e_3426[1];
    assign _e_3429 = \s2 [397:263];
    assign _e_3428 = _e_3429[1];
    assign _e_3432 = \s3 [397:263];
    assign _e_3431 = _e_3432[1];
    (* src = "src/core/status.spade:44,20" *)
    
    \ferisc::core::status::per_sm  \per_sm_2 (.b0_i(_e_3422), .b1_i(_e_3425), .b2_i(_e_3428), .b3_i(_e_3431), .lsb_i(_e_3434), .output__(\rx_stall ));
    assign _e_3440 = {1'd1, \txf };
    (* src = "src/core/status.spade:45,27" *)
    
    \std::option::impl#42::eq[2590]  \eq_4 (.self_i(\wr_addr ), .rhs_i(_e_3440), .output__(_e_3438));
    assign _e_3443 = \s0 [262:229];
    assign _e_3442 = _e_3443[0];
    assign _e_27070 = {_e_3438};
    assign _e_27071 = {_e_3442};
    assign _e_27069 = _e_27070 & _e_27071;
    assign _e_3437 = _e_27069;
    (* src = "src/core/status.spade:45,79" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_3 (.self_i(\txf ), .rhs_i(_e_3451), .output__(_e_3449));
    assign _e_3448 = {1'd1, _e_3449};
    (* src = "src/core/status.spade:45,63" *)
    
    \std::option::impl#42::eq[2590]  \eq_5 (.self_i(\wr_addr ), .rhs_i(_e_3448), .output__(_e_3446));
    assign _e_3453 = \s1 [262:229];
    assign _e_3452 = _e_3453[0];
    assign _e_27080 = {_e_3446};
    assign _e_27081 = {_e_3452};
    assign _e_27079 = _e_27080 & _e_27081;
    assign _e_27078 = _e_27079;
    (* src = "src/core/status.spade:46,25" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_4 (.self_i(\txf ), .rhs_i(_e_3461), .output__(_e_3459));
    assign _e_3458 = {1'd1, _e_3459};
    (* src = "src/core/status.spade:46,9" *)
    
    \std::option::impl#42::eq[2590]  \eq_6 (.self_i(\wr_addr ), .rhs_i(_e_3458), .output__(_e_3456));
    assign _e_3463 = \s2 [262:229];
    assign _e_3462 = _e_3463[0];
    assign _e_27090 = {_e_3456};
    assign _e_27091 = {_e_3462};
    assign _e_27089 = _e_27090 & _e_27091;
    assign _e_27088 = _e_27089;
    (* src = "src/core/status.spade:46,68" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_5 (.self_i(\txf ), .rhs_i(_e_3471), .output__(_e_3469));
    assign _e_3468 = {1'd1, _e_3469};
    (* src = "src/core/status.spade:46,52" *)
    
    \std::option::impl#42::eq[2590]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_3468), .output__(_e_3466));
    assign _e_3473 = \s3 [262:229];
    assign _e_3472 = _e_3473[0];
    assign _e_27100 = {_e_3466};
    assign _e_27101 = {_e_3472};
    assign _e_27099 = _e_27100 & _e_27101;
    assign _e_27098 = _e_27099;
    (* src = "src/core/status.spade:45,20" *)
    
    \ferisc::core::status::per_sm  \per_sm_3 (.b0_i(_e_3437), .b1_i(_e_27078), .b2_i(_e_27088), .b3_i(_e_27098), .lsb_i(_e_3475), .output__(\overflow ));
    assign _e_3479 = \s0 [397:263];
    assign _e_3478 = _e_3479[0];
    assign _e_3482 = \s1 [397:263];
    assign _e_3481 = _e_3482[0];
    assign _e_3485 = \s2 [397:263];
    assign _e_3484 = _e_3485[0];
    assign _e_3488 = \s3 [397:263];
    assign _e_3487 = _e_3488[0];
    (* src = "src/core/status.spade:47,20" *)
    
    \ferisc::core::status::per_sm  \per_sm_4 (.b0_i(_e_3478), .b1_i(_e_3481), .b2_i(_e_3484), .b3_i(_e_3487), .lsb_i(_e_3490), .output__(\tx_stall ));
    assign \lhs  = \underflow ;
    assign \rhs  = \late ;
    assign _e_27111 = \lhs  | \rhs ;
    assign _e_3495 = _e_27111;
    assign lhs_n1 = _e_3495;
    assign rhs_n1 = \rx_stall ;
    assign _e_27119 = lhs_n1 | rhs_n1;
    assign _e_3494 = _e_27119;
    assign lhs_n2 = _e_3494;
    assign rhs_n2 = \overflow ;
    assign _e_27127 = lhs_n2 | rhs_n2;
    assign _e_27126 = _e_27127;
    assign lhs_n3 = _e_27126;
    assign rhs_n3 = \tx_stall ;
    assign _e_27135 = lhs_n3 | rhs_n3;
    assign _e_3492 = _e_27135;
    assign output__ = _e_3492;
endmodule


module \ferisc::core::regmap::addr_ctrl  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_ctrl )
    localparam[6:0] _e_3502 = 32;
    assign output__ = _e_3502;
endmodule


module \ferisc::core::regmap::addr_fstat  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_fstat )
    localparam[6:0] _e_3504 = 33;
    assign output__ = _e_3504;
endmodule


module \ferisc::core::regmap::addr_irq  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_irq )
    localparam[6:0] _e_3506 = 34;
    assign output__ = _e_3506;
endmodule


module \ferisc::core::regmap::addr_irq_force  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_irq_force )
    localparam[6:0] _e_3508 = 35;
    assign output__ = _e_3508;
endmodule


module \ferisc::core::regmap::addr_padout  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_padout )
    localparam[6:0] _e_3510 = 36;
    assign output__ = _e_3510;
endmodule


module \ferisc::core::regmap::addr_padin  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_padin )
    localparam[6:0] _e_3512 = 37;
    assign output__ = _e_3512;
endmodule


module \ferisc::core::regmap::addr_id  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_id )
    localparam[6:0] _e_3514 = 38;
    assign output__ = _e_3514;
endmodule


module \ferisc::core::regmap::addr_fdebug  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_fdebug )
    localparam[6:0] _e_3516 = 39;
    assign output__ = _e_3516;
endmodule


module \ferisc::core::regmap::id_value  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::id_value )
    localparam[31:0] _e_3518 = 32'd1179779084;
    assign output__ = _e_3518;
endmodule


module \ferisc::core::regmap::addr_imem_page  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_imem_page )
    localparam[6:0] _e_3520 = 76;
    assign output__ = _e_3520;
endmodule


module \ferisc::core::regmap::reset_imem_page  (
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::reset_imem_page )
    localparam[7:0] _e_3522 = 240;
    assign output__ = _e_3522;
endmodule


module \ferisc::core::regmap::addr_host_cfg  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_host_cfg )
    localparam[6:0] _e_3524 = 77;
    assign output__ = _e_3524;
endmodule


module \ferisc::core::regmap::addr_time  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_time )
    localparam[6:0] _e_3526 = 78;
    assign output__ = _e_3526;
endmodule


module \ferisc::core::regmap::reset_execctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::reset_execctrl )
    localparam[31:0] _e_3528 = 32'd7936;
    assign output__ = _e_3528;
endmodule


module \ferisc::core::regmap::reset_shiftctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::reset_shiftctrl )
    localparam[31:0] _e_3530 = 32'd12;
    assign output__ = _e_3530;
endmodule


module \ferisc::core::regmap::addr_txf  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_txf )
    localparam[6:0] _e_3532 = 40;
    assign output__ = _e_3532;
endmodule


module \ferisc::core::regmap::addr_rxf  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_rxf )
    localparam[6:0] _e_3534 = 44;
    assign output__ = _e_3534;
endmodule


module \ferisc::core::regmap::addr_pc  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_pc )
    localparam[6:0] _e_3536 = 64;
    assign output__ = _e_3536;
endmodule


module \ferisc::core::regmap::addr_exec  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_exec )
    localparam[6:0] _e_3538 = 68;
    assign output__ = _e_3538;
endmodule


module \ferisc::core::regmap::addr_codectrl  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_codectrl )
    localparam[6:0] _e_3540 = 72;
    assign output__ = _e_3540;
endmodule


module \ferisc::core::regmap::addr_crcpoly  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_crcpoly )
    localparam[6:0] _e_3542 = 80;
    assign output__ = _e_3542;
endmodule


module \ferisc::core::regmap::addr_config  (
        input[6:0] n_i,
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::addr_config )
    logic[6:0] \n ;
    assign \n  = n_i;
    localparam[6:0] _e_3545 = 48;
    localparam[6:0] _e_3548 = 2;
    (* src = "src/core/regmap.spade:28,53" *)
    logic[6:0] _e_3546;
    (* src = "src/core/regmap.spade:28,45" *)
    logic[6:0] _e_3544;
    assign _e_3546 = \n  << _e_3548;
    (* src = "src/core/regmap.spade:28,45" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_0 (.self_i(_e_3545), .rhs_i(_e_3546), .output__(_e_3544));
    assign output__ = _e_3544;
endmodule


module \ferisc::core::regmap::reset_crcpoly  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::regmap::reset_crcpoly )
    localparam[31:0] _e_3550 = 32'd79764919;
    assign output__ = _e_3550;
endmodule


module \ferisc::core::sm_slot::slot[2593]  (
        input clk_i,
        input[3:0] depth_i,
        input rst_i,
        input[1:0] n_i,
        input[7:0] wr_addr_i,
        input[31:0] wr_data_i,
        input rx_pop_i,
        input link_take_i,
        input enable_i,
        input restart_i,
        input[15:0] fetched_i,
        input hold_i,
        input[15:0] in_vec_i,
        input[7:0] irq_i,
        input[31:0] time_i,
        input[6:0] rd_addr_i,
        output[397:0] output__
    );
    `COCOTB_CODE( ferisc::core::sm_slot::slot[2593] )
    logic \clk ;
    assign \clk  = clk_i;
    logic[3:0] \depth ;
    assign \depth  = depth_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic[1:0] \n ;
    assign \n  = n_i;
    logic[7:0] \wr_addr ;
    assign \wr_addr  = wr_addr_i;
    logic[31:0] \wr_data ;
    assign \wr_data  = wr_data_i;
    logic \rx_pop ;
    assign \rx_pop  = rx_pop_i;
    logic \link_take ;
    assign \link_take  = link_take_i;
    logic \enable ;
    assign \enable  = enable_i;
    logic \restart ;
    assign \restart  = restart_i;
    logic[15:0] \fetched ;
    assign \fetched  = fetched_i;
    logic \hold ;
    assign \hold  = hold_i;
    logic[15:0] \in_vec ;
    assign \in_vec  = in_vec_i;
    logic[7:0] \irq ;
    assign \irq  = irq_i;
    logic[31:0] \time ;
    assign \time  = time_i;
    logic[6:0] \rd_addr ;
    assign \rd_addr  = rd_addr_i;
    logic[6:0] \n7 ;
    (* src = "src/core/sm_slot.spade:59,29" *)
    logic[6:0] \cfg_base ;
    localparam[31:0] _e_3561 = 32'd0;
    (* src = "src/core/sm_slot.spade:61,23" *)
    logic[7:0] _e_3565;
    (* src = "src/core/sm_slot.spade:61,12" *)
    logic _e_3563;
    localparam[31:0] _e_3570 = 32'd16777215;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27143;
    logic[31:0] _e_3568;
    (* src = "src/core/sm_slot.spade:61,9" *)
    logic[31:0] _e_3562;
    (* src = "src/core/sm_slot.spade:60,14" *)
    reg[31:0] \clkdiv ;
    (* src = "src/core/sm_slot.spade:62,44" *)
    logic[31:0] _e_3576;
    localparam[6:0] _e_3583 = 1;
    (* src = "src/core/sm_slot.spade:63,28" *)
    logic[6:0] _e_3581;
    (* src = "src/core/sm_slot.spade:63,23" *)
    logic[7:0] _e_3580;
    (* src = "src/core/sm_slot.spade:63,12" *)
    logic _e_3578;
    localparam[31:0] _e_3587 = 32'd4194303;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27151;
    logic[31:0] _e_27150;
    (* src = "src/core/sm_slot.spade:63,9" *)
    logic[31:0] _e_3577;
    (* src = "src/core/sm_slot.spade:62,14" *)
    reg[31:0] \execctrl ;
    (* src = "src/core/sm_slot.spade:64,45" *)
    logic[31:0] _e_3593;
    localparam[6:0] _e_3600 = 2;
    (* src = "src/core/sm_slot.spade:65,28" *)
    logic[6:0] _e_3598;
    (* src = "src/core/sm_slot.spade:65,23" *)
    logic[7:0] _e_3597;
    (* src = "src/core/sm_slot.spade:65,12" *)
    logic _e_3595;
    localparam[31:0] _e_3604 = 32'd2039679;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27159;
    logic[31:0] _e_3602;
    (* src = "src/core/sm_slot.spade:65,9" *)
    logic[31:0] _e_3594;
    (* src = "src/core/sm_slot.spade:64,14" *)
    reg[31:0] \shiftctrl ;
    localparam[31:0] _e_3610 = 32'd0;
    localparam[6:0] _e_3617 = 3;
    (* src = "src/core/sm_slot.spade:67,28" *)
    logic[6:0] _e_3615;
    (* src = "src/core/sm_slot.spade:67,23" *)
    logic[7:0] _e_3614;
    (* src = "src/core/sm_slot.spade:67,12" *)
    logic _e_3612;
    localparam[31:0] _e_3621 = 32'd260046847;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27167;
    logic[31:0] _e_3619;
    (* src = "src/core/sm_slot.spade:67,9" *)
    logic[31:0] _e_3611;
    (* src = "src/core/sm_slot.spade:66,14" *)
    reg[31:0] \pinctrl ;
    localparam[31:0] _e_3627 = 32'd0;
    (* src = "src/core/sm_slot.spade:70,28" *)
    logic[6:0] _e_3633;
    (* src = "src/core/sm_slot.spade:70,28" *)
    logic[6:0] _e_3632;
    (* src = "src/core/sm_slot.spade:70,23" *)
    logic[7:0] _e_3631;
    (* src = "src/core/sm_slot.spade:70,12" *)
    logic _e_3629;
    localparam[31:0] _e_3638 = 32'd16383;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27175;
    logic[31:0] _e_27174;
    (* src = "src/core/sm_slot.spade:70,9" *)
    logic[31:0] _e_3628;
    (* src = "src/core/sm_slot.spade:69,14" *)
    reg[31:0] \codectrl ;
    (* src = "src/core/sm_slot.spade:72,43" *)
    logic[31:0] _e_3644;
    (* src = "src/core/sm_slot.spade:73,28" *)
    logic[6:0] _e_3650;
    (* src = "src/core/sm_slot.spade:73,28" *)
    logic[6:0] _e_3649;
    (* src = "src/core/sm_slot.spade:73,23" *)
    logic[7:0] _e_3648;
    (* src = "src/core/sm_slot.spade:73,12" *)
    logic _e_3646;
    (* src = "src/core/sm_slot.spade:73,9" *)
    logic[31:0] _e_3645;
    (* src = "src/core/sm_slot.spade:72,14" *)
    reg[31:0] \crcpoly ;
    (* src = "src/core/sm_slot.spade:77,41" *)
    logic[6:0] _e_3661;
    (* src = "src/core/sm_slot.spade:77,41" *)
    logic[6:0] _e_3660;
    (* src = "src/core/sm_slot.spade:77,36" *)
    logic[7:0] _e_3659;
    (* src = "src/core/sm_slot.spade:77,25" *)
    logic _e_3657;
    (* src = "src/core/sm_slot.spade:77,67" *)
    logic[15:0] _e_3665;
    (* src = "src/core/sm_slot.spade:77,62" *)
    logic[16:0] _e_3664;
    (* src = "src/core/sm_slot.spade:77,92" *)
    logic[16:0] _e_3668;
    (* src = "src/core/sm_slot.spade:77,22" *)
    logic[16:0] \exec_write ;
    (* src = "src/core/sm_slot.spade:78,56" *)
    logic[16:0] _e_3673;
    (* src = "src/core/sm_slot.spade:80,13" *)
    logic[15:0] \i ;
    logic _e_7208;
    localparam[0:0] _e_7209 = 1;
    logic _e_7210;
    (* src = "src/core/sm_slot.spade:80,24" *)
    logic[16:0] _e_3678;
    logic _e_7212;
    (* src = "src/core/sm_slot.spade:81,24" *)
    logic _e_3683;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27182;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27183;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27181;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3682;
    (* src = "src/core/sm_slot.spade:81,56" *)
    logic[16:0] _e_3687;
    (* src = "src/core/sm_slot.spade:81,21" *)
    logic[16:0] _e_3681;
    (* src = "src/core/sm_slot.spade:79,9" *)
    logic[16:0] _e_3674;
    (* src = "src/core/sm_slot.spade:78,14" *)
    reg[16:0] \exec_pending ;
    localparam[31:0] _e_3692 = 32'd4;
    (* src = "src/core/sm_slot.spade:85,19" *)
    logic \tx_link ;
    localparam[31:0] _e_3696 = 32'd5;
    (* src = "src/core/sm_slot.spade:86,27" *)
    logic[1:0] \tx_src ;
    (* src = "src/core/sm_slot.spade:88,24" *)
    logic[32:0] _e_3704;
    (* src = "src/core/sm_slot.spade:88,47" *)
    logic[32:0] _e_3707;
    (* src = "src/core/sm_slot.spade:88,9" *)
    logic[32:0] _e_3701;
    (* src = "src/core/sm_slot.spade:89,31" *)
    logic[6:0] _e_3713;
    (* src = "src/core/sm_slot.spade:89,31" *)
    logic[6:0] _e_3712;
    (* src = "src/core/sm_slot.spade:89,26" *)
    logic[7:0] _e_3711;
    (* src = "src/core/sm_slot.spade:89,15" *)
    logic _e_3709;
    (* src = "src/core/sm_slot.spade:90,9" *)
    logic[32:0] _e_3716;
    (* src = "src/core/sm_slot.spade:92,9" *)
    logic[32:0] _e_3719;
    (* src = "src/core/sm_slot.spade:89,12" *)
    logic[32:0] _e_3708;
    (* src = "src/core/sm_slot.spade:87,19" *)
    logic[32:0] \tx_push ;
    (* src = "src/core/sm_slot.spade:94,73" *)
    logic _e_3727;
    (* src = "src/core/sm_slot.spade:94,14" *)
    logic[33:0] \tx ;
    (* src = "src/core/sm_slot.spade:95,64" *)
    logic[32:0] _e_3735;
    (* src = "src/core/sm_slot.spade:95,14" *)
    logic[33:0] \rx ;
    (* src = "src/core/sm_slot.spade:97,15" *)
    logic[166:0] \cfg ;
    (* src = "src/core/sm_slot.spade:107,18" *)
    logic[31:0] _e_3760;
    (* src = "src/core/sm_slot.spade:108,19" *)
    logic _e_3762;
    (* src = "src/core/sm_slot.spade:109,18" *)
    logic _e_3764;
    (* src = "src/core/sm_slot.spade:98,41" *)
    logic[125:0] _e_3751;
    (* src = "src/core/sm_slot.spade:98,18" *)
    logic[134:0] \sm_out ;
    (* src = "src/core/sm_slot.spade:112,28" *)
    logic[6:0] _e_3771;
    (* src = "src/core/sm_slot.spade:112,28" *)
    logic[6:0] _e_3770;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3768;
    (* src = "src/core/sm_slot.spade:113,9" *)
    logic[31:0] _e_3774;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3777;
    localparam[6:0] _e_3787 = 1;
    (* src = "src/core/sm_slot.spade:116,26" *)
    logic[6:0] _e_3785;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27194;
    localparam[6:0] _e_3795 = 2;
    (* src = "src/core/sm_slot.spade:118,26" *)
    logic[6:0] _e_3793;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3791;
    localparam[6:0] _e_3803 = 3;
    (* src = "src/core/sm_slot.spade:120,26" *)
    logic[6:0] _e_3801;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27198;
    (* src = "src/core/sm_slot.spade:122,26" *)
    logic[6:0] _e_3810;
    (* src = "src/core/sm_slot.spade:122,26" *)
    logic[6:0] _e_3809;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3807;
    (* src = "src/core/sm_slot.spade:123,14" *)
    logic[7:0] _e_3814;
    logic[31:0] _e_3813;
    (* src = "src/core/sm_slot.spade:124,26" *)
    logic[6:0] _e_3820;
    (* src = "src/core/sm_slot.spade:124,26" *)
    logic[6:0] _e_3819;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27202;
    (* src = "src/core/sm_slot.spade:126,26" *)
    logic[6:0] _e_3828;
    (* src = "src/core/sm_slot.spade:126,26" *)
    logic[6:0] _e_3827;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3825;
    localparam[31:0] _e_3833 = 32'd0;
    (* src = "src/core/sm_slot.spade:126,12" *)
    logic[31:0] _e_3824;
    (* src = "src/core/sm_slot.spade:124,12" *)
    logic[31:0] _e_3816;
    (* src = "src/core/sm_slot.spade:122,12" *)
    logic[31:0] _e_3806;
    (* src = "src/core/sm_slot.spade:120,12" *)
    logic[31:0] _e_3798;
    (* src = "src/core/sm_slot.spade:118,12" *)
    logic[31:0] _e_3790;
    (* src = "src/core/sm_slot.spade:116,12" *)
    logic[31:0] _e_3782;
    (* src = "src/core/sm_slot.spade:114,12" *)
    logic[31:0] _e_3776;
    (* src = "src/core/sm_slot.spade:112,14" *)
    logic[31:0] \rd ;
    (* src = "src/core/sm_slot.spade:132,5" *)
    logic[397:0] _e_3835;
    assign \n7  = {5'b0, \n };
    (* src = "src/core/sm_slot.spade:59,29" *)
    
    \ferisc::core::regmap::addr_config  \addr_config_0 (.n_i(\n7 ), .output__(\cfg_base ));
    assign _e_3565 = {1'd1, \cfg_base };
    (* src = "src/core/sm_slot.spade:61,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_3565), .output__(_e_3563));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_3570;
    assign _e_27143 = \lhs  & \rhs ;
    assign _e_3568 = _e_27143;
    assign _e_3562 = _e_3563 ? _e_3568 : \clkdiv ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \clkdiv  <= _e_3561;
        end
        else begin
            \clkdiv  <= _e_3562;
        end
    end
    (* src = "src/core/sm_slot.spade:62,44" *)
    
    \ferisc::core::regmap::reset_execctrl  \reset_execctrl_0 (.output__(_e_3576));
    (* src = "src/core/sm_slot.spade:63,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_0 (.self_i(\cfg_base ), .rhs_i(_e_3583), .output__(_e_3581));
    assign _e_3580 = {1'd1, _e_3581};
    (* src = "src/core/sm_slot.spade:63,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_3580), .output__(_e_3578));
    assign lhs_n1 = \wr_data ;
    assign rhs_n1 = _e_3587;
    assign _e_27151 = lhs_n1 & rhs_n1;
    assign _e_27150 = _e_27151;
    assign _e_3577 = _e_3578 ? _e_27150 : \execctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \execctrl  <= _e_3576;
        end
        else begin
            \execctrl  <= _e_3577;
        end
    end
    (* src = "src/core/sm_slot.spade:64,45" *)
    
    \ferisc::core::regmap::reset_shiftctrl  \reset_shiftctrl_0 (.output__(_e_3593));
    (* src = "src/core/sm_slot.spade:65,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_1 (.self_i(\cfg_base ), .rhs_i(_e_3600), .output__(_e_3598));
    assign _e_3597 = {1'd1, _e_3598};
    (* src = "src/core/sm_slot.spade:65,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_3597), .output__(_e_3595));
    assign lhs_n2 = \wr_data ;
    assign rhs_n2 = _e_3604;
    assign _e_27159 = lhs_n2 & rhs_n2;
    assign _e_3602 = _e_27159;
    assign _e_3594 = _e_3595 ? _e_3602 : \shiftctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \shiftctrl  <= _e_3593;
        end
        else begin
            \shiftctrl  <= _e_3594;
        end
    end
    (* src = "src/core/sm_slot.spade:67,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_2 (.self_i(\cfg_base ), .rhs_i(_e_3617), .output__(_e_3615));
    assign _e_3614 = {1'd1, _e_3615};
    (* src = "src/core/sm_slot.spade:67,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_3 (.self_i(\wr_addr ), .rhs_i(_e_3614), .output__(_e_3612));
    assign lhs_n3 = \wr_data ;
    assign rhs_n3 = _e_3621;
    assign _e_27167 = lhs_n3 & rhs_n3;
    assign _e_3619 = _e_27167;
    assign _e_3611 = _e_3612 ? _e_3619 : \pinctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pinctrl  <= _e_3610;
        end
        else begin
            \pinctrl  <= _e_3611;
        end
    end
    (* src = "src/core/sm_slot.spade:70,28" *)
    
    \ferisc::core::regmap::addr_codectrl  \addr_codectrl_0 (.output__(_e_3633));
    (* src = "src/core/sm_slot.spade:70,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_3 (.self_i(_e_3633), .rhs_i(\n7 ), .output__(_e_3632));
    assign _e_3631 = {1'd1, _e_3632};
    (* src = "src/core/sm_slot.spade:70,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_4 (.self_i(\wr_addr ), .rhs_i(_e_3631), .output__(_e_3629));
    assign lhs_n4 = \wr_data ;
    assign rhs_n4 = _e_3638;
    assign _e_27175 = lhs_n4 & rhs_n4;
    assign _e_27174 = _e_27175;
    assign _e_3628 = _e_3629 ? _e_27174 : \codectrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \codectrl  <= _e_3627;
        end
        else begin
            \codectrl  <= _e_3628;
        end
    end
    (* src = "src/core/sm_slot.spade:72,43" *)
    
    \ferisc::core::regmap::reset_crcpoly  \reset_crcpoly_0 (.output__(_e_3644));
    (* src = "src/core/sm_slot.spade:73,28" *)
    
    \ferisc::core::regmap::addr_crcpoly  \addr_crcpoly_0 (.output__(_e_3650));
    (* src = "src/core/sm_slot.spade:73,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_4 (.self_i(_e_3650), .rhs_i(\n7 ), .output__(_e_3649));
    assign _e_3648 = {1'd1, _e_3649};
    (* src = "src/core/sm_slot.spade:73,12" *)
    
    \std::option::impl#42::eq[2590]  \eq_5 (.self_i(\wr_addr ), .rhs_i(_e_3648), .output__(_e_3646));
    assign _e_3645 = _e_3646 ? \wr_data  : \crcpoly ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crcpoly  <= _e_3644;
        end
        else begin
            \crcpoly  <= _e_3645;
        end
    end
    (* src = "src/core/sm_slot.spade:77,41" *)
    
    \ferisc::core::regmap::addr_exec  \addr_exec_0 (.output__(_e_3661));
    (* src = "src/core/sm_slot.spade:77,41" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_5 (.self_i(_e_3661), .rhs_i(\n7 ), .output__(_e_3660));
    assign _e_3659 = {1'd1, _e_3660};
    (* src = "src/core/sm_slot.spade:77,25" *)
    
    \std::option::impl#42::eq[2590]  \eq_6 (.self_i(\wr_addr ), .rhs_i(_e_3659), .output__(_e_3657));
    assign _e_3665 = \wr_data [15:0];
    assign _e_3664 = {1'd1, _e_3665};
    assign _e_3668 = {1'd0, 16'bX};
    assign \exec_write  = _e_3657 ? _e_3664 : _e_3668;
    assign _e_3673 = {1'd0, 16'bX};
    assign \i  = \exec_write [15:0];
    assign _e_7208 = \exec_write [16] == 1'd1;
    assign _e_7210 = _e_7208 && _e_7209;
    assign _e_3678 = {1'd1, \i };
    assign _e_7212 = \exec_write [16] == 1'd0;
    assign _e_3683 = \sm_out [3];
    assign _e_27182 = {_e_3683};
    assign _e_27183 = {\restart };
    assign _e_27181 = _e_27182 | _e_27183;
    assign _e_3682 = _e_27181;
    assign _e_3687 = {1'd0, 16'bX};
    assign _e_3681 = _e_3682 ? _e_3687 : \exec_pending ;
    always_comb begin
        priority casez ({_e_7210, _e_7212})
            2'b1?: _e_3674 = _e_3678;
            2'b01: _e_3674 = _e_3681;
            2'b?: _e_3674 = 17'dx;
        endcase
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \exec_pending  <= _e_3673;
        end
        else begin
            \exec_pending  <= _e_3674;
        end
    end
    (* src = "src/core/sm_slot.spade:85,19" *)
    
    \ferisc::bits::flag  \flag_0 (.v_i(\shiftctrl ), .b_i(_e_3692), .output__(\tx_link ));
    (* src = "src/core/sm_slot.spade:86,27" *)
    
    \ferisc::bits::field[2636]  \field_0 (.v_i(\shiftctrl ), .lsb_i(_e_3696), .output__(\tx_src ));
    assign _e_3704 = {1'd1, \wr_data };
    assign _e_3707 = {1'd0, 32'bX};
    assign _e_3701 = \link_take  ? _e_3704 : _e_3707;
    (* src = "src/core/sm_slot.spade:89,31" *)
    
    \ferisc::core::regmap::addr_txf  \addr_txf_0 (.output__(_e_3713));
    (* src = "src/core/sm_slot.spade:89,31" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_6 (.self_i(_e_3713), .rhs_i(\n7 ), .output__(_e_3712));
    assign _e_3711 = {1'd1, _e_3712};
    (* src = "src/core/sm_slot.spade:89,15" *)
    
    \std::option::impl#42::eq[2590]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_3711), .output__(_e_3709));
    assign _e_3716 = {1'd1, \wr_data };
    assign _e_3719 = {1'd0, 32'bX};
    assign _e_3708 = _e_3709 ? _e_3716 : _e_3719;
    assign \tx_push  = \tx_link  ? _e_3701 : _e_3708;
    assign _e_3727 = \sm_out [53];
    (* src = "src/core/sm_slot.spade:94,14" *)
    
    \ferisc::fifo::fifo_held[2637]  \fifo_held_0 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(\tx_push ), .pop_i(_e_3727), .output__(\tx ));
    assign _e_3735 = \sm_out [52:20];
    (* src = "src/core/sm_slot.spade:95,14" *)
    
    \ferisc::fifo::fifo_held[2637]  \fifo_held_1 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(_e_3735), .pop_i(\rx_pop ), .output__(\rx ));
    (* src = "src/core/sm_slot.spade:97,15" *)
    
    \ferisc::sm::config::decode_config  \decode_config_0 (.clkdiv_i(\clkdiv ), .execctrl_i(\execctrl ), .shiftctrl_i(\shiftctrl ), .pinctrl_i(\pinctrl ), .codectrl_i(\codectrl ), .crcpoly_i(\crcpoly ), .output__(\cfg ));
    assign _e_3760 = \tx [33:2];
    assign _e_3762 = \tx [1];
    assign _e_3764 = \rx [0];
    assign _e_3751 = {\time , \enable , \restart , \fetched , \hold , \exec_pending , \in_vec , \irq , _e_3760, _e_3762, _e_3764};
    (* src = "src/core/sm_slot.spade:98,18" *)
    
    \ferisc::sm::sm  \sm_0 (.clk_i(\clk ), .rst_i(\rst ), .cfg_i(\cfg ), .i_i(_e_3751), .output__(\sm_out ));
    (* src = "src/core/sm_slot.spade:112,28" *)
    
    \ferisc::core::regmap::addr_rxf  \addr_rxf_0 (.output__(_e_3771));
    (* src = "src/core/sm_slot.spade:112,28" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_7 (.self_i(_e_3771), .rhs_i(\n7 ), .output__(_e_3770));
    assign _e_3768 = \rd_addr  == _e_3770;
    (* src = "src/core/sm_slot.spade:113,9" *)
    
    \ferisc::core::sm_slot::rx_word  \rx_word_0 (.f_i(\rx ), .output__(_e_3774));
    assign _e_3777 = \rd_addr  == \cfg_base ;
    (* src = "src/core/sm_slot.spade:116,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_8 (.self_i(\cfg_base ), .rhs_i(_e_3787), .output__(_e_3785));
    assign _e_27194 = \rd_addr  == _e_3785;
    (* src = "src/core/sm_slot.spade:118,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_9 (.self_i(\cfg_base ), .rhs_i(_e_3795), .output__(_e_3793));
    assign _e_3791 = \rd_addr  == _e_3793;
    (* src = "src/core/sm_slot.spade:120,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_10 (.self_i(\cfg_base ), .rhs_i(_e_3803), .output__(_e_3801));
    assign _e_27198 = \rd_addr  == _e_3801;
    (* src = "src/core/sm_slot.spade:122,26" *)
    
    \ferisc::core::regmap::addr_pc  \addr_pc_0 (.output__(_e_3810));
    (* src = "src/core/sm_slot.spade:122,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_11 (.self_i(_e_3810), .rhs_i(\n7 ), .output__(_e_3809));
    assign _e_3807 = \rd_addr  == _e_3809;
    assign _e_3814 = \sm_out [133:126];
    assign _e_3813 = {24'b0, _e_3814};
    (* src = "src/core/sm_slot.spade:124,26" *)
    
    \ferisc::core::regmap::addr_codectrl  \addr_codectrl_1 (.output__(_e_3820));
    (* src = "src/core/sm_slot.spade:124,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_12 (.self_i(_e_3820), .rhs_i(\n7 ), .output__(_e_3819));
    assign _e_27202 = \rd_addr  == _e_3819;
    (* src = "src/core/sm_slot.spade:126,26" *)
    
    \ferisc::core::regmap::addr_crcpoly  \addr_crcpoly_1 (.output__(_e_3828));
    (* src = "src/core/sm_slot.spade:126,26" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_13 (.self_i(_e_3828), .rhs_i(\n7 ), .output__(_e_3827));
    assign _e_3825 = \rd_addr  == _e_3827;
    assign _e_3824 = _e_3825 ? \crcpoly  : _e_3833;
    assign _e_3816 = _e_27202 ? \codectrl  : _e_3824;
    assign _e_3806 = _e_3807 ? _e_3813 : _e_3816;
    assign _e_3798 = _e_27198 ? \pinctrl  : _e_3806;
    assign _e_3790 = _e_3791 ? \shiftctrl  : _e_3798;
    assign _e_3782 = _e_27194 ? \execctrl  : _e_3790;
    assign _e_3776 = _e_3777 ? \clkdiv  : _e_3782;
    assign \rd  = _e_3768 ? _e_3774 : _e_3776;
    assign _e_3835 = {\sm_out , \tx , \rx , \clkdiv , \execctrl , \shiftctrl , \pinctrl , \codectrl , \rd , \tx_link , \tx_src };
    assign output__ = _e_3835;
endmodule


module \ferisc::core::sm_slot::rx_word  (
        input[33:0] f_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::sm_slot::rx_word )
    logic[33:0] \f ;
    assign \f  = f_i;
    (* src = "src/core/sm_slot.spade:139,8" *)
    logic _e_3849;
    localparam[31:0] _e_3852 = 32'd0;
    (* src = "src/core/sm_slot.spade:139,32" *)
    logic[31:0] _e_3854;
    (* src = "src/core/sm_slot.spade:139,5" *)
    logic[31:0] _e_3848;
    assign _e_3849 = \f [1];
    assign _e_3854 = \f [33:2];
    assign _e_3848 = _e_3849 ? _e_3852 : _e_3854;
    assign output__ = _e_3848;
endmodule


module \ferisc::host::is_fifo_addr  (
        input[6:0] addr_i,
        output output__
    );
    `COCOTB_CODE( ferisc::host::is_fifo_addr )
    logic[6:0] \addr ;
    assign \addr  = addr_i;
    localparam[6:0] _e_3860 = 40;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_3858;
    localparam[6:0] _e_3863 = 48;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_3861;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27212;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27213;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27211;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27210;
    assign _e_3858 = \addr  >= _e_3860;
    assign _e_3861 = \addr  < _e_3863;
    assign _e_27212 = {_e_3858};
    assign _e_27213 = {_e_3861};
    assign _e_27211 = _e_27212 & _e_27213;
    assign _e_27210 = _e_27211;
    assign output__ = _e_27210;
endmodule


module \ferisc::host::toggle_event  (
        input clk_i,
        input rst_i,
        input toggle_i,
        output output__
    );
    `COCOTB_CODE( ferisc::host::toggle_event )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic \toggle ;
    assign \toggle  = toggle_i;
    localparam[0:0] _e_3868 = 0;
    (* src = "src/host.spade:45,14" *)
    reg \meta ;
    localparam[0:0] _e_3873 = 0;
    (* src = "src/host.spade:46,14" *)
    reg \level ;
    localparam[0:0] _e_3878 = 0;
    (* src = "src/host.spade:47,14" *)
    reg \seen ;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_27220;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \meta  <= _e_3868;
        end
        else begin
            \meta  <= \toggle ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \level  <= _e_3873;
        end
        else begin
            \level  <= \meta ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \seen  <= _e_3878;
        end
        else begin
            \seen  <= \level ;
        end
    end
    assign _e_27220 = \level  != \seen ;
    assign output__ = _e_27220;
endmodule


module \ferisc::host::host_spi  (
        input clk_i,
        input rst_i,
        input sck_i,
        input csn_i,
        input[3:0] din_i,
        input quad_i,
        input[31:0] rd_data_i,
        output[67:0] output__
    );
    `COCOTB_CODE( ferisc::host::host_spi )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic \sck ;
    assign \sck  = sck_i;
    logic \csn ;
    assign \csn  = csn_i;
    logic[3:0] \din ;
    assign \din  = din_i;
    logic \quad ;
    assign \quad  = quad_i;
    logic[31:0] \rd_data ;
    assign \rd_data  = rd_data_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_27224;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_27225_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_27223;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_27223_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] \dout_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27230;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27231_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27229;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27229_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \cmd_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27236;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27237_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27235;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27235_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \wr_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27242;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27243_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27241;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_27241_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \take_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_27248;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_27249_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_27247;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_27247_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] \cmd_w_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27254;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27255_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27253;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27253_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] \wr_data_w_mut ;
    (* src = "src/host.spade:78,29" *)
    logic[7:0] \cmd ;
    (* src = "src/host.spade:79,34" *)
    logic[31:0] \wr_data ;
    (* src = "src/host.spade:80,29" *)
    logic[6:0] \cmd_addr ;
    localparam[7:0] _e_3922 = 7;
    (* src = "src/host.spade:81,21" *)
    logic[7:0] _e_3920;
    localparam[7:0] _e_3923 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \cmd_write ;
    (* src = "src/host.spade:83,54" *)
    logic _e_3928;
    (* src = "src/host.spade:83,21" *)
    logic \commanded ;
    (* src = "src/host.spade:84,52" *)
    logic _e_3934;
    (* src = "src/host.spade:84,19" *)
    logic \written ;
    (* src = "src/host.spade:85,50" *)
    logic _e_3940;
    (* src = "src/host.spade:85,17" *)
    logic \taken ;
    (* src = "src/host.spade:88,24" *)
    logic _e_3944;
    localparam[6:0] _e_3951 = 1;
    (* src = "src/host.spade:88,59" *)
    logic[6:0] _e_3949;
    (* src = "src/host.spade:88,21" *)
    logic[6:0] \next_addr ;
    localparam[6:0] _e_3956 = 0;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27262;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27263;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27261;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3962;
    (* src = "src/host.spade:90,40" *)
    logic[6:0] _e_3961;
    (* src = "src/host.spade:90,9" *)
    logic[6:0] _e_3957;
    (* src = "src/host.spade:89,14" *)
    reg[6:0] \addr ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27272;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27271;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_3971;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27280;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27281;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27279;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \read_first ;
    localparam[0:0] _e_3977 = 0;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27290;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27291;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27289;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3978;
    (* src = "src/host.spade:95,14" *)
    reg \load ;
    localparam[31:0] _e_3984 = 32'd0;
    (* src = "src/host.spade:96,51" *)
    logic[31:0] _e_3985;
    (* src = "src/host.spade:96,14" *)
    reg[31:0] \rd_hold ;
    (* src = "src/host.spade:100,34" *)
    logic[38:0] _e_3997;
    (* src = "src/host.spade:100,29" *)
    logic[39:0] _e_3996;
    (* src = "src/host.spade:100,60" *)
    logic[39:0] _e_4001;
    (* src = "src/host.spade:100,16" *)
    logic[39:0] _e_3993;
    (* src = "src/host.spade:102,13" *)
    logic[7:0] _e_4005;
    (* src = "src/host.spade:104,13" *)
    logic[7:0] _e_4010;
    (* src = "src/host.spade:106,13" *)
    logic[7:0] _e_4013;
    (* src = "src/host.spade:103,16" *)
    logic[7:0] _e_4007;
    (* src = "src/host.spade:101,19" *)
    logic[7:0] _e_4002;
    (* src = "src/host.spade:109,31" *)
    logic[7:0] _e_4018;
    (* src = "src/host.spade:109,51" *)
    logic[7:0] _e_4021;
    (* src = "src/host.spade:109,20" *)
    logic[7:0] _e_4015;
    (* src = "src/host.spade:110,20" *)
    logic[3:0] _e_4022;
    (* src = "src/host.spade:98,5" *)
    logic[67:0] _e_3991;
    
    assign _e_27224 = _e_27225_mut;
    assign _e_27223 = {_e_27224};
    assign {_e_27225_mut} = _e_27223_mut;
    assign _e_27223_mut[3:0] = \dout_mut ;
    
    assign _e_27230 = _e_27231_mut;
    assign _e_27229 = {_e_27230};
    assign {_e_27231_mut} = _e_27229_mut;
    assign _e_27229_mut = \cmd_t_mut ;
    
    assign _e_27236 = _e_27237_mut;
    assign _e_27235 = {_e_27236};
    assign {_e_27237_mut} = _e_27235_mut;
    assign _e_27235_mut = \wr_t_mut ;
    
    assign _e_27242 = _e_27243_mut;
    assign _e_27241 = {_e_27242};
    assign {_e_27243_mut} = _e_27241_mut;
    assign _e_27241_mut = \take_t_mut ;
    
    assign _e_27248 = _e_27249_mut;
    assign _e_27247 = {_e_27248};
    assign {_e_27249_mut} = _e_27247_mut;
    assign _e_27247_mut[7:0] = \cmd_w_mut ;
    
    assign _e_27254 = _e_27255_mut;
    assign _e_27253 = {_e_27254};
    assign {_e_27255_mut} = _e_27253_mut;
    assign _e_27253_mut[31:0] = \wr_data_w_mut ;
    (* src = "src/host.spade:75,13" *)
    
    ferisc_spi_front \ferisc_spi_front_0 (.sck(\sck ), .csn(\csn ), .rst(\rst ), .din(\din ), .quad(\quad ), .rd_data(\rd_hold ), .dout(\dout_mut ), .cmd_t(\cmd_t_mut ), .wr_t(\wr_t_mut ), .take_t(\take_t_mut ), .cmd(\cmd_w_mut ), .wr_data(\wr_data_w_mut ));
    assign \cmd  = \cmd_w_mut ;
    assign \wr_data  = \wr_data_w_mut ;
    assign \cmd_addr  = \cmd [6:0];
    assign _e_3920 = \cmd  >> _e_3922;
    assign \cmd_write  = _e_3920 == _e_3923;
    assign _e_3928 = \cmd_t_mut ;
    (* src = "src/host.spade:83,21" *)
    
    \ferisc::host::toggle_event  \toggle_event_0 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_3928), .output__(\commanded ));
    assign _e_3934 = \wr_t_mut ;
    (* src = "src/host.spade:84,19" *)
    
    \ferisc::host::toggle_event  \toggle_event_1 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_3934), .output__(\written ));
    assign _e_3940 = \take_t_mut ;
    (* src = "src/host.spade:85,17" *)
    
    \ferisc::host::toggle_event  \toggle_event_2 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_3940), .output__(\taken ));
    (* src = "src/host.spade:88,24" *)
    
    \ferisc::host::is_fifo_addr  \is_fifo_addr_0 (.addr_i(\addr ), .output__(_e_3944));
    (* src = "src/host.spade:88,59" *)
    
    \core::ops::impl#79::wrapping_add[2594]  \wrapping_add_0 (.self_i(\addr ), .rhs_i(_e_3951), .output__(_e_3949));
    assign \next_addr  = _e_3944 ? \addr  : _e_3949;
    assign _e_27262 = {\written };
    assign _e_27263 = {\taken };
    assign _e_27261 = _e_27262 | _e_27263;
    assign _e_3962 = _e_27261;
    assign _e_3961 = _e_3962 ? \next_addr  : \addr ;
    assign _e_3957 = \commanded  ? \cmd_addr  : _e_3961;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \addr  <= _e_3956;
        end
        else begin
            \addr  <= _e_3957;
        end
    end
    assign _e_27272 = {\cmd_write };
    assign _e_27271 = ~_e_27272;
    assign _e_3971 = _e_27271;
    assign _e_27280 = {\commanded };
    assign _e_27281 = {_e_3971};
    assign _e_27279 = _e_27280 & _e_27281;
    assign \read_first  = _e_27279;
    assign _e_27290 = {\read_first };
    assign _e_27291 = {\taken };
    assign _e_27289 = _e_27290 | _e_27291;
    assign _e_3978 = _e_27289;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \load  <= _e_3977;
        end
        else begin
            \load  <= _e_3978;
        end
    end
    assign _e_3985 = \load  ? \rd_data  : \rd_hold ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \rd_hold  <= _e_3984;
        end
        else begin
            \rd_hold  <= _e_3985;
        end
    end
    assign _e_3997 = {\addr , \wr_data };
    assign _e_3996 = {1'd1, _e_3997};
    assign _e_4001 = {1'd0, 39'bX};
    assign _e_3993 = \written  ? _e_3996 : _e_4001;
    assign _e_4005 = {1'd1, \cmd_addr };
    assign _e_4010 = {1'd1, \next_addr };
    assign _e_4013 = {1'd0, 7'bX};
    assign _e_4007 = \taken  ? _e_4010 : _e_4013;
    assign _e_4002 = \read_first  ? _e_4005 : _e_4007;
    assign _e_4018 = {1'd1, \addr };
    assign _e_4021 = {1'd0, 7'bX};
    assign _e_4015 = \taken  ? _e_4018 : _e_4021;
    assign _e_4022 = \dout_mut ;
    assign _e_3991 = {\addr , _e_3993, _e_4002, \load , _e_4015, _e_4022};
    assign output__ = _e_3991;
endmodule


module \ferisc::fifo::fifo_held[2637]  (
        input clk_i,
        input rst_i,
        input[3:0] depth_i,
        input flush_i,
        input[32:0] push_i,
        input pop_i,
        output[33:0] output__
    );
    `COCOTB_CODE( ferisc::fifo::fifo_held[2637] )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic[3:0] \depth ;
    assign \depth  = depth_i;
    logic \flush ;
    assign \flush  = flush_i;
    logic[32:0] \push ;
    assign \push  = push_i;
    logic \pop ;
    assign \pop  = pop_i;
    (* src = "src/fifo.spade:27,17" *)
    logic[3:0] \count ;
    localparam[3:0] _e_4031 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \empty ;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \full ;
    (* src = "src/fifo.spade:32,9" *)
    logic[31:0] \_ ;
    logic _e_7254;
    localparam[0:0] _e_7255 = 1;
    logic _e_7256;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27304;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27303;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27302;
    logic _e_7258;
    localparam[0:0] _e_4044 = 0;
    (* src = "src/fifo.spade:31,19" *)
    logic \do_push ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27312;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27311;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4048;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27320;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27321;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27319;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \do_pop ;
    (* src = "src/fifo.spade:37,29" *)
    logic[2:0] \wr_addr ;
    (* src = "src/fifo.spade:38,29" *)
    logic[2:0] \rd_addr ;
    localparam[3:0] _e_4060 = 0;
    localparam[3:0] _e_4066 = 1;
    (* src = "src/fifo.spade:41,54" *)
    logic[3:0] _e_4064;
    (* src = "src/fifo.spade:41,41" *)
    logic[3:0] _e_4061;
    (* src = "src/fifo.spade:41,19" *)
    logic[3:0] \wr_next ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27330;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27329;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27328;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27338;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27339;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27337;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4072;
    localparam[3:0] _e_4080 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_27349;
    logic[3:0] _e_27348;
    localparam[3:0] _e_4081 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4077;
    localparam[31:0] _e_4084 = 32'd0;
    (* src = "src/fifo.spade:43,66" *)
    logic[31:0] _e_4082;
    (* src = "src/fifo.spade:42,30" *)
    logic[255:0] \mem ;
    (* src = "src/fifo.spade:46,16" *)
    logic[31:0] \head ;
    localparam[3:0] _e_4093 = 0;
    (* src = "src/fifo.spade:48,14" *)
    reg[3:0] \wr_ptr ;
    localparam[3:0] _e_4098 = 0;
    localparam[3:0] _e_4102 = 0;
    localparam[3:0] _e_4108 = 1;
    (* src = "src/fifo.spade:50,43" *)
    logic[3:0] _e_4106;
    (* src = "src/fifo.spade:50,31" *)
    logic[3:0] _e_4103;
    (* src = "src/fifo.spade:50,9" *)
    logic[3:0] _e_4099;
    (* src = "src/fifo.spade:49,14" *)
    reg[3:0] \rd_ptr ;
    (* src = "src/fifo.spade:52,5" *)
    logic[33:0] _e_4111;
    (* src = "src/fifo.spade:27,17" *)
    
    \core::ops::impl#81::wrapping_sub[2645]  \wrapping_sub_0 (.self_i(\wr_ptr ), .rhs_i(\rd_ptr ), .output__(\count ));
    assign \empty  = \count  == _e_4031;
    assign \full  = \count  == \depth ;
    assign \_  = \push [31:0];
    assign _e_7254 = \push [32] == 1'd1;
    assign _e_7256 = _e_7254 && _e_7255;
    assign _e_27304 = {\full };
    assign _e_27303 = ~_e_27304;
    assign _e_27302 = _e_27303;
    assign _e_7258 = \push [32] == 1'd0;
    always_comb begin
        priority casez ({_e_7256, _e_7258})
            2'b1?: \do_push  = _e_27302;
            2'b01: \do_push  = _e_4044;
            2'b?: \do_push  = 1'dx;
        endcase
    end
    assign _e_27312 = {\empty };
    assign _e_27311 = ~_e_27312;
    assign _e_4048 = _e_27311;
    assign _e_27320 = {\pop };
    assign _e_27321 = {_e_4048};
    assign _e_27319 = _e_27320 & _e_27321;
    assign \do_pop  = _e_27319;
    assign \wr_addr  = \wr_ptr [2:0];
    assign \rd_addr  = \rd_ptr [2:0];
    (* src = "src/fifo.spade:41,54" *)
    
    \core::ops::impl#79::wrapping_add[2646]  \wrapping_add_0 (.self_i(\wr_ptr ), .rhs_i(_e_4066), .output__(_e_4064));
    assign _e_4061 = \do_push  ? _e_4064 : \wr_ptr ;
    assign \wr_next  = \flush  ? _e_4060 : _e_4061;
    assign _e_27330 = {\flush };
    assign _e_27329 = ~_e_27330;
    assign _e_27328 = _e_27329;
    assign _e_27338 = {\do_push };
    assign _e_27339 = {_e_27328};
    assign _e_27337 = _e_27338 & _e_27339;
    assign _e_4072 = _e_27337;
    assign \lhs  = \wr_next ;
    assign \rhs  = _e_4080;
    assign _e_27349 = \lhs  & \rhs ;
    assign _e_27348 = _e_27349;
    assign _e_4077 = _e_27348 == _e_4081;
    (* src = "src/fifo.spade:43,66" *)
    
    \std::option::impl#40::unwrap_or[2647]  \unwrap_or_0 (.self_i(\push ), .default_i(_e_4084), .output__(_e_4082));
    (* src = "src/fifo.spade:42,30" *)
    
    \ferisc::ram::latch_ram[2648]  \latch_ram_0 (.clk_i(\clk ), .we_i(_e_4072), .addr_i(\wr_addr ), .odd_next_i(_e_4077), .data_i(_e_4082), .output__(\mem ));
    (* src = "src/fifo.spade:46,16" *)
    
    \ferisc::ram::read_port[2649]  \read_port_0 (.words_i(\mem ), .addr_i(\rd_addr ), .output__(\head ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \wr_ptr  <= _e_4093;
        end
        else begin
            \wr_ptr  <= \wr_next ;
        end
    end
    (* src = "src/fifo.spade:50,43" *)
    
    \core::ops::impl#79::wrapping_add[2646]  \wrapping_add_1 (.self_i(\rd_ptr ), .rhs_i(_e_4108), .output__(_e_4106));
    assign _e_4103 = \do_pop  ? _e_4106 : \rd_ptr ;
    assign _e_4099 = \flush  ? _e_4102 : _e_4103;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \rd_ptr  <= _e_4098;
        end
        else begin
            \rd_ptr  <= _e_4099;
        end
    end
    assign _e_4111 = {\head , \empty , \full };
    assign output__ = _e_4111;
endmodule


module \ferisc::sm::mov::crc_order  (
        input[166:0] cfg_i,
        input[31:0] word_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::mov::crc_order )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[31:0] \word ;
    assign \word  = word_i;
    (* src = "src/sm/mov.spade:9,8" *)
    logic _e_4117;
    (* src = "src/sm/mov.spade:9,24" *)
    logic[31:0] _e_4120;
    (* src = "src/sm/mov.spade:9,5" *)
    logic[31:0] _e_4116;
    assign _e_4117 = \cfg [117];
    (* src = "src/sm/mov.spade:9,24" *)
    
    \ferisc::bits::reverse32  \reverse32_0 (.v_i(\word ), .output__(_e_4120));
    assign _e_4116 = _e_4117 ? _e_4120 : \word ;
    assign output__ = _e_4116;
endmodule


module \ferisc::sm::mov::mov_value  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[125:0] i_i,
        input[139:0] r_i,
        input[31:0] in_pins_i,
        input[31:0] crc_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::mov::mov_value )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[31:0] \in_pins ;
    assign \in_pins  = in_pins_i;
    logic[31:0] \crc ;
    assign \crc  = crc_i;
    (* src = "src/sm/mov.spade:13,30" *)
    logic[4:0] _e_4126;
    (* src = "src/sm/mov.spade:13,24" *)
    logic[2:0] \src ;
    (* src = "src/sm/mov.spade:14,36" *)
    logic[4:0] _e_4131;
    localparam[4:0] _e_4133 = 3;
    (* src = "src/sm/mov.spade:14,36" *)
    logic[4:0] _e_4130;
    (* src = "src/sm/mov.spade:14,30" *)
    logic[1:0] \operation ;
    (* src = "src/sm/mov.spade:15,31" *)
    logic _e_4136;
    localparam[31:0] _e_4139 = 32'd4294967295;
    localparam[31:0] _e_4141 = 32'd0;
    (* src = "src/sm/mov.spade:15,28" *)
    logic[31:0] \status ;
    localparam[1:0] _e_4146 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27356;
    (* src = "src/sm/mov.spade:17,38" *)
    logic[31:0] _e_4148;
    localparam[31:0] _e_4151 = 32'd0;
    (* src = "src/sm/mov.spade:17,16" *)
    logic[31:0] \null ;
    localparam[2:0] _e_7060 = 0;
    logic _e_7059;
    localparam[2:0] _e_7062 = 1;
    logic _e_7061;
    (* src = "src/sm/mov.spade:20,14" *)
    logic[31:0] _e_4158;
    localparam[2:0] _e_7064 = 2;
    logic _e_7063;
    (* src = "src/sm/mov.spade:21,14" *)
    logic[31:0] _e_4161;
    localparam[2:0] _e_7066 = 4;
    logic _e_7065;
    (* src = "src/sm/mov.spade:22,14" *)
    logic[31:0] _e_4164;
    localparam[2:0] _e_7068 = 5;
    logic _e_7067;
    localparam[2:0] _e_7070 = 6;
    logic _e_7069;
    (* src = "src/sm/mov.spade:24,14" *)
    logic[31:0] _e_4170;
    localparam[2:0] _e_7072 = 7;
    logic _e_7071;
    (* src = "src/sm/mov.spade:25,14" *)
    logic[31:0] _e_4173;
    localparam[0:0] _e_7073 = 1;
    (* src = "src/sm/mov.spade:18,15" *)
    logic[31:0] \raw ;
    localparam[1:0] _e_7075 = 1;
    logic _e_7074;
    logic[31:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_27360;
    logic[31:0] _e_27359;
    localparam[1:0] _e_7077 = 2;
    logic _e_7076;
    (* src = "src/sm/mov.spade:30,14" *)
    logic[31:0] _e_4184;
    localparam[0:0] _e_7078 = 1;
    (* src = "src/sm/mov.spade:28,5" *)
    logic[31:0] _e_4178;
    logic[2:0] \_ ;
    logic[1:0] __n1;
    assign _e_4126 = \ins [7:3];
    assign \src  = _e_4126[2:0];
    assign _e_4131 = \ins [7:3];
    assign _e_4130 = _e_4131 >> _e_4133;
    assign \operation  = _e_4130[1:0];
    assign _e_4136 = \i [1];
    assign \status  = _e_4136 ? _e_4139 : _e_4141;
    assign _e_27356 = \operation  == _e_4146;
    assign _e_4148 = \i [125:94];
    assign \null  = _e_27356 ? _e_4148 : _e_4151;
    assign _e_7059 = \src  == _e_7060;
    assign _e_7061 = \src  == _e_7062;
    assign _e_4158 = \r [139:108];
    assign _e_7063 = \src  == _e_7064;
    assign _e_4161 = \r [107:76];
    assign _e_7065 = \src  == _e_7066;
    (* src = "src/sm/mov.spade:22,14" *)
    
    \ferisc::sm::mov::crc_order  \crc_order_0 (.cfg_i(\cfg ), .word_i(\crc ), .output__(_e_4164));
    assign _e_7067 = \src  == _e_7068;
    assign _e_7069 = \src  == _e_7070;
    assign _e_4170 = \r [75:44];
    assign _e_7071 = \src  == _e_7072;
    assign _e_4173 = \r [37:6];
    always_comb begin
        priority casez ({_e_7059, _e_7061, _e_7063, _e_7065, _e_7067, _e_7069, _e_7071, _e_7073})
            8'b1???????: \raw  = \in_pins ;
            8'b01??????: \raw  = _e_4158;
            8'b001?????: \raw  = _e_4161;
            8'b0001????: \raw  = _e_4164;
            8'b00001???: \raw  = \status ;
            8'b000001??: \raw  = _e_4170;
            8'b0000001?: \raw  = _e_4173;
            8'b00000001: \raw  = \null ;
            8'b?: \raw  = 32'dx;
        endcase
    end
    assign _e_7074 = \operation  == _e_7075;
    assign \bits  = \raw ;
    assign _e_27360 = ~\bits ;
    assign _e_27359 = _e_27360;
    assign _e_7076 = \operation  == _e_7077;
    (* src = "src/sm/mov.spade:30,14" *)
    
    \ferisc::bits::reverse32  \reverse32_0 (.v_i(\raw ), .output__(_e_4184));
    always_comb begin
        priority casez ({_e_7074, _e_7076, _e_7078})
            3'b1??: _e_4178 = _e_27359;
            3'b01?: _e_4178 = _e_4184;
            3'b001: _e_4178 = \raw ;
            3'b?: _e_4178 = 32'dx;
        endcase
    end
    assign \_  = \src ;
    assign __n1 = \operation ;
    assign output__ = _e_4178;
endmodule


module \ferisc::sm::sm  (
        input clk_i,
        input rst_i,
        input[166:0] cfg_i,
        input[125:0] i_i,
        output[134:0] output__
    );
    `COCOTB_CODE( ferisc::sm::sm )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    (* src = "src/sm/main.spade:64,19" *)
    logic _e_4190;
    (* src = "src/sm/main.spade:64,31" *)
    logic[16:0] _e_4193;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] \_ ;
    logic _e_27369;
    localparam[0:0] _e_27370 = 1;
    logic _e_27371;
    localparam[0:0] _e_27366 = 1;
    logic _e_27372;
    localparam[0:0] _e_27368 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_27364;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27380;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27381;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27379;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \running ;
    localparam[16:0] _e_4198 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \tick ;
    logic[7:0] _e_4201;
    (* src = "src/sm/main.spade:71,51" *)
    logic[7:0] _e_4204;
    logic[7:0] _e_4203;
    (* src = "src/sm/main.spade:71,29" *)
    logic[8:0] \frac_sum ;
    localparam[8:0] _e_4210 = 8;
    (* src = "src/sm/main.spade:72,37" *)
    logic[8:0] _e_4208;
    logic[16:0] \frac_carry ;
    localparam[16:0] _e_4215 = 0;
    (* src = "src/sm/main.spade:74,12" *)
    logic _e_4217;
    localparam[16:0] _e_4220 = 0;
    (* src = "src/sm/main.spade:76,19" *)
    logic _e_4222;
    (* src = "src/sm/main.spade:79,34" *)
    logic[15:0] _e_4232;
    logic[16:0] _e_4231;
    (* src = "src/sm/main.spade:79,19" *)
    logic[17:0] _e_4230;
    (* src = "src/sm/main.spade:79,13" *)
    logic[16:0] _e_4229;
    localparam[16:0] _e_4238 = 1;
    (* src = "src/sm/main.spade:81,13" *)
    logic[16:0] _e_4236;
    (* src = "src/sm/main.spade:78,16" *)
    logic[16:0] _e_4226;
    (* src = "src/sm/main.spade:76,16" *)
    logic[16:0] _e_4221;
    (* src = "src/sm/main.spade:74,9" *)
    logic[16:0] _e_4216;
    (* src = "src/sm/main.spade:73,14" *)
    reg[16:0] \div_counter ;
    localparam[7:0] _e_4242 = 0;
    (* src = "src/sm/main.spade:84,12" *)
    logic _e_4244;
    localparam[7:0] _e_4247 = 0;
    (* src = "src/sm/main.spade:84,38" *)
    logic _e_4250;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27392;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27391;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27390;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27400;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27401;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27399;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4249;
    (* src = "src/sm/main.spade:84,74" *)
    logic[7:0] _e_4257;
    (* src = "src/sm/main.spade:84,35" *)
    logic[7:0] _e_4248;
    (* src = "src/sm/main.spade:84,9" *)
    logic[7:0] _e_4243;
    (* src = "src/sm/main.spade:83,14" *)
    reg[7:0] \div_frac ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27410;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27411;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27409;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4261;
    (* src = "src/sm/main.spade:86,36" *)
    logic _e_4265;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27420;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27419;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27418;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27428;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27429;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27427;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4260;
    (* src = "src/sm/main.spade:86,50" *)
    logic _e_4268;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27438;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27437;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4267;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27446;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27447;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27445;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \step ;
    localparam[4:0] _e_4273 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \in_delay ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27458;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27457;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27456;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27466;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27467;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27465;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \issue ;
    (* src = "src/sm/main.spade:93,13" *)
    logic[139:0] \r ;
    (* src = "src/sm/main.spade:94,17" *)
    logic[42:0] \coder ;
    (* src = "src/sm/main.spade:97,23" *)
    logic[16:0] _e_4302;
    (* src = "src/sm/main.spade:98,9" *)
    logic[15:0] \f ;
    logic _e_7080;
    localparam[0:0] _e_7081 = 1;
    logic _e_7082;
    logic _e_7084;
    (* src = "src/sm/main.spade:99,17" *)
    logic[15:0] _e_4303;
    (* src = "src/sm/main.spade:97,17" *)
    logic[15:0] \instr ;
    (* src = "src/sm/main.spade:101,15" *)
    logic[18:0] \ins ;
    (* src = "src/sm/main.spade:102,33" *)
    logic[4:0] _e_4310;
    (* src = "src/sm/main.spade:102,49" *)
    logic[2:0] _e_4312;
    (* src = "src/sm/main.spade:102,16" *)
    logic[12:0] \side ;
    (* src = "src/sm/main.spade:103,24" *)
    logic[4:0] _e_4316;
    (* src = "src/sm/main.spade:103,15" *)
    logic[5:0] \cnt ;
    (* src = "src/sm/main.spade:104,33" *)
    logic[4:0] _e_4320;
    (* src = "src/sm/main.spade:104,20" *)
    logic[31:0] \cnt_mask ;
    (* src = "src/sm/main.spade:105,41" *)
    logic[15:0] _e_4325;
    (* src = "src/sm/main.spade:105,51" *)
    logic[3:0] _e_4327;
    (* src = "src/sm/main.spade:105,34" *)
    logic[15:0] _e_4324;
    logic[31:0] \in_pins ;
    (* src = "src/sm/main.spade:106,38" *)
    logic[5:0] _e_4332;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic \osr_exhausted ;
    (* src = "src/sm/main.spade:109,16" *)
    logic[2:0] \line ;
    (* src = "src/sm/main.spade:110,17" *)
    logic _e_4341;
    (* src = "src/sm/main.spade:110,29" *)
    logic _e_4343;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27478;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27479;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27477;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4340;
    (* src = "src/sm/main.spade:110,43" *)
    logic _e_4345;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27488;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27489;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27487;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \coded ;
    localparam[4:0] _e_4350 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \pace_wait ;
    (* src = "src/sm/main.spade:112,21" *)
    logic \extra_due ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27500;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27501;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27499;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4359;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27510;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27509;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4362;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27518;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27519;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27517;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4358;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27528;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27529;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27527;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \slot ;
    localparam[31:0] _e_4369 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27539;
    logic[31:0] _e_27538;
    localparam[31:0] _e_4370 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sample ;
    (* src = "src/sm/main.spade:116,32" *)
    logic _e_4376;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27548;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27549;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27547;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4374;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27558;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27557;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4378;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27566;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27567;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27565;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4373;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27576;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27575;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27574;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27584;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27585;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27583;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \bit_sampled ;
    (* src = "src/sm/main.spade:117,21" *)
    logic \stuff_err ;
    localparam[31:0] _e_4393 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \x_zero ;
    localparam[31:0] _e_4397 = 32'd1;
    (* src = "src/sm/main.spade:121,17" *)
    logic[31:0] \x_dec ;
    (* src = "src/sm/main.spade:122,26" *)
    logic[31:0] _e_4400;
    (* src = "src/sm/main.spade:122,26" *)
    logic[31:0] \since_deadline ;
    (* src = "src/sm/main.spade:124,16" *)
    logic \jump ;
    (* src = "src/sm/main.spade:125,19" *)
    logic[2:0] _e_4413;
    (* src = "src/sm/main.spade:125,29" *)
    logic[2:0] _e_4415;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \is_wait ;
    (* src = "src/sm/main.spade:126,43" *)
    logic _e_4422;
    (* src = "src/sm/main.spade:126,19" *)
    logic _e_4418;
    (* src = "src/sm/main.spade:126,80" *)
    logic _e_4424;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic \wait_ok ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27600;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27601;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27599;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27598;
    (* src = "src/sm/main.spade:127,36" *)
    logic[1:0] _e_4434;
    localparam[1:0] _e_4436 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27608;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27612;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27613;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27611;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4429;
    (* src = "src/sm/main.spade:127,60" *)
    logic _e_4437;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27622;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27623;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27621;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27620;
    (* src = "src/sm/main.spade:127,72" *)
    logic _e_4439;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27632;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27633;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27631;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \late ;
    (* src = "src/sm/main.spade:131,24" *)
    logic _e_4444;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27642;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27643;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27641;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_expired ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27652;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27653;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27651;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27650;
    (* src = "src/sm/main.spade:132,42" *)
    logic _e_4454;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27662;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27663;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27661;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27660;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27672;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27671;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4456;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27680;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27681;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27679;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27678;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27690;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27689;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4458;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27698;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27699;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27697;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_count ;
    (* src = "src/sm/main.spade:135,18" *)
    logic \rx_bit ;
    (* src = "src/sm/main.spade:136,46" *)
    logic _e_4471;
    (* src = "src/sm/main.spade:136,19" *)
    logic[31:0] _e_4467;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27709;
    logic[31:0] \in_data ;
    (* src = "src/sm/main.spade:137,20" *)
    logic \autopush ;
    (* src = "src/sm/main.spade:138,15" *)
    logic[38:0] \out ;
    (* src = "src/sm/main.spade:139,39" *)
    logic[31:0] _e_4490;
    (* src = "src/sm/main.spade:139,20" *)
    logic[31:0] \out_data ;
    (* src = "src/sm/main.spade:140,57" *)
    logic[31:0] _e_4499;
    (* src = "src/sm/main.spade:140,19" *)
    logic[63:0] \shifted ;
    (* src = "src/sm/main.spade:141,14" *)
    logic[2:0] \pp ;
    (* src = "src/sm/main.spade:142,19" *)
    logic[31:0] \mov_val ;
    (* src = "src/sm/main.spade:145,32" *)
    logic _e_4519;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27716;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27717;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27715;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \in_stall ;
    (* src = "src/sm/main.spade:146,21" *)
    logic _e_4523;
    (* src = "src/sm/main.spade:146,35" *)
    logic _e_4525;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27726;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27727;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27725;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \out_stall ;
    (* src = "src/sm/main.spade:147,21" *)
    logic _e_4529;
    (* src = "src/sm/main.spade:147,32" *)
    logic _e_4531;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27736;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27737;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27735;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \push_full ;
    (* src = "src/sm/main.spade:148,22" *)
    logic _e_4536;
    (* src = "src/sm/main.spade:148,33" *)
    logic _e_4538;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27746;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27747;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27745;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4535;
    (* src = "src/sm/main.spade:148,45" *)
    logic _e_4540;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27756;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27757;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27755;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \pull_stall ;
    (* src = "src/sm/main.spade:149,26" *)
    logic[2:0] __n1;
    localparam[2:0] _e_7086 = 1;
    logic _e_7085;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27766;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27765;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4548;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27774;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27773;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27772;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27782;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27783;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27781;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27780;
    localparam[2:0] _e_7088 = 2;
    logic _e_7087;
    localparam[2:0] _e_7090 = 3;
    logic _e_7089;
    localparam[2:0] _e_7092 = 4;
    logic _e_7091;
    (* src = "src/sm/main.spade:153,42" *)
    logic _e_4561;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27792;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27793;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27791;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4559;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27802;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27803;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27801;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27800;
    localparam[0:0] _e_7093 = 1;
    localparam[0:0] _e_4564 = 0;
    (* src = "src/sm/main.spade:149,20" *)
    logic \op_stall ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27812;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27813;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27811;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4570;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27822;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27823;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27821;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27820;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27832;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27833;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27831;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \stall ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27842;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27841;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4576;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27850;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27851;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27849;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \complete ;
    (* src = "src/sm/main.spade:161,33" *)
    logic[31:0] _e_4581;
    (* src = "src/sm/main.spade:161,18" *)
    logic \tx_bit ;
    (* src = "src/sm/main.spade:162,19" *)
    logic \tx_line ;
    (* src = "src/sm/main.spade:163,24" *)
    logic _e_4590;
    (* src = "src/sm/main.spade:163,37" *)
    logic _e_4594;
    (* src = "src/sm/main.spade:163,54" *)
    logic _e_4596;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27860;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27861;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27859;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4593;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27870;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27871;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27869;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27868;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27880;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27881;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27879;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \coder_drives ;
    (* src = "src/sm/main.spade:165,29" *)
    logic _e_4607;
    (* src = "src/sm/main.spade:165,14" *)
    logic _e_4604;
    (* src = "src/sm/main.spade:165,9" *)
    logic[1:0] _e_4603;
    (* src = "src/sm/main.spade:167,9" *)
    logic[1:0] _e_4613;
    (* src = "src/sm/main.spade:164,21" *)
    logic[1:0] \code_line ;
    (* src = "src/sm/main.spade:169,23" *)
    logic _e_4616;
    (* src = "src/sm/main.spade:169,36" *)
    logic _e_4619;
    (* src = "src/sm/main.spade:169,53" *)
    logic _e_4621;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27890;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27891;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27889;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27888;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27900;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27901;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27899;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_drives ;
    (* src = "src/sm/main.spade:170,34" *)
    logic _e_4627;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27910;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27911;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27909;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27908;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27920;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27921;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27919;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4629;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27930;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27931;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27929;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \pin_write ;
    (* src = "src/sm/main.spade:171,16" *)
    logic[63:0] \pins ;
    (* src = "src/sm/main.spade:174,41" *)
    logic[16:0] _e_27941;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n2;
    logic _e_27943;
    localparam[0:0] _e_27944 = 1;
    logic _e_27945;
    localparam[0:0] _e_27940 = 1;
    logic _e_27946;
    localparam[0:0] _e_27942 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_4647;
    (* src = "src/sm/main.spade:174,19" *)
    logic[7:0] \pc_next ;
    (* src = "src/sm/main.spade:175,25" *)
    logic _e_4655;
    localparam[7:0] _e_4658 = 0;
    (* src = "src/sm/main.spade:175,48" *)
    logic[7:0] _e_4659;
    (* src = "src/sm/main.spade:175,22" *)
    logic[7:0] \fetch_addr ;
    localparam[7:0] _e_4669 = 0;
    (* src = "src/sm/main.spade:176,14" *)
    reg[7:0] \pc ;
    (* src = "src/sm/main.spade:178,18" *)
    logic[31:0] \x_next ;
    (* src = "src/sm/main.spade:179,18" *)
    logic[31:0] \y_next ;
    localparam[31:0] _e_4688 = 32'd0;
    (* src = "src/sm/main.spade:181,12" *)
    logic _e_4690;
    localparam[31:0] _e_4693 = 32'd0;
    (* src = "src/sm/main.spade:181,64" *)
    logic[31:0] _e_4698;
    (* src = "src/sm/main.spade:181,36" *)
    logic[31:0] _e_4694;
    (* src = "src/sm/main.spade:181,9" *)
    logic[31:0] _e_4689;
    (* src = "src/sm/main.spade:180,14" *)
    reg[31:0] \x ;
    localparam[31:0] _e_4707 = 32'd0;
    (* src = "src/sm/main.spade:183,12" *)
    logic _e_4709;
    localparam[31:0] _e_4712 = 32'd0;
    (* src = "src/sm/main.spade:183,36" *)
    logic[31:0] _e_4713;
    (* src = "src/sm/main.spade:183,9" *)
    logic[31:0] _e_4708;
    (* src = "src/sm/main.spade:182,14" *)
    reg[31:0] \y ;
    (* src = "src/sm/main.spade:185,55" *)
    logic[31:0] _e_4725;
    (* src = "src/sm/main.spade:185,20" *)
    logic[70:0] \isr_next ;
    (* src = "src/sm/main.spade:186,50" *)
    logic[31:0] _e_4737;
    (* src = "src/sm/main.spade:186,20" *)
    logic[38:0] \osr_next ;
    localparam[31:0] _e_4745 = 32'd0;
    (* src = "src/sm/main.spade:188,12" *)
    logic _e_4747;
    localparam[31:0] _e_4750 = 32'd0;
    (* src = "src/sm/main.spade:188,50" *)
    logic[31:0] _e_4754;
    (* src = "src/sm/main.spade:188,36" *)
    logic[31:0] _e_4751;
    (* src = "src/sm/main.spade:188,9" *)
    logic[31:0] _e_4746;
    (* src = "src/sm/main.spade:187,14" *)
    reg[31:0] \isr ;
    localparam[5:0] _e_4761 = 0;
    (* src = "src/sm/main.spade:190,12" *)
    logic _e_4763;
    localparam[5:0] _e_4766 = 0;
    (* src = "src/sm/main.spade:190,49" *)
    logic[5:0] _e_4770;
    (* src = "src/sm/main.spade:190,35" *)
    logic[5:0] _e_4767;
    (* src = "src/sm/main.spade:190,9" *)
    logic[5:0] _e_4762;
    (* src = "src/sm/main.spade:189,14" *)
    reg[5:0] \isr_count ;
    localparam[31:0] _e_4777 = 32'd0;
    (* src = "src/sm/main.spade:192,12" *)
    logic _e_4779;
    localparam[31:0] _e_4782 = 32'd0;
    (* src = "src/sm/main.spade:192,50" *)
    logic[31:0] _e_4786;
    (* src = "src/sm/main.spade:192,36" *)
    logic[31:0] _e_4783;
    (* src = "src/sm/main.spade:192,9" *)
    logic[31:0] _e_4778;
    (* src = "src/sm/main.spade:191,14" *)
    reg[31:0] \osr ;
    localparam[5:0] _e_4793 = 32;
    (* src = "src/sm/main.spade:194,12" *)
    logic _e_4795;
    localparam[5:0] _e_4798 = 32;
    (* src = "src/sm/main.spade:194,50" *)
    logic[5:0] _e_4802;
    (* src = "src/sm/main.spade:194,36" *)
    logic[5:0] _e_4799;
    (* src = "src/sm/main.spade:194,9" *)
    logic[5:0] _e_4794;
    (* src = "src/sm/main.spade:193,14" *)
    reg[5:0] \osr_count ;
    localparam[4:0] _e_4809 = 0;
    (* src = "src/sm/main.spade:196,12" *)
    logic _e_4811;
    localparam[4:0] _e_4814 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27954;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27955;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27953;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4816;
    localparam[4:0] _e_4822 = 1;
    (* src = "src/sm/main.spade:199,13" *)
    logic[4:0] _e_4820;
    (* src = "src/sm/main.spade:201,13" *)
    logic[4:0] _e_4826;
    (* src = "src/sm/main.spade:200,16" *)
    logic[4:0] _e_4823;
    (* src = "src/sm/main.spade:198,16" *)
    logic[4:0] _e_4815;
    (* src = "src/sm/main.spade:196,9" *)
    logic[4:0] _e_4810;
    (* src = "src/sm/main.spade:195,14" *)
    reg[4:0] \delay ;
    (* src = "src/sm/main.spade:211,23" *)
    logic _e_4843;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27964;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27965;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27963;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4841;
    (* src = "src/sm/main.spade:211,38" *)
    logic _e_4845;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27974;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27975;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27973;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27972;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_4847;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27986;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27987;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27985;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27984;
    (* src = "src/sm/main.spade:215,21" *)
    logic[4:0] _e_4855;
    localparam[4:0] _e_4857 = 1;
    logic[4:0] lhs_n2;
    logic[4:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_27997;
    logic[4:0] _e_27996;
    localparam[4:0] _e_4858 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4853;
    (* src = "src/sm/main.spade:216,34" *)
    logic[2:0] _e_4864;
    (* src = "src/sm/main.spade:216,44" *)
    logic[2:0] _e_4866;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28004;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28008;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28009;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28007;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28006;
    (* src = "src/sm/main.spade:216,56" *)
    logic[2:0] _e_4868;
    localparam[2:0] _e_4870 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4867;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28020;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28021;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28019;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28018;
    (* src = "src/sm/main.spade:216,78" *)
    logic[31:0] _e_4873;
    (* src = "src/sm/main.spade:216,73" *)
    logic[32:0] _e_4872;
    (* src = "src/sm/main.spade:216,112" *)
    logic[32:0] _e_4877;
    (* src = "src/sm/main.spade:216,19" *)
    logic[32:0] _e_4859;
    (* src = "src/sm/main.spade:206,51" *)
    logic[41:0] _e_4834;
    (* src = "src/sm/main.spade:206,22" *)
    logic[42:0] \coder_next ;
    localparam[31:0] _e_4882 = 32'd0;
    (* src = "src/sm/main.spade:218,50" *)
    logic _e_4884;
    localparam[31:0] _e_4887 = 32'd0;
    (* src = "src/sm/main.spade:218,76" *)
    logic[31:0] _e_4889;
    (* src = "src/sm/main.spade:218,47" *)
    logic[31:0] _e_4883;
    (* src = "src/sm/main.spade:218,14" *)
    reg[31:0] \crc ;
    localparam[2:0] _e_4894 = 0;
    (* src = "src/sm/main.spade:219,48" *)
    logic _e_4896;
    localparam[2:0] _e_4899 = 0;
    (* src = "src/sm/main.spade:219,73" *)
    logic[2:0] _e_4901;
    (* src = "src/sm/main.spade:219,45" *)
    logic[2:0] _e_4895;
    (* src = "src/sm/main.spade:219,14" *)
    reg[2:0] \run ;
    localparam[0:0] _e_4906 = 0;
    (* src = "src/sm/main.spade:220,49" *)
    logic _e_4908;
    localparam[0:0] _e_4911 = 0;
    (* src = "src/sm/main.spade:220,76" *)
    logic _e_4913;
    (* src = "src/sm/main.spade:220,46" *)
    logic _e_4907;
    (* src = "src/sm/main.spade:220,14" *)
    reg \level ;
    localparam[0:0] _e_4918 = 0;
    (* src = "src/sm/main.spade:221,48" *)
    logic _e_4920;
    localparam[0:0] _e_4923 = 0;
    (* src = "src/sm/main.spade:221,75" *)
    logic _e_4925;
    (* src = "src/sm/main.spade:221,45" *)
    logic _e_4919;
    (* src = "src/sm/main.spade:221,14" *)
    reg \half ;
    localparam[0:0] _e_4930 = 0;
    (* src = "src/sm/main.spade:222,48" *)
    logic _e_4932;
    localparam[0:0] _e_4935 = 0;
    (* src = "src/sm/main.spade:222,75" *)
    logic _e_4937;
    (* src = "src/sm/main.spade:222,45" *)
    logic _e_4931;
    (* src = "src/sm/main.spade:222,14" *)
    reg \last ;
    localparam[4:0] _e_4942 = 0;
    (* src = "src/sm/main.spade:223,49" *)
    logic _e_4944;
    localparam[4:0] _e_4947 = 0;
    (* src = "src/sm/main.spade:223,74" *)
    logic[4:0] _e_4949;
    (* src = "src/sm/main.spade:223,46" *)
    logic[4:0] _e_4943;
    (* src = "src/sm/main.spade:223,14" *)
    reg[4:0] \pace ;
    (* src = "src/sm/main.spade:229,19" *)
    logic[15:0] _e_4955;
    (* src = "src/sm/main.spade:230,18" *)
    logic[15:0] _e_4957;
    (* src = "src/sm/main.spade:231,19" *)
    logic[15:0] _e_4959;
    (* src = "src/sm/main.spade:232,18" *)
    logic[15:0] _e_4961;
    (* src = "src/sm/main.spade:233,29" *)
    logic _e_4965;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28030;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28031;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28029;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4963;
    (* src = "src/sm/main.spade:234,32" *)
    logic[32:0] _e_4970;
    (* src = "src/sm/main.spade:234,55" *)
    logic[32:0] _e_4973;
    (* src = "src/sm/main.spade:234,18" *)
    logic[32:0] _e_4967;
    (* src = "src/sm/main.spade:235,18" *)
    logic[7:0] _e_4974;
    (* src = "src/sm/main.spade:236,18" *)
    logic[7:0] _e_4977;
    (* src = "src/sm/main.spade:237,34" *)
    logic[16:0] _e_4986;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n3;
    logic _e_28043;
    localparam[0:0] _e_28044 = 1;
    logic _e_28045;
    localparam[0:0] _e_28040 = 1;
    logic _e_28046;
    localparam[0:0] _e_28042 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_4985;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28054;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28055;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28053;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4983;
    (* src = "src/sm/main.spade:239,30" *)
    logic[2:0] _e_4994;
    (* src = "src/sm/main.spade:239,40" *)
    logic[2:0] _e_4996;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28062;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28066;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28067;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28065;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28064;
    (* src = "src/sm/main.spade:239,65" *)
    logic[2:0] _e_5000;
    (* src = "src/sm/main.spade:239,75" *)
    logic[2:0] _e_5002;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4999;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28078;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28079;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28077;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4998;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28088;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28089;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28087;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28086;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28098;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28099;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28097;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28096;
    (* src = "src/sm/main.spade:240,30" *)
    logic[2:0] _e_5009;
    (* src = "src/sm/main.spade:240,40" *)
    logic[2:0] _e_5011;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5008;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28110;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28111;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28109;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5007;
    (* src = "src/sm/main.spade:240,67" *)
    logic[2:0] _e_5015;
    (* src = "src/sm/main.spade:240,77" *)
    logic[2:0] _e_5017;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28118;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28122;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28123;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28121;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28120;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28132;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28133;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28131;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5006;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28142;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28143;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28141;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5004;
    (* src = "src/sm/main.spade:225,5" *)
    logic[134:0] _e_4951;
    assign _e_4190 = \i [93];
    assign _e_4193 = \i [74:58];
    assign \_  = _e_4193[15:0];
    assign _e_27369 = _e_4193[16] == 1'd1;
    assign _e_27371 = _e_27369 && _e_27370;
    assign _e_27372 = _e_4193[16] == 1'd0;
    always_comb begin
        priority casez ({_e_27371, _e_27372})
            2'b1?: _e_27364 = _e_27366;
            2'b01: _e_27364 = _e_27368;
            2'b?: _e_27364 = 1'dx;
        endcase
    end
    assign _e_27380 = {_e_4190};
    assign _e_27381 = {_e_27364};
    assign _e_27379 = _e_27380 | _e_27381;
    assign \running  = _e_27379;
    assign \tick  = \div_counter  == _e_4198;
    assign _e_4201 = \div_frac ;
    assign _e_4204 = \cfg [150:143];
    assign _e_4203 = _e_4204;
    assign \frac_sum  = _e_4201 + _e_4203;
    assign _e_4208 = \frac_sum  >> _e_4210;
    assign \frac_carry  = {8'b0, _e_4208};
    assign _e_4217 = \i [92];
    assign _e_4222 = \i [75];
    assign _e_4232 = \cfg [166:151];
    assign _e_4231 = {1'b0, _e_4232};
    assign _e_4230 = _e_4231 + \frac_carry ;
    assign _e_4229 = _e_4230[16:0];
    (* src = "src/sm/main.spade:81,13" *)
    
    \core::ops::impl#81::wrapping_sub[2609]  \wrapping_sub_0 (.self_i(\div_counter ), .rhs_i(_e_4238), .output__(_e_4236));
    assign _e_4226 = \tick  ? _e_4229 : _e_4236;
    assign _e_4221 = _e_4222 ? \div_counter  : _e_4226;
    assign _e_4216 = _e_4217 ? _e_4220 : _e_4221;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_counter  <= _e_4215;
        end
        else begin
            \div_counter  <= _e_4216;
        end
    end
    assign _e_4244 = \i [92];
    assign _e_4250 = \i [75];
    assign _e_27392 = {\tick };
    assign _e_27391 = ~_e_27392;
    assign _e_27390 = _e_27391;
    assign _e_27400 = {_e_4250};
    assign _e_27401 = {_e_27390};
    assign _e_27399 = _e_27400 | _e_27401;
    assign _e_4249 = _e_27399;
    assign _e_4257 = \frac_sum [7:0];
    assign _e_4248 = _e_4249 ? \div_frac  : _e_4257;
    assign _e_4243 = _e_4244 ? _e_4247 : _e_4248;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_frac  <= _e_4242;
        end
        else begin
            \div_frac  <= _e_4243;
        end
    end
    assign _e_27410 = {\tick };
    assign _e_27411 = {\running };
    assign _e_27409 = _e_27410 & _e_27411;
    assign _e_4261 = _e_27409;
    assign _e_4265 = \i [92];
    assign _e_27420 = {_e_4265};
    assign _e_27419 = ~_e_27420;
    assign _e_27418 = _e_27419;
    assign _e_27428 = {_e_4261};
    assign _e_27429 = {_e_27418};
    assign _e_27427 = _e_27428 & _e_27429;
    assign _e_4260 = _e_27427;
    assign _e_4268 = \i [75];
    assign _e_27438 = {_e_4268};
    assign _e_27437 = ~_e_27438;
    assign _e_4267 = _e_27437;
    assign _e_27446 = {_e_4260};
    assign _e_27447 = {_e_4267};
    assign _e_27445 = _e_27446 & _e_27447;
    assign \step  = _e_27445;
    assign \in_delay  = \delay  != _e_4273;
    assign _e_27458 = {\in_delay };
    assign _e_27457 = ~_e_27458;
    assign _e_27456 = _e_27457;
    assign _e_27466 = {\step };
    assign _e_27467 = {_e_27456};
    assign _e_27465 = _e_27466 & _e_27467;
    assign \issue  = _e_27465;
    assign \r  = {\x , \y , \isr , \isr_count , \osr , \osr_count };
    assign \coder  = {\crc , \run , \level , \half , \last , \pace };
    assign _e_4302 = \i [74:58];
    assign \f  = _e_4302[15:0];
    assign _e_7080 = _e_4302[16] == 1'd1;
    assign _e_7082 = _e_7080 && _e_7081;
    assign _e_7084 = _e_4302[16] == 1'd0;
    assign _e_4303 = \i [91:76];
    always_comb begin
        priority casez ({_e_7082, _e_7084})
            2'b1?: \instr  = \f ;
            2'b01: \instr  = _e_4303;
            2'b?: \instr  = 16'dx;
        endcase
    end
    (* src = "src/sm/main.spade:101,15" *)
    
    \ferisc::sm::decode::decode_instr  \decode_instr_0 (.instr_i(\instr ), .output__(\ins ));
    assign _e_4310 = \ins [15:11];
    assign _e_4312 = \cfg [84:82];
    (* src = "src/sm/main.spade:102,16" *)
    
    \ferisc::sm::decode::split_side_delay  \split_side_delay_0 (.field_i(_e_4310), .side_count_i(_e_4312), .output__(\side ));
    assign _e_4316 = \ins [7:3];
    (* src = "src/sm/main.spade:103,15" *)
    
    \ferisc::sm::decode::count_of  \count_of_0 (.field_i(_e_4316), .output__(\cnt ));
    assign _e_4320 = \ins [7:3];
    (* src = "src/sm/main.spade:104,20" *)
    
    \ferisc::bits::count_mask32  \count_mask32_0 (.field_i(_e_4320), .output__(\cnt_mask ));
    assign _e_4325 = \i [57:42];
    assign _e_4327 = \cfg [81:78];
    (* src = "src/sm/main.spade:105,34" *)
    
    \ferisc::bits::rotr16  \rotr16_0 (.v_i(_e_4325), .s_i(_e_4327), .output__(_e_4324));
    assign \in_pins  = {16'b0, _e_4324};
    assign _e_4332 = \cfg [110:105];
    assign \osr_exhausted  = \osr_count  >= _e_4332;
    (* src = "src/sm/main.spade:109,16" *)
    
    \ferisc::sm::line_coder::line_op  \line_op_0 (.ins_i(\ins ), .cfg_i(\cfg ), .output__(\line ));
    assign _e_4341 = \line [2];
    assign _e_4343 = \line [1];
    assign _e_27478 = {_e_4341};
    assign _e_27479 = {_e_4343};
    assign _e_27477 = _e_27478 | _e_27479;
    assign _e_4340 = _e_27477;
    assign _e_4345 = \line [0];
    assign _e_27488 = {_e_4340};
    assign _e_27489 = {_e_4345};
    assign _e_27487 = _e_27488 | _e_27489;
    assign \coded  = _e_27487;
    assign \pace_wait  = \pace  != _e_4350;
    (* src = "src/sm/main.spade:112,21" *)
    
    \ferisc::sm::line_coder::needs_extra  \needs_extra_0 (.line_i(\line ), .cfg_i(\cfg ), .c_i(\coder ), .output__(\extra_due ));
    assign _e_27500 = {\issue };
    assign _e_27501 = {\coded };
    assign _e_27499 = _e_27500 & _e_27501;
    assign _e_4359 = _e_27499;
    assign _e_27510 = {\pace_wait };
    assign _e_27509 = ~_e_27510;
    assign _e_4362 = _e_27509;
    assign _e_27518 = {_e_4359};
    assign _e_27519 = {_e_4362};
    assign _e_27517 = _e_27518 & _e_27519;
    assign _e_4358 = _e_27517;
    assign _e_27528 = {_e_4358};
    assign _e_27529 = {\extra_due };
    assign _e_27527 = _e_27528 & _e_27529;
    assign \slot  = _e_27527;
    assign \lhs  = \in_pins ;
    assign \rhs  = _e_4369;
    assign _e_27539 = \lhs  & \rhs ;
    assign _e_27538 = _e_27539;
    assign \sample  = _e_27538 == _e_4370;
    assign _e_4376 = \line [1];
    assign _e_27548 = {\issue };
    assign _e_27549 = {_e_4376};
    assign _e_27547 = _e_27548 & _e_27549;
    assign _e_4374 = _e_27547;
    assign _e_27558 = {\pace_wait };
    assign _e_27557 = ~_e_27558;
    assign _e_4378 = _e_27557;
    assign _e_27566 = {_e_4374};
    assign _e_27567 = {_e_4378};
    assign _e_27565 = _e_27566 & _e_27567;
    assign _e_4373 = _e_27565;
    assign _e_27576 = {\extra_due };
    assign _e_27575 = ~_e_27576;
    assign _e_27574 = _e_27575;
    assign _e_27584 = {_e_4373};
    assign _e_27585 = {_e_27574};
    assign _e_27583 = _e_27584 & _e_27585;
    assign \bit_sampled  = _e_27583;
    (* src = "src/sm/main.spade:117,21" *)
    
    \ferisc::sm::line_coder::line_error  \line_error_0 (.line_i(\line ), .cfg_i(\cfg ), .c_i(\coder ), .slot_i(\slot ), .bit_sampled_i(\bit_sampled ), .sample_i(\sample ), .output__(\stuff_err ));
    assign \x_zero  = \x  == _e_4393;
    (* src = "src/sm/main.spade:121,17" *)
    
    \core::ops::impl#81::wrapping_sub[2611]  \wrapping_sub_1 (.self_i(\x ), .rhs_i(_e_4397), .output__(\x_dec ));
    assign _e_4400 = \i [125:94];
    (* src = "src/sm/main.spade:122,26" *)
    
    \core::ops::impl#81::wrapping_sub[2611]  \wrapping_sub_2 (.self_i(_e_4400), .rhs_i(\y ), .output__(\since_deadline ));
    (* src = "src/sm/main.spade:124,16" *)
    
    \ferisc::sm::condition::jmp_taken  \jmp_taken_0 (.ins_i(\ins ), .cfg_i(\cfg ), .i_i(\i ), .r_i(\r ), .x_zero_i(\x_zero ), .osr_exhausted_i(\osr_exhausted ), .output__(\jump ));
    assign _e_4413 = \ins [18:16];
    (* src = "src/sm/main.spade:125,29" *)
    
    \ferisc::sm::decode::op_wait  \op_wait_0 (.output__(_e_4415));
    assign \is_wait  = _e_4413 == _e_4415;
    (* src = "src/sm/main.spade:126,43" *)
    
    \ferisc::sm::condition::deadline_reached  \deadline_reached_0 (.since_deadline_i(\since_deadline ), .output__(_e_4422));
    (* src = "src/sm/main.spade:126,19" *)
    
    \ferisc::sm::condition::wait_level  \wait_level_0 (.ins_i(\ins ), .cfg_i(\cfg ), .i_i(\i ), .time_reached_i(_e_4422), .output__(_e_4418));
    assign _e_4424 = \ins [2];
    assign \wait_ok  = _e_4418 == _e_4424;
    assign _e_27600 = {\issue };
    assign _e_27601 = {\is_wait };
    assign _e_27599 = _e_27600 & _e_27601;
    assign _e_27598 = _e_27599;
    (* src = "src/sm/main.spade:127,36" *)
    
    \ferisc::sm::condition::wait_src  \wait_src_0 (.ins_i(\ins ), .output__(_e_4434));
    assign _e_27608 = _e_4434 == _e_4436;
    assign _e_27612 = {_e_27598};
    assign _e_27613 = {_e_27608};
    assign _e_27611 = _e_27612 & _e_27613;
    assign _e_4429 = _e_27611;
    assign _e_4437 = \ins [2];
    assign _e_27622 = {_e_4429};
    assign _e_27623 = {_e_4437};
    assign _e_27621 = _e_27622 & _e_27623;
    assign _e_27620 = _e_27621;
    (* src = "src/sm/main.spade:127,72" *)
    
    \ferisc::sm::condition::deadline_missed  \deadline_missed_0 (.since_deadline_i(\since_deadline ), .cfg_i(\cfg ), .output__(_e_4439));
    assign _e_27632 = {_e_27620};
    assign _e_27633 = {_e_4439};
    assign _e_27631 = _e_27632 & _e_27633;
    assign \late  = _e_27631;
    assign _e_4444 = \cfg [121];
    assign _e_27642 = {_e_4444};
    assign _e_27643 = {\x_zero };
    assign _e_27641 = _e_27642 & _e_27643;
    assign \wait_expired  = _e_27641;
    assign _e_27652 = {\issue };
    assign _e_27653 = {\is_wait };
    assign _e_27651 = _e_27652 & _e_27653;
    assign _e_27650 = _e_27651;
    assign _e_4454 = \cfg [121];
    assign _e_27662 = {_e_27650};
    assign _e_27663 = {_e_4454};
    assign _e_27661 = _e_27662 & _e_27663;
    assign _e_27660 = _e_27661;
    assign _e_27672 = {\wait_ok };
    assign _e_27671 = ~_e_27672;
    assign _e_4456 = _e_27671;
    assign _e_27680 = {_e_27660};
    assign _e_27681 = {_e_4456};
    assign _e_27679 = _e_27680 & _e_27681;
    assign _e_27678 = _e_27679;
    assign _e_27690 = {\x_zero };
    assign _e_27689 = ~_e_27690;
    assign _e_4458 = _e_27689;
    assign _e_27698 = {_e_27678};
    assign _e_27699 = {_e_4458};
    assign _e_27697 = _e_27698 & _e_27699;
    assign \wait_count  = _e_27697;
    (* src = "src/sm/main.spade:135,18" *)
    
    \ferisc::sm::line_coder::rx_decode  \rx_decode_0 (.cfg_i(\cfg ), .c_i(\coder ), .sample_i(\sample ), .output__(\rx_bit ));
    assign _e_4471 = \line [1];
    (* src = "src/sm/main.spade:136,19" *)
    
    \ferisc::sm::shift::in_source  \in_source_0 (.ins_i(\ins ), .r_i(\r ), .in_pins_i(\in_pins ), .coded_in_i(_e_4471), .rx_bit_i(\rx_bit ), .output__(_e_4467));
    assign lhs_n1 = _e_4467;
    assign rhs_n1 = \cnt_mask ;
    assign _e_27709 = lhs_n1 & rhs_n1;
    assign \in_data  = _e_27709;
    (* src = "src/sm/main.spade:137,20" *)
    
    \ferisc::sm::shift::in_autopush  \in_autopush_0 (.cfg_i(\cfg ), .isr_count_i(\isr_count ), .cnt_i(\cnt ), .output__(\autopush ));
    (* src = "src/sm/main.spade:138,15" *)
    
    \ferisc::sm::shift::out_source  \out_source_0 (.cfg_i(\cfg ), .i_i(\i ), .r_i(\r ), .osr_exhausted_i(\osr_exhausted ), .output__(\out ));
    assign _e_4490 = \out [37:6];
    (* src = "src/sm/main.spade:139,20" *)
    
    \ferisc::sm::shift::out_bits  \out_bits_0 (.ins_i(\ins ), .cfg_i(\cfg ), .osr_i(_e_4490), .cnt_mask_i(\cnt_mask ), .output__(\out_data ));
    assign _e_4499 = \out [37:6];
    (* src = "src/sm/main.spade:140,19" *)
    
    \ferisc::sm::shift::rotate_shared  \rotate_shared_0 (.ins_i(\ins ), .cfg_i(\cfg ), .isr_i(\isr ), .in_data_i(\in_data ), .osr_i(_e_4499), .cnt_mask_i(\cnt_mask ), .output__(\shifted ));
    (* src = "src/sm/main.spade:141,14" *)
    
    \ferisc::sm::shift::push_pull  \push_pull_0 (.ins_i(\ins ), .cfg_i(\cfg ), .r_i(\r ), .osr_exhausted_i(\osr_exhausted ), .output__(\pp ));
    (* src = "src/sm/main.spade:142,19" *)
    
    \ferisc::sm::mov::mov_value  \mov_value_0 (.ins_i(\ins ), .cfg_i(\cfg ), .i_i(\i ), .r_i(\r ), .in_pins_i(\in_pins ), .crc_i(\crc ), .output__(\mov_val ));
    assign _e_4519 = \i [0];
    assign _e_27716 = {\autopush };
    assign _e_27717 = {_e_4519};
    assign _e_27715 = _e_27716 & _e_27717;
    assign \in_stall  = _e_27715;
    assign _e_4523 = \out [38];
    assign _e_4525 = \i [1];
    assign _e_27726 = {_e_4523};
    assign _e_27727 = {_e_4525};
    assign _e_27725 = _e_27726 & _e_27727;
    assign \out_stall  = _e_27725;
    assign _e_4529 = \pp [1];
    assign _e_4531 = \i [0];
    assign _e_27736 = {_e_4529};
    assign _e_27737 = {_e_4531};
    assign _e_27735 = _e_27736 & _e_27737;
    assign \push_full  = _e_27735;
    assign _e_4536 = \pp [0];
    assign _e_4538 = \pp [2];
    assign _e_27746 = {_e_4536};
    assign _e_27747 = {_e_4538};
    assign _e_27745 = _e_27746 & _e_27747;
    assign _e_4535 = _e_27745;
    assign _e_4540 = \i [1];
    assign _e_27756 = {_e_4535};
    assign _e_27757 = {_e_4540};
    assign _e_27755 = _e_27756 & _e_27757;
    assign \pull_stall  = _e_27755;
    assign __n1 = \ins [18:16];
    assign _e_7085 = __n1 == _e_7086;
    assign _e_27766 = {\wait_ok };
    assign _e_27765 = ~_e_27766;
    assign _e_4548 = _e_27765;
    assign _e_27774 = {\wait_expired };
    assign _e_27773 = ~_e_27774;
    assign _e_27772 = _e_27773;
    assign _e_27782 = {_e_4548};
    assign _e_27783 = {_e_27772};
    assign _e_27781 = _e_27782 & _e_27783;
    assign _e_27780 = _e_27781;
    assign _e_7087 = __n1 == _e_7088;
    assign _e_7089 = __n1 == _e_7090;
    assign _e_7091 = __n1 == _e_7092;
    assign _e_4561 = \pp [2];
    assign _e_27792 = {\push_full };
    assign _e_27793 = {_e_4561};
    assign _e_27791 = _e_27792 & _e_27793;
    assign _e_4559 = _e_27791;
    assign _e_27802 = {\pull_stall };
    assign _e_27803 = {_e_4559};
    assign _e_27801 = _e_27802 | _e_27803;
    assign _e_27800 = _e_27801;
    always_comb begin
        priority casez ({_e_7085, _e_7087, _e_7089, _e_7091, _e_7093})
            5'b1????: \op_stall  = _e_27780;
            5'b01???: \op_stall  = \in_stall ;
            5'b001??: \op_stall  = \out_stall ;
            5'b0001?: \op_stall  = _e_27800;
            5'b00001: \op_stall  = _e_4564;
            5'b?: \op_stall  = 1'dx;
        endcase
    end
    assign _e_27812 = {\pace_wait };
    assign _e_27813 = {\extra_due };
    assign _e_27811 = _e_27812 | _e_27813;
    assign _e_4570 = _e_27811;
    assign _e_27822 = {\coded };
    assign _e_27823 = {_e_4570};
    assign _e_27821 = _e_27822 & _e_27823;
    assign _e_27820 = _e_27821;
    assign _e_27832 = {\op_stall };
    assign _e_27833 = {_e_27820};
    assign _e_27831 = _e_27832 | _e_27833;
    assign \stall  = _e_27831;
    assign _e_27842 = {\stall };
    assign _e_27841 = ~_e_27842;
    assign _e_4576 = _e_27841;
    assign _e_27850 = {\issue };
    assign _e_27851 = {_e_4576};
    assign _e_27849 = _e_27850 & _e_27851;
    assign \complete  = _e_27849;
    assign _e_4581 = \out [37:6];
    (* src = "src/sm/main.spade:161,18" *)
    
    \ferisc::sm::line_coder::first_bit  \first_bit_0 (.cfg_i(\cfg ), .osr_i(_e_4581), .output__(\tx_bit ));
    (* src = "src/sm/main.spade:162,19" *)
    
    \ferisc::sm::line_coder::tx_encode  \tx_encode_0 (.cfg_i(\cfg ), .c_i(\coder ), .tx_bit_i(\tx_bit ), .output__(\tx_line ));
    assign _e_4590 = \line [2];
    assign _e_4594 = \line [0];
    assign _e_4596 = \cfg [77];
    assign _e_27860 = {_e_4594};
    assign _e_27861 = {_e_4596};
    assign _e_27859 = _e_27860 & _e_27861;
    assign _e_4593 = _e_27859;
    assign _e_27870 = {_e_4593};
    assign _e_27871 = {\extra_due };
    assign _e_27869 = _e_27870 & _e_27871;
    assign _e_27868 = _e_27869;
    assign _e_27880 = {_e_4590};
    assign _e_27881 = {_e_27868};
    assign _e_27879 = _e_27880 | _e_27881;
    assign \coder_drives  = _e_27879;
    (* src = "src/sm/main.spade:165,29" *)
    
    \ferisc::sm::line_coder::extra_level  \extra_level_0 (.cfg_i(\cfg ), .c_i(\coder ), .output__(_e_4607));
    assign _e_4604 = \extra_due  ? _e_4607 : \tx_line ;
    assign _e_4603 = {1'd1, _e_4604};
    assign _e_4613 = {1'd0, 1'bX};
    assign \code_line  = \coder_drives  ? _e_4603 : _e_4613;
    assign _e_4616 = \line [2];
    assign _e_4619 = \line [0];
    assign _e_4621 = \cfg [77];
    assign _e_27890 = {_e_4619};
    assign _e_27891 = {_e_4621};
    assign _e_27889 = _e_27890 & _e_27891;
    assign _e_27888 = _e_27889;
    assign _e_27900 = {_e_4616};
    assign _e_27901 = {_e_27888};
    assign _e_27899 = _e_27900 | _e_27901;
    assign \slot_drives  = _e_27899;
    (* src = "src/sm/main.spade:170,34" *)
    
    \ferisc::sm::pins::writes_pins  \writes_pins_0 (.ins_i(\ins ), .output__(_e_4627));
    assign _e_27910 = {\complete };
    assign _e_27911 = {_e_4627};
    assign _e_27909 = _e_27910 & _e_27911;
    assign _e_27908 = _e_27909;
    assign _e_27920 = {\slot };
    assign _e_27921 = {\slot_drives };
    assign _e_27919 = _e_27920 & _e_27921;
    assign _e_4629 = _e_27919;
    assign _e_27930 = {_e_27908};
    assign _e_27931 = {_e_4629};
    assign _e_27929 = _e_27930 | _e_27931;
    assign \pin_write  = _e_27929;
    (* src = "src/sm/main.spade:171,16" *)
    
    \ferisc::sm::pins::pin_writes  \pin_writes_0 (.ins_i(\ins ), .cfg_i(\cfg ), .side_i(\side ), .code_line_i(\code_line ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .write_i(\pin_write ), .side_write_i(\issue ), .output__(\pins ));
    assign _e_27941 = \i [74:58];
    assign __n2 = _e_27941[15:0];
    assign _e_27943 = _e_27941[16] == 1'd1;
    assign _e_27945 = _e_27943 && _e_27944;
    assign _e_27946 = _e_27941[16] == 1'd0;
    always_comb begin
        priority casez ({_e_27945, _e_27946})
            2'b1?: _e_4647 = _e_27940;
            2'b01: _e_4647 = _e_27942;
            2'b?: _e_4647 = 1'dx;
        endcase
    end
    (* src = "src/sm/main.spade:174,19" *)
    
    \ferisc::sm::next::next_pc  \next_pc_0 (.ins_i(\ins ), .cfg_i(\cfg ), .pc_i(\pc ), .forced_i(_e_4647), .jmp_taken_i(\jump ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(\pc_next ));
    assign _e_4655 = \i [92];
    assign _e_4659 = \complete  ? \pc_next  : \pc ;
    assign \fetch_addr  = _e_4655 ? _e_4658 : _e_4659;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pc  <= _e_4669;
        end
        else begin
            \pc  <= \fetch_addr ;
        end
    end
    (* src = "src/sm/main.spade:178,18" *)
    
    \ferisc::sm::next::next_x  \next_x_0 (.ins_i(\ins ), .r_i(\r ), .x_dec_i(\x_dec ), .x_zero_i(\x_zero ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(\x_next ));
    (* src = "src/sm/main.spade:179,18" *)
    
    \ferisc::sm::next::next_y  \next_y_0 (.ins_i(\ins ), .r_i(\r ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(\y_next ));
    assign _e_4690 = \i [92];
    assign _e_4698 = \wait_count  ? \x_dec  : \x ;
    assign _e_4694 = \complete  ? \x_next  : _e_4698;
    assign _e_4689 = _e_4690 ? _e_4693 : _e_4694;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \x  <= _e_4688;
        end
        else begin
            \x  <= _e_4689;
        end
    end
    assign _e_4709 = \i [92];
    assign _e_4713 = \complete  ? \y_next  : \y ;
    assign _e_4708 = _e_4709 ? _e_4712 : _e_4713;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \y  <= _e_4707;
        end
        else begin
            \y  <= _e_4708;
        end
    end
    assign _e_4725 = \shifted [63:32];
    (* src = "src/sm/main.spade:185,20" *)
    
    \ferisc::sm::shift::next_isr  \next_isr_0 (.ins_i(\ins ), .i_i(\i ), .r_i(\r ), .cnt_i(\cnt ), .autopush_i(\autopush ), .in_isr_i(_e_4725), .pp_i(\pp ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(\isr_next ));
    assign _e_4737 = \shifted [31:0];
    (* src = "src/sm/main.spade:186,20" *)
    
    \ferisc::sm::shift::next_osr  \next_osr_0 (.ins_i(\ins ), .i_i(\i ), .r_i(\r ), .cnt_i(\cnt ), .out_i(\out ), .out_osr_i(_e_4737), .pp_i(\pp ), .mov_val_i(\mov_val ), .output__(\osr_next ));
    assign _e_4747 = \i [92];
    assign _e_4754 = \isr_next [70:39];
    assign _e_4751 = \complete  ? _e_4754 : \isr ;
    assign _e_4746 = _e_4747 ? _e_4750 : _e_4751;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr  <= _e_4745;
        end
        else begin
            \isr  <= _e_4746;
        end
    end
    assign _e_4763 = \i [92];
    assign _e_4770 = \isr_next [38:33];
    assign _e_4767 = \complete  ? _e_4770 : \isr_count ;
    assign _e_4762 = _e_4763 ? _e_4766 : _e_4767;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr_count  <= _e_4761;
        end
        else begin
            \isr_count  <= _e_4762;
        end
    end
    assign _e_4779 = \i [92];
    assign _e_4786 = \osr_next [38:7];
    assign _e_4783 = \complete  ? _e_4786 : \osr ;
    assign _e_4778 = _e_4779 ? _e_4782 : _e_4783;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr  <= _e_4777;
        end
        else begin
            \osr  <= _e_4778;
        end
    end
    assign _e_4795 = \i [92];
    assign _e_4802 = \osr_next [6:1];
    assign _e_4799 = \complete  ? _e_4802 : \osr_count ;
    assign _e_4794 = _e_4795 ? _e_4798 : _e_4799;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr_count  <= _e_4793;
        end
        else begin
            \osr_count  <= _e_4794;
        end
    end
    assign _e_4811 = \i [92];
    assign _e_27954 = {\step };
    assign _e_27955 = {\in_delay };
    assign _e_27953 = _e_27954 & _e_27955;
    assign _e_4816 = _e_27953;
    (* src = "src/sm/main.spade:199,13" *)
    
    \core::ops::impl#81::wrapping_sub[2613]  \wrapping_sub_3 (.self_i(\delay ), .rhs_i(_e_4822), .output__(_e_4820));
    assign _e_4826 = \side [4:0];
    assign _e_4823 = \complete  ? _e_4826 : \delay ;
    assign _e_4815 = _e_4816 ? _e_4820 : _e_4823;
    assign _e_4810 = _e_4811 ? _e_4814 : _e_4815;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \delay  <= _e_4809;
        end
        else begin
            \delay  <= _e_4810;
        end
    end
    assign _e_4843 = \cfg [76];
    assign _e_27964 = {\step };
    assign _e_27965 = {_e_4843};
    assign _e_27963 = _e_27964 & _e_27965;
    assign _e_4841 = _e_27963;
    assign _e_4845 = \cfg [73];
    assign _e_27974 = {_e_4841};
    assign _e_27975 = {_e_4845};
    assign _e_27973 = _e_27974 & _e_27975;
    assign _e_27972 = _e_27973;
    assign _e_4847 = \sample  != \last ;
    assign _e_27986 = {_e_27972};
    assign _e_27987 = {_e_4847};
    assign _e_27985 = _e_27986 & _e_27987;
    assign _e_27984 = _e_27985;
    assign _e_4855 = \ins [7:3];
    assign lhs_n2 = _e_4855;
    assign rhs_n2 = _e_4857;
    assign _e_27997 = lhs_n2 & rhs_n2;
    assign _e_27996 = _e_27997;
    assign _e_4853 = _e_27996 == _e_4858;
    assign _e_4864 = \ins [18:16];
    (* src = "src/sm/main.spade:216,44" *)
    
    \ferisc::sm::decode::op_mov  \op_mov_0 (.output__(_e_4866));
    assign _e_28004 = _e_4864 == _e_4866;
    assign _e_28008 = {\complete };
    assign _e_28009 = {_e_28004};
    assign _e_28007 = _e_28008 & _e_28009;
    assign _e_28006 = _e_28007;
    assign _e_4868 = \ins [10:8];
    assign _e_4867 = _e_4868 == _e_4870;
    assign _e_28020 = {_e_28006};
    assign _e_28021 = {_e_4867};
    assign _e_28019 = _e_28020 & _e_28021;
    assign _e_28018 = _e_28019;
    (* src = "src/sm/main.spade:216,78" *)
    
    \ferisc::sm::mov::crc_order  \crc_order_0 (.cfg_i(\cfg ), .word_i(\mov_val ), .output__(_e_4873));
    assign _e_4872 = {1'd1, _e_4873};
    assign _e_4877 = {1'd0, 32'bX};
    assign _e_4859 = _e_28018 ? _e_4872 : _e_4877;
    assign _e_4834 = {\step , \slot , \complete , \sample , _e_27984, \tx_bit , \tx_line , \rx_bit , _e_4853, _e_4859};
    (* src = "src/sm/main.spade:206,22" *)
    
    \ferisc::sm::line_coder::next_coder  \next_coder_0 (.line_i(\line ), .cfg_i(\cfg ), .c_i(\coder ), .e_i(_e_4834), .output__(\coder_next ));
    assign _e_4884 = \i [92];
    assign _e_4889 = \coder_next [42:11];
    assign _e_4883 = _e_4884 ? _e_4887 : _e_4889;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crc  <= _e_4882;
        end
        else begin
            \crc  <= _e_4883;
        end
    end
    assign _e_4896 = \i [92];
    assign _e_4901 = \coder_next [10:8];
    assign _e_4895 = _e_4896 ? _e_4899 : _e_4901;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \run  <= _e_4894;
        end
        else begin
            \run  <= _e_4895;
        end
    end
    assign _e_4908 = \i [92];
    assign _e_4913 = \coder_next [7];
    assign _e_4907 = _e_4908 ? _e_4911 : _e_4913;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \level  <= _e_4906;
        end
        else begin
            \level  <= _e_4907;
        end
    end
    assign _e_4920 = \i [92];
    assign _e_4925 = \coder_next [6];
    assign _e_4919 = _e_4920 ? _e_4923 : _e_4925;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \half  <= _e_4918;
        end
        else begin
            \half  <= _e_4919;
        end
    end
    assign _e_4932 = \i [92];
    assign _e_4937 = \coder_next [5];
    assign _e_4931 = _e_4932 ? _e_4935 : _e_4937;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \last  <= _e_4930;
        end
        else begin
            \last  <= _e_4931;
        end
    end
    assign _e_4944 = \i [92];
    assign _e_4949 = \coder_next [4:0];
    assign _e_4943 = _e_4944 ? _e_4947 : _e_4949;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pace  <= _e_4942;
        end
        else begin
            \pace  <= _e_4943;
        end
    end
    assign _e_4955 = \pins [63:48];
    assign _e_4957 = \pins [47:32];
    assign _e_4959 = \pins [31:16];
    assign _e_4961 = \pins [15:0];
    assign _e_4965 = \osr_next [0];
    assign _e_28030 = {\complete };
    assign _e_28031 = {_e_4965};
    assign _e_28029 = _e_28030 & _e_28031;
    assign _e_4963 = _e_28029;
    assign _e_4970 = \isr_next [32:0];
    assign _e_4973 = {1'd0, 32'bX};
    assign _e_4967 = \complete  ? _e_4970 : _e_4973;
    (* src = "src/sm/main.spade:235,18" *)
    
    \ferisc::sm::irq::irq_sets  \irq_sets_0 (.ins_i(\ins ), .complete_i(\complete ), .output__(_e_4974));
    (* src = "src/sm/main.spade:236,18" *)
    
    \ferisc::sm::irq::irq_clears  \irq_clears_0 (.ins_i(\ins ), .cfg_i(\cfg ), .complete_i(\complete ), .wait_expired_i(\wait_expired ), .jmp_taken_i(\jump ), .output__(_e_4977));
    assign _e_4986 = \i [74:58];
    assign __n3 = _e_4986[15:0];
    assign _e_28043 = _e_4986[16] == 1'd1;
    assign _e_28045 = _e_28043 && _e_28044;
    assign _e_28046 = _e_4986[16] == 1'd0;
    always_comb begin
        priority casez ({_e_28045, _e_28046})
            2'b1?: _e_4985 = _e_28040;
            2'b01: _e_4985 = _e_28042;
            2'b?: _e_4985 = 1'dx;
        endcase
    end
    assign _e_28054 = {\complete };
    assign _e_28055 = {_e_4985};
    assign _e_28053 = _e_28054 & _e_28055;
    assign _e_4983 = _e_28053;
    assign _e_4994 = \ins [18:16];
    (* src = "src/sm/main.spade:239,40" *)
    
    \ferisc::sm::decode::op_in  \op_in_0 (.output__(_e_4996));
    assign _e_28062 = _e_4994 == _e_4996;
    assign _e_28066 = {_e_28062};
    assign _e_28067 = {\in_stall };
    assign _e_28065 = _e_28066 & _e_28067;
    assign _e_28064 = _e_28065;
    assign _e_5000 = \ins [18:16];
    (* src = "src/sm/main.spade:239,75" *)
    
    \ferisc::sm::decode::op_push_pull  \op_push_pull_0 (.output__(_e_5002));
    assign _e_4999 = _e_5000 == _e_5002;
    assign _e_28078 = {_e_4999};
    assign _e_28079 = {\push_full };
    assign _e_28077 = _e_28078 & _e_28079;
    assign _e_4998 = _e_28077;
    assign _e_28088 = {_e_28064};
    assign _e_28089 = {_e_4998};
    assign _e_28087 = _e_28088 | _e_28089;
    assign _e_28086 = _e_28087;
    assign _e_28098 = {\issue };
    assign _e_28099 = {_e_28086};
    assign _e_28097 = _e_28098 & _e_28099;
    assign _e_28096 = _e_28097;
    assign _e_5009 = \ins [18:16];
    (* src = "src/sm/main.spade:240,40" *)
    
    \ferisc::sm::decode::op_out  \op_out_0 (.output__(_e_5011));
    assign _e_5008 = _e_5009 == _e_5011;
    assign _e_28110 = {_e_5008};
    assign _e_28111 = {\out_stall };
    assign _e_28109 = _e_28110 & _e_28111;
    assign _e_5007 = _e_28109;
    assign _e_5015 = \ins [18:16];
    (* src = "src/sm/main.spade:240,77" *)
    
    \ferisc::sm::decode::op_push_pull  \op_push_pull_1 (.output__(_e_5017));
    assign _e_28118 = _e_5015 == _e_5017;
    assign _e_28122 = {_e_28118};
    assign _e_28123 = {\pull_stall };
    assign _e_28121 = _e_28122 & _e_28123;
    assign _e_28120 = _e_28121;
    assign _e_28132 = {_e_5007};
    assign _e_28133 = {_e_28120};
    assign _e_28131 = _e_28132 | _e_28133;
    assign _e_5006 = _e_28131;
    assign _e_28142 = {\issue };
    assign _e_28143 = {_e_5006};
    assign _e_28141 = _e_28142 & _e_28143;
    assign _e_5004 = _e_28141;
    assign _e_4951 = {\late , \pc , \fetch_addr , _e_4955, _e_4957, _e_4959, _e_4961, _e_4963, _e_4967, _e_4974, _e_4977, _e_4983, \stuff_err , _e_28096, _e_5004};
    assign output__ = _e_4951;
endmodule


module \ferisc::sm::shift::in_source  (
        input[18:0] ins_i,
        input[139:0] r_i,
        input[31:0] in_pins_i,
        input coded_in_i,
        input rx_bit_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::in_source )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[31:0] \in_pins ;
    assign \in_pins  = in_pins_i;
    logic \coded_in ;
    assign \coded_in  = coded_in_i;
    logic \rx_bit ;
    assign \rx_bit  = rx_bit_i;
    (* src = "src/sm/shift.spade:12,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7095 = 0;
    logic _e_7094;
    localparam[31:0] _e_5030 = 32'd1;
    localparam[31:0] _e_5032 = 32'd0;
    (* src = "src/sm/shift.spade:13,28" *)
    logic[31:0] _e_5027;
    (* src = "src/sm/shift.spade:13,14" *)
    logic[31:0] _e_5024;
    localparam[2:0] _e_7097 = 1;
    logic _e_7096;
    (* src = "src/sm/shift.spade:14,14" *)
    logic[31:0] _e_5036;
    localparam[2:0] _e_7099 = 2;
    logic _e_7098;
    (* src = "src/sm/shift.spade:15,14" *)
    logic[31:0] _e_5039;
    localparam[2:0] _e_7101 = 6;
    logic _e_7100;
    (* src = "src/sm/shift.spade:16,14" *)
    logic[31:0] _e_5042;
    localparam[2:0] _e_7103 = 7;
    logic _e_7102;
    (* src = "src/sm/shift.spade:17,14" *)
    logic[31:0] _e_5045;
    localparam[0:0] _e_7104 = 1;
    localparam[31:0] _e_5048 = 32'd0;
    (* src = "src/sm/shift.spade:12,5" *)
    logic[31:0] _e_5020;
    assign \_  = \ins [10:8];
    assign _e_7094 = \_  == _e_7095;
    assign _e_5027 = \rx_bit  ? _e_5030 : _e_5032;
    assign _e_5024 = \coded_in  ? _e_5027 : \in_pins ;
    assign _e_7096 = \_  == _e_7097;
    assign _e_5036 = \r [139:108];
    assign _e_7098 = \_  == _e_7099;
    assign _e_5039 = \r [107:76];
    assign _e_7100 = \_  == _e_7101;
    assign _e_5042 = \r [75:44];
    assign _e_7102 = \_  == _e_7103;
    assign _e_5045 = \r [37:6];
    always_comb begin
        priority casez ({_e_7094, _e_7096, _e_7098, _e_7100, _e_7102, _e_7104})
            6'b1?????: _e_5020 = _e_5024;
            6'b01????: _e_5020 = _e_5036;
            6'b001???: _e_5020 = _e_5039;
            6'b0001??: _e_5020 = _e_5042;
            6'b00001?: _e_5020 = _e_5045;
            6'b000001: _e_5020 = _e_5048;
            6'b?: _e_5020 = 32'dx;
        endcase
    end
    assign output__ = _e_5020;
endmodule


module \ferisc::sm::shift::in_autopush  (
        input[166:0] cfg_i,
        input[5:0] isr_count_i,
        input[5:0] cnt_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::shift::in_autopush )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[5:0] \isr_count ;
    assign \isr_count  = isr_count_i;
    logic[5:0] \cnt ;
    assign \cnt  = cnt_i;
    (* src = "src/sm/shift.spade:25,46" *)
    logic[5:0] _e_5053;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_5051;
    localparam[5:0] _e_5056 = 0;
    (* src = "src/sm/shift.spade:25,77" *)
    logic[5:0] _e_5059;
    (* src = "src/sm/shift.spade:25,77" *)
    logic[5:0] _e_5058;
    (* src = "src/sm/shift.spade:25,30" *)
    logic[5:0] \push_need ;
    (* src = "src/sm/shift.spade:26,5" *)
    logic _e_5064;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_5066;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28156;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28157;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28155;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5063;
    assign _e_5053 = \cfg [116:111];
    assign _e_5051 = \isr_count  >= _e_5053;
    assign _e_5059 = \cfg [116:111];
    (* src = "src/sm/shift.spade:25,77" *)
    
    \core::ops::impl#81::wrapping_sub[2614]  \wrapping_sub_0 (.self_i(_e_5059), .rhs_i(\isr_count ), .output__(_e_5058));
    assign \push_need  = _e_5051 ? _e_5056 : _e_5058;
    assign _e_5064 = \cfg [120];
    assign _e_5066 = \cnt  >= \push_need ;
    assign _e_28156 = {_e_5064};
    assign _e_28157 = {_e_5066};
    assign _e_28155 = _e_28156 & _e_28157;
    assign _e_5063 = _e_28155;
    assign output__ = _e_5063;
endmodule


module \ferisc::sm::shift::out_source  (
        input[166:0] cfg_i,
        input[125:0] i_i,
        input[139:0] r_i,
        input osr_exhausted_i,
        output[38:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::out_source )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic \osr_exhausted ;
    assign \osr_exhausted  = osr_exhausted_i;
    (* src = "src/sm/shift.spade:37,18" *)
    logic _e_5071;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28166;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28167;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28165;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \refill ;
    (* src = "src/sm/shift.spade:40,26" *)
    logic[31:0] _e_5080;
    (* src = "src/sm/shift.spade:40,45" *)
    logic[31:0] _e_5083;
    (* src = "src/sm/shift.spade:40,14" *)
    logic[31:0] _e_5077;
    localparam[5:0] _e_5088 = 0;
    (* src = "src/sm/shift.spade:41,45" *)
    logic[5:0] _e_5090;
    (* src = "src/sm/shift.spade:41,20" *)
    logic[5:0] _e_5085;
    (* src = "src/sm/shift.spade:38,5" *)
    logic[38:0] _e_5075;
    assign _e_5071 = \cfg [119];
    assign _e_28166 = {_e_5071};
    assign _e_28167 = {\osr_exhausted };
    assign _e_28165 = _e_28166 & _e_28167;
    assign \refill  = _e_28165;
    assign _e_5080 = \i [33:2];
    assign _e_5083 = \r [37:6];
    assign _e_5077 = \refill  ? _e_5080 : _e_5083;
    assign _e_5090 = \r [5:0];
    assign _e_5085 = \refill  ? _e_5088 : _e_5090;
    assign _e_5075 = {\refill , _e_5077, _e_5085};
    assign output__ = _e_5075;
endmodule


module \ferisc::sm::shift::out_bits  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[31:0] osr_i,
        input[31:0] cnt_mask_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::out_bits )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[31:0] \osr ;
    assign \osr  = osr_i;
    logic[31:0] \cnt_mask ;
    assign \cnt_mask  = cnt_mask_i;
    (* src = "src/sm/shift.spade:48,8" *)
    logic _e_5094;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28177;
    logic[31:0] _e_28176;
    (* src = "src/sm/shift.spade:48,60" *)
    logic[4:0] _e_5104;
    (* src = "src/sm/shift.spade:48,48" *)
    logic[31:0] _e_5102;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28185;
    logic[31:0] _e_28184;
    (* src = "src/sm/shift.spade:48,5" *)
    logic[31:0] _e_5093;
    assign _e_5094 = \cfg [117];
    assign \lhs  = \osr ;
    assign \rhs  = \cnt_mask ;
    assign _e_28177 = \lhs  & \rhs ;
    assign _e_28176 = _e_28177;
    assign _e_5104 = \ins [7:3];
    (* src = "src/sm/shift.spade:48,48" *)
    
    \ferisc::bits::rotl32  \rotl32_0 (.v_i(\osr ), .s_i(_e_5104), .output__(_e_5102));
    assign lhs_n1 = _e_5102;
    assign rhs_n1 = \cnt_mask ;
    assign _e_28185 = lhs_n1 & rhs_n1;
    assign _e_28184 = _e_28185;
    assign _e_5093 = _e_5094 ? _e_28176 : _e_28184;
    assign output__ = _e_5093;
endmodule


module \ferisc::sm::shift::rotate_shared  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[31:0] isr_i,
        input[31:0] in_data_i,
        input[31:0] osr_i,
        input[31:0] cnt_mask_i,
        output[63:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::rotate_shared )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[31:0] \isr ;
    assign \isr  = isr_i;
    logic[31:0] \in_data ;
    assign \in_data  = in_data_i;
    logic[31:0] \osr ;
    assign \osr  = osr_i;
    logic[31:0] \cnt_mask ;
    assign \cnt_mask  = cnt_mask_i;
    (* src = "src/sm/shift.spade:63,17" *)
    logic[2:0] _e_5109;
    (* src = "src/sm/shift.spade:63,27" *)
    logic[2:0] _e_5111;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \is_in ;
    (* src = "src/sm/shift.spade:64,28" *)
    logic _e_5116;
    (* src = "src/sm/shift.spade:64,50" *)
    logic _e_5119;
    (* src = "src/sm/shift.spade:64,17" *)
    logic \right ;
    (* src = "src/sm/shift.spade:66,12" *)
    logic _e_5126;
    logic[31:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28194;
    logic[31:0] _e_28193;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28201;
    logic[31:0] _e_28200;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28209;
    logic[31:0] _e_5129;
    (* src = "src/sm/shift.spade:66,9" *)
    logic[31:0] _e_5125;
    (* src = "src/sm/shift.spade:68,12" *)
    logic _e_5139;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28216;
    logic[31:0] _e_28215;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28223;
    logic[31:0] _e_28222;
    (* src = "src/sm/shift.spade:68,9" *)
    logic[31:0] _e_5138;
    (* src = "src/sm/shift.spade:65,15" *)
    logic[31:0] \src ;
    (* src = "src/sm/shift.spade:70,38" *)
    logic[4:0] _e_5152;
    localparam[4:0] _e_5156 = 0;
    (* src = "src/sm/shift.spade:70,62" *)
    logic[4:0] _e_5157;
    (* src = "src/sm/shift.spade:70,55" *)
    logic[4:0] _e_5155;
    (* src = "src/sm/shift.spade:70,27" *)
    logic[4:0] \amount ;
    (* src = "src/sm/shift.spade:71,15" *)
    logic[31:0] \rot ;
    (* src = "src/sm/shift.spade:73,17" *)
    logic _e_5166;
    logic[31:0] bits_n2;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28230;
    logic[31:0] _e_5174;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28237;
    logic[31:0] _e_5172;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28245;
    logic[31:0] _e_5171;
    (* src = "src/sm/shift.spade:73,14" *)
    logic[31:0] _e_5165;
    (* src = "src/sm/shift.spade:74,17" *)
    logic _e_5178;
    logic[31:0] bits_n3;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28252;
    logic[31:0] _e_5185;
    logic[31:0] lhs_n5;
    logic[31:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28259;
    logic[31:0] _e_5183;
    (* src = "src/sm/shift.spade:74,14" *)
    logic[31:0] _e_5177;
    (* src = "src/sm/shift.spade:72,5" *)
    logic[63:0] _e_5164;
    assign _e_5109 = \ins [18:16];
    (* src = "src/sm/shift.spade:63,27" *)
    
    \ferisc::sm::decode::op_in  \op_in_0 (.output__(_e_5111));
    assign \is_in  = _e_5109 == _e_5111;
    assign _e_5116 = \cfg [118];
    assign _e_5119 = \cfg [117];
    assign \right  = \is_in  ? _e_5116 : _e_5119;
    assign _e_5126 = \cfg [118];
    assign \bits  = \cnt_mask ;
    assign _e_28194 = ~\bits ;
    assign _e_28193 = _e_28194;
    assign \lhs  = \isr ;
    assign \rhs  = _e_28193;
    assign _e_28201 = \lhs  & \rhs ;
    assign _e_28200 = _e_28201;
    assign lhs_n1 = _e_28200;
    assign rhs_n1 = \in_data ;
    assign _e_28209 = lhs_n1 | rhs_n1;
    assign _e_5129 = _e_28209;
    assign _e_5125 = _e_5126 ? _e_5129 : \isr ;
    assign _e_5139 = \cfg [117];
    assign bits_n1 = \cnt_mask ;
    assign _e_28216 = ~bits_n1;
    assign _e_28215 = _e_28216;
    assign lhs_n2 = \osr ;
    assign rhs_n2 = _e_28215;
    assign _e_28223 = lhs_n2 & rhs_n2;
    assign _e_28222 = _e_28223;
    assign _e_5138 = _e_5139 ? _e_28222 : \osr ;
    assign \src  = \is_in  ? _e_5125 : _e_5138;
    assign _e_5152 = \ins [7:3];
    assign _e_5157 = \ins [7:3];
    (* src = "src/sm/shift.spade:70,55" *)
    
    \core::ops::impl#81::wrapping_sub[2613]  \wrapping_sub_0 (.self_i(_e_5156), .rhs_i(_e_5157), .output__(_e_5155));
    assign \amount  = \right  ? _e_5152 : _e_5155;
    (* src = "src/sm/shift.spade:71,15" *)
    
    \ferisc::bits::rotr32  \rotr32_0 (.v_i(\src ), .s_i(\amount ), .output__(\rot ));
    assign _e_5166 = \cfg [118];
    assign bits_n2 = \cnt_mask ;
    assign _e_28230 = ~bits_n2;
    assign _e_5174 = _e_28230;
    assign lhs_n3 = \rot ;
    assign rhs_n3 = _e_5174;
    assign _e_28237 = lhs_n3 & rhs_n3;
    assign _e_5172 = _e_28237;
    assign lhs_n4 = _e_5172;
    assign rhs_n4 = \in_data ;
    assign _e_28245 = lhs_n4 | rhs_n4;
    assign _e_5171 = _e_28245;
    assign _e_5165 = _e_5166 ? \rot  : _e_5171;
    assign _e_5178 = \cfg [117];
    assign bits_n3 = \cnt_mask ;
    assign _e_28252 = ~bits_n3;
    assign _e_5185 = _e_28252;
    assign lhs_n5 = \rot ;
    assign rhs_n5 = _e_5185;
    assign _e_28259 = lhs_n5 & rhs_n5;
    assign _e_5183 = _e_28259;
    assign _e_5177 = _e_5178 ? \rot  : _e_5183;
    assign _e_5164 = {_e_5165, _e_5177};
    assign output__ = _e_5164;
endmodule


module \ferisc::sm::shift::push_pull  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[139:0] r_i,
        input osr_exhausted_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::push_pull )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic \osr_exhausted ;
    assign \osr_exhausted  = osr_exhausted_i;
    (* src = "src/sm/shift.spade:89,16" *)
    logic _e_5189;
    (* src = "src/sm/shift.spade:90,16" *)
    logic _e_5193;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28266;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28265;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28264;
    (* src = "src/sm/shift.spade:90,30" *)
    logic _e_5197;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28274;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28273;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5196;
    (* src = "src/sm/shift.spade:90,42" *)
    logic[5:0] _e_5200;
    (* src = "src/sm/shift.spade:90,57" *)
    logic[5:0] _e_5202;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_5199;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28284;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28285;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28283;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5195;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28294;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28295;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28293;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5191;
    (* src = "src/sm/shift.spade:91,15" *)
    logic _e_5205;
    (* src = "src/sm/shift.spade:91,29" *)
    logic _e_5209;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28304;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28303;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28302;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28312;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28313;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28311;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5207;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28322;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28323;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28321;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28320;
    (* src = "src/sm/shift.spade:88,5" *)
    logic[2:0] _e_5188;
    assign _e_5189 = \ins [0];
    assign _e_5193 = \ins [2];
    assign _e_28266 = {_e_5193};
    assign _e_28265 = ~_e_28266;
    assign _e_28264 = _e_28265;
    assign _e_5197 = \ins [1];
    assign _e_28274 = {_e_5197};
    assign _e_28273 = ~_e_28274;
    assign _e_5196 = _e_28273;
    assign _e_5200 = \r [43:38];
    assign _e_5202 = \cfg [116:111];
    assign _e_5199 = _e_5200 >= _e_5202;
    assign _e_28284 = {_e_5196};
    assign _e_28285 = {_e_5199};
    assign _e_28283 = _e_28284 | _e_28285;
    assign _e_5195 = _e_28283;
    assign _e_28294 = {_e_28264};
    assign _e_28295 = {_e_5195};
    assign _e_28293 = _e_28294 & _e_28295;
    assign _e_5191 = _e_28293;
    assign _e_5205 = \ins [2];
    assign _e_5209 = \ins [1];
    assign _e_28304 = {_e_5209};
    assign _e_28303 = ~_e_28304;
    assign _e_28302 = _e_28303;
    assign _e_28312 = {_e_28302};
    assign _e_28313 = {\osr_exhausted };
    assign _e_28311 = _e_28312 | _e_28313;
    assign _e_5207 = _e_28311;
    assign _e_28322 = {_e_5205};
    assign _e_28323 = {_e_5207};
    assign _e_28321 = _e_28322 & _e_28323;
    assign _e_28320 = _e_28321;
    assign _e_5188 = {_e_5189, _e_5191, _e_28320};
    assign output__ = _e_5188;
endmodule


module \ferisc::sm::shift::next_isr  (
        input[18:0] ins_i,
        input[125:0] i_i,
        input[139:0] r_i,
        input[5:0] cnt_i,
        input autopush_i,
        input[31:0] in_isr_i,
        input[2:0] pp_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        output[70:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::next_isr )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[5:0] \cnt ;
    assign \cnt  = cnt_i;
    logic \autopush ;
    assign \autopush  = autopush_i;
    logic[31:0] \in_isr ;
    assign \in_isr  = in_isr_i;
    logic[2:0] \pp ;
    assign \pp  = pp_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    (* src = "src/sm/shift.spade:106,24" *)
    logic[31:0] _e_5214;
    (* src = "src/sm/shift.spade:106,31" *)
    logic[5:0] _e_5216;
    (* src = "src/sm/shift.spade:106,44" *)
    logic[32:0] _e_5218;
    (* src = "src/sm/shift.spade:106,16" *)
    logic[70:0] \same ;
    (* src = "src/sm/shift.spade:107,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7106 = 2;
    logic _e_7105;
    localparam[31:0] _e_5228 = 32'd0;
    localparam[5:0] _e_5229 = 0;
    (* src = "src/sm/shift.spade:109,36" *)
    logic[32:0] _e_5230;
    (* src = "src/sm/shift.spade:109,17" *)
    logic[70:0] _e_5227;
    (* src = "src/sm/shift.spade:111,43" *)
    logic[5:0] _e_5236;
    (* src = "src/sm/shift.spade:111,33" *)
    logic[5:0] _e_5235;
    (* src = "src/sm/shift.spade:111,62" *)
    logic[32:0] _e_5239;
    (* src = "src/sm/shift.spade:111,17" *)
    logic[70:0] _e_5233;
    (* src = "src/sm/shift.spade:108,14" *)
    logic[70:0] _e_5224;
    localparam[2:0] _e_7108 = 3;
    logic _e_7107;
    (* src = "src/sm/shift.spade:113,17" *)
    logic[2:0] _e_5243;
    localparam[2:0] _e_5245 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5242;
    (* src = "src/sm/shift.spade:113,57" *)
    logic[32:0] _e_5250;
    (* src = "src/sm/shift.spade:113,34" *)
    logic[70:0] _e_5247;
    (* src = "src/sm/shift.spade:113,14" *)
    logic[70:0] _e_5241;
    localparam[2:0] _e_7110 = 4;
    logic _e_7109;
    (* src = "src/sm/shift.spade:114,17" *)
    logic _e_5255;
    localparam[31:0] _e_5259 = 32'd0;
    localparam[5:0] _e_5260 = 0;
    (* src = "src/sm/shift.spade:114,49" *)
    logic _e_5262;
    (* src = "src/sm/shift.spade:114,61" *)
    logic[32:0] _e_5265;
    (* src = "src/sm/shift.spade:114,80" *)
    logic[31:0] _e_5268;
    (* src = "src/sm/shift.spade:114,75" *)
    logic[32:0] _e_5267;
    (* src = "src/sm/shift.spade:114,46" *)
    logic[32:0] _e_5261;
    (* src = "src/sm/shift.spade:114,27" *)
    logic[70:0] _e_5258;
    (* src = "src/sm/shift.spade:114,14" *)
    logic[70:0] _e_5254;
    localparam[2:0] _e_7112 = 5;
    logic _e_7111;
    (* src = "src/sm/shift.spade:115,17" *)
    logic[2:0] _e_5275;
    localparam[2:0] _e_5277 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28332;
    localparam[5:0] _e_5281 = 0;
    (* src = "src/sm/shift.spade:115,56" *)
    logic[32:0] _e_5282;
    (* src = "src/sm/shift.spade:115,34" *)
    logic[70:0] _e_5279;
    (* src = "src/sm/shift.spade:115,14" *)
    logic[70:0] _e_5273;
    localparam[0:0] _e_7113 = 1;
    (* src = "src/sm/shift.spade:107,5" *)
    logic[70:0] _e_5220;
    assign _e_5214 = \r [75:44];
    assign _e_5216 = \r [43:38];
    assign _e_5218 = {1'd0, 32'bX};
    assign \same  = {_e_5214, _e_5216, _e_5218};
    assign \_  = \ins [18:16];
    assign _e_7105 = \_  == _e_7106;
    assign _e_5230 = {1'd1, \in_isr };
    assign _e_5227 = {_e_5228, _e_5229, _e_5230};
    assign _e_5236 = \r [43:38];
    (* src = "src/sm/shift.spade:111,33" *)
    
    \ferisc::bits::sat_add32  \sat_add32_0 (.a_i(_e_5236), .b_i(\cnt ), .output__(_e_5235));
    assign _e_5239 = {1'd0, 32'bX};
    assign _e_5233 = {\in_isr , _e_5235, _e_5239};
    assign _e_5224 = \autopush  ? _e_5227 : _e_5233;
    assign _e_7107 = \_  == _e_7108;
    assign _e_5243 = \ins [10:8];
    assign _e_5242 = _e_5243 == _e_5245;
    assign _e_5250 = {1'd0, 32'bX};
    assign _e_5247 = {\out_data , \cnt , _e_5250};
    assign _e_5241 = _e_5242 ? _e_5247 : \same ;
    assign _e_7109 = \_  == _e_7110;
    assign _e_5255 = \pp [1];
    assign _e_5262 = \i [0];
    assign _e_5265 = {1'd0, 32'bX};
    assign _e_5268 = \r [75:44];
    assign _e_5267 = {1'd1, _e_5268};
    assign _e_5261 = _e_5262 ? _e_5265 : _e_5267;
    assign _e_5258 = {_e_5259, _e_5260, _e_5261};
    assign _e_5254 = _e_5255 ? _e_5258 : \same ;
    assign _e_7111 = \_  == _e_7112;
    assign _e_5275 = \ins [10:8];
    assign _e_28332 = _e_5275 == _e_5277;
    assign _e_5282 = {1'd0, 32'bX};
    assign _e_5279 = {\mov_val , _e_5281, _e_5282};
    assign _e_5273 = _e_28332 ? _e_5279 : \same ;
    always_comb begin
        priority casez ({_e_7105, _e_7107, _e_7109, _e_7111, _e_7113})
            5'b1????: _e_5220 = _e_5224;
            5'b01???: _e_5220 = _e_5241;
            5'b001??: _e_5220 = _e_5254;
            5'b0001?: _e_5220 = _e_5273;
            5'b00001: _e_5220 = \same ;
            5'b?: _e_5220 = 71'dx;
        endcase
    end
    assign output__ = _e_5220;
endmodule


module \ferisc::sm::shift::next_osr  (
        input[18:0] ins_i,
        input[125:0] i_i,
        input[139:0] r_i,
        input[5:0] cnt_i,
        input[38:0] out_i,
        input[31:0] out_osr_i,
        input[2:0] pp_i,
        input[31:0] mov_val_i,
        output[38:0] output__
    );
    `COCOTB_CODE( ferisc::sm::shift::next_osr )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[5:0] \cnt ;
    assign \cnt  = cnt_i;
    logic[38:0] \out ;
    assign \out  = out_i;
    logic[31:0] \out_osr ;
    assign \out_osr  = out_osr_i;
    logic[2:0] \pp ;
    assign \pp  = pp_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    (* src = "src/sm/shift.spade:131,24" *)
    logic[31:0] _e_5289;
    (* src = "src/sm/shift.spade:131,31" *)
    logic[5:0] _e_5291;
    localparam[0:0] _e_5293 = 0;
    (* src = "src/sm/shift.spade:131,16" *)
    logic[38:0] \same ;
    (* src = "src/sm/shift.spade:132,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7115 = 3;
    logic _e_7114;
    (* src = "src/sm/shift.spade:133,41" *)
    logic[5:0] _e_5302;
    (* src = "src/sm/shift.spade:133,31" *)
    logic[5:0] _e_5301;
    (* src = "src/sm/shift.spade:133,62" *)
    logic _e_5305;
    (* src = "src/sm/shift.spade:133,14" *)
    logic[38:0] _e_5299;
    localparam[2:0] _e_7117 = 4;
    logic _e_7116;
    (* src = "src/sm/shift.spade:135,17" *)
    logic _e_5309;
    (* src = "src/sm/shift.spade:136,20" *)
    logic _e_5313;
    (* src = "src/sm/shift.spade:136,41" *)
    logic[31:0] _e_5317;
    localparam[5:0] _e_5319 = 0;
    localparam[0:0] _e_5320 = 0;
    (* src = "src/sm/shift.spade:136,33" *)
    logic[38:0] _e_5316;
    (* src = "src/sm/shift.spade:136,75" *)
    logic[31:0] _e_5323;
    localparam[5:0] _e_5325 = 0;
    localparam[0:0] _e_5326 = 1;
    (* src = "src/sm/shift.spade:136,67" *)
    logic[38:0] _e_5322;
    (* src = "src/sm/shift.spade:136,17" *)
    logic[38:0] _e_5312;
    (* src = "src/sm/shift.spade:135,14" *)
    logic[38:0] _e_5308;
    localparam[2:0] _e_7119 = 5;
    logic _e_7118;
    (* src = "src/sm/shift.spade:140,17" *)
    logic[2:0] _e_5332;
    localparam[2:0] _e_5334 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28334;
    localparam[5:0] _e_5338 = 0;
    localparam[0:0] _e_5339 = 0;
    (* src = "src/sm/shift.spade:140,34" *)
    logic[38:0] _e_5336;
    (* src = "src/sm/shift.spade:140,14" *)
    logic[38:0] _e_5330;
    localparam[0:0] _e_7120 = 1;
    (* src = "src/sm/shift.spade:132,5" *)
    logic[38:0] _e_5295;
    assign _e_5289 = \r [37:6];
    assign _e_5291 = \r [5:0];
    assign \same  = {_e_5289, _e_5291, _e_5293};
    assign \_  = \ins [18:16];
    assign _e_7114 = \_  == _e_7115;
    assign _e_5302 = \out [5:0];
    (* src = "src/sm/shift.spade:133,31" *)
    
    \ferisc::bits::sat_add32  \sat_add32_0 (.a_i(_e_5302), .b_i(\cnt ), .output__(_e_5301));
    assign _e_5305 = \out [38];
    assign _e_5299 = {\out_osr , _e_5301, _e_5305};
    assign _e_7116 = \_  == _e_7117;
    assign _e_5309 = \pp [0];
    assign _e_5313 = \i [1];
    assign _e_5317 = \r [139:108];
    assign _e_5316 = {_e_5317, _e_5319, _e_5320};
    assign _e_5323 = \i [33:2];
    assign _e_5322 = {_e_5323, _e_5325, _e_5326};
    assign _e_5312 = _e_5313 ? _e_5316 : _e_5322;
    assign _e_5308 = _e_5309 ? _e_5312 : \same ;
    assign _e_7118 = \_  == _e_7119;
    assign _e_5332 = \ins [10:8];
    assign _e_28334 = _e_5332 == _e_5334;
    assign _e_5336 = {\mov_val , _e_5338, _e_5339};
    assign _e_5330 = _e_28334 ? _e_5336 : \same ;
    always_comb begin
        priority casez ({_e_7114, _e_7116, _e_7118, _e_7120})
            4'b1???: _e_5295 = _e_5299;
            4'b01??: _e_5295 = _e_5308;
            4'b001?: _e_5295 = _e_5330;
            4'b0001: _e_5295 = \same ;
            4'b?: _e_5295 = 39'dx;
        endcase
    end
    assign output__ = _e_5295;
endmodule


module \ferisc::sm::irq::irq_sets  (
        input[18:0] ins_i,
        input complete_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::sm::irq::irq_sets )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic \complete ;
    assign \complete  = complete_i;
    (* src = "src/sm/irq.spade:12,20" *)
    logic[2:0] _e_5350;
    (* src = "src/sm/irq.spade:12,30" *)
    logic[2:0] _e_5352;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28336;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28340;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28341;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28339;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5347;
    (* src = "src/sm/irq.spade:12,43" *)
    logic _e_5354;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28350;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28349;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28348;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28358;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28359;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28357;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28356;
    (* src = "src/sm/irq.spade:12,68" *)
    logic[4:0] _e_5359;
    (* src = "src/sm/irq.spade:12,62" *)
    logic[2:0] _e_5358;
    (* src = "src/sm/irq.spade:12,54" *)
    logic[7:0] _e_5357;
    localparam[7:0] _e_5362 = 0;
    (* src = "src/sm/irq.spade:12,5" *)
    logic[7:0] _e_5345;
    assign _e_5350 = \ins [18:16];
    (* src = "src/sm/irq.spade:12,30" *)
    
    \ferisc::sm::decode::op_irq  \op_irq_0 (.output__(_e_5352));
    assign _e_28336 = _e_5350 == _e_5352;
    assign _e_28340 = {\complete };
    assign _e_28341 = {_e_28336};
    assign _e_28339 = _e_28340 & _e_28341;
    assign _e_5347 = _e_28339;
    assign _e_5354 = \ins [1];
    assign _e_28350 = {_e_5354};
    assign _e_28349 = ~_e_28350;
    assign _e_28348 = _e_28349;
    assign _e_28358 = {_e_5347};
    assign _e_28359 = {_e_28348};
    assign _e_28357 = _e_28358 & _e_28359;
    assign _e_28356 = _e_28357;
    assign _e_5359 = \ins [7:3];
    assign _e_5358 = _e_5359[2:0];
    (* src = "src/sm/irq.spade:12,54" *)
    
    \ferisc::bits::onehot8  \onehot8_0 (.i_i(_e_5358), .output__(_e_5357));
    assign _e_5345 = _e_28356 ? _e_5357 : _e_5362;
    assign output__ = _e_5345;
endmodule


module \ferisc::sm::irq::irq_clears  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input complete_i,
        input wait_expired_i,
        input jmp_taken_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::sm::irq::irq_clears )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic \complete ;
    assign \complete  = complete_i;
    logic \wait_expired ;
    assign \wait_expired  = wait_expired_i;
    logic \jmp_taken ;
    assign \jmp_taken  = jmp_taken_i;
    (* src = "src/sm/irq.spade:18,20" *)
    logic[2:0] _e_5369;
    (* src = "src/sm/irq.spade:18,30" *)
    logic[2:0] _e_5371;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5368;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28370;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28371;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28369;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28368;
    (* src = "src/sm/irq.spade:18,42" *)
    logic _e_5372;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28380;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28381;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28379;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28378;
    (* src = "src/sm/irq.spade:19,23" *)
    logic[4:0] _e_5377;
    (* src = "src/sm/irq.spade:19,17" *)
    logic[2:0] _e_5376;
    (* src = "src/sm/irq.spade:19,9" *)
    logic[7:0] _e_5375;
    (* src = "src/sm/irq.spade:20,27" *)
    logic[2:0] _e_5386;
    (* src = "src/sm/irq.spade:20,37" *)
    logic[2:0] _e_5388;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5385;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28392;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28393;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28391;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5383;
    (* src = "src/sm/irq.spade:20,50" *)
    logic[1:0] _e_5390;
    localparam[1:0] _e_5392 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28400;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28404;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28405;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28403;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5382;
    (* src = "src/sm/irq.spade:20,74" *)
    logic _e_5393;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28414;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28415;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28413;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5381;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28424;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28423;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5395;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28432;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28433;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28431;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28430;
    (* src = "src/sm/irq.spade:21,17" *)
    logic[2:0] _e_5399;
    (* src = "src/sm/irq.spade:21,9" *)
    logic[7:0] _e_5398;
    (* src = "src/sm/irq.spade:22,27" *)
    logic[2:0] _e_5408;
    (* src = "src/sm/irq.spade:22,37" *)
    logic[2:0] _e_5410;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28440;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28444;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28445;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28443;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28442;
    (* src = "src/sm/irq.spade:22,49" *)
    logic[2:0] _e_5412;
    localparam[2:0] _e_5414 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28452;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28456;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28457;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28455;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28454;
    (* src = "src/sm/irq.spade:22,67" *)
    logic _e_5415;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28466;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28467;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28465;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28464;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28476;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28477;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28475;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28474;
    (* src = "src/sm/irq.spade:23,17" *)
    logic[2:0] _e_5420;
    (* src = "src/sm/irq.spade:23,9" *)
    logic[7:0] _e_5419;
    localparam[7:0] _e_5423 = 0;
    (* src = "src/sm/irq.spade:22,12" *)
    logic[7:0] _e_5401;
    (* src = "src/sm/irq.spade:20,12" *)
    logic[7:0] _e_5379;
    (* src = "src/sm/irq.spade:18,5" *)
    logic[7:0] _e_5364;
    assign _e_5369 = \ins [18:16];
    (* src = "src/sm/irq.spade:18,30" *)
    
    \ferisc::sm::decode::op_irq  \op_irq_0 (.output__(_e_5371));
    assign _e_5368 = _e_5369 == _e_5371;
    assign _e_28370 = {\complete };
    assign _e_28371 = {_e_5368};
    assign _e_28369 = _e_28370 & _e_28371;
    assign _e_28368 = _e_28369;
    assign _e_5372 = \ins [1];
    assign _e_28380 = {_e_28368};
    assign _e_28381 = {_e_5372};
    assign _e_28379 = _e_28380 & _e_28381;
    assign _e_28378 = _e_28379;
    assign _e_5377 = \ins [7:3];
    assign _e_5376 = _e_5377[2:0];
    (* src = "src/sm/irq.spade:19,9" *)
    
    \ferisc::bits::onehot8  \onehot8_0 (.i_i(_e_5376), .output__(_e_5375));
    assign _e_5386 = \ins [18:16];
    (* src = "src/sm/irq.spade:20,37" *)
    
    \ferisc::sm::decode::op_wait  \op_wait_0 (.output__(_e_5388));
    assign _e_5385 = _e_5386 == _e_5388;
    assign _e_28392 = {\complete };
    assign _e_28393 = {_e_5385};
    assign _e_28391 = _e_28392 & _e_28393;
    assign _e_5383 = _e_28391;
    (* src = "src/sm/irq.spade:20,50" *)
    
    \ferisc::sm::condition::wait_src  \wait_src_0 (.ins_i(\ins ), .output__(_e_5390));
    assign _e_28400 = _e_5390 == _e_5392;
    assign _e_28404 = {_e_5383};
    assign _e_28405 = {_e_28400};
    assign _e_28403 = _e_28404 & _e_28405;
    assign _e_5382 = _e_28403;
    assign _e_5393 = \ins [2];
    assign _e_28414 = {_e_5382};
    assign _e_28415 = {_e_5393};
    assign _e_28413 = _e_28414 & _e_28415;
    assign _e_5381 = _e_28413;
    assign _e_28424 = {\wait_expired };
    assign _e_28423 = ~_e_28424;
    assign _e_5395 = _e_28423;
    assign _e_28432 = {_e_5381};
    assign _e_28433 = {_e_5395};
    assign _e_28431 = _e_28432 & _e_28433;
    assign _e_28430 = _e_28431;
    (* src = "src/sm/irq.spade:21,17" *)
    
    \ferisc::sm::condition::wait_flag  \wait_flag_0 (.ins_i(\ins ), .output__(_e_5399));
    (* src = "src/sm/irq.spade:21,9" *)
    
    \ferisc::bits::onehot8  \onehot8_1 (.i_i(_e_5399), .output__(_e_5398));
    assign _e_5408 = \ins [18:16];
    (* src = "src/sm/irq.spade:22,37" *)
    
    \ferisc::sm::decode::op_jmp  \op_jmp_0 (.output__(_e_5410));
    assign _e_28440 = _e_5408 == _e_5410;
    assign _e_28444 = {\complete };
    assign _e_28445 = {_e_28440};
    assign _e_28443 = _e_28444 & _e_28445;
    assign _e_28442 = _e_28443;
    assign _e_5412 = \ins [10:8];
    assign _e_28452 = _e_5412 == _e_5414;
    assign _e_28456 = {_e_28442};
    assign _e_28457 = {_e_28452};
    assign _e_28455 = _e_28456 & _e_28457;
    assign _e_28454 = _e_28455;
    assign _e_5415 = \cfg [122];
    assign _e_28466 = {_e_28454};
    assign _e_28467 = {_e_5415};
    assign _e_28465 = _e_28466 & _e_28467;
    assign _e_28464 = _e_28465;
    assign _e_28476 = {_e_28464};
    assign _e_28477 = {\jmp_taken };
    assign _e_28475 = _e_28476 & _e_28477;
    assign _e_28474 = _e_28475;
    (* src = "src/sm/irq.spade:23,17" *)
    
    \ferisc::sm::condition::jmp_flag  \jmp_flag_0 (.cfg_i(\cfg ), .output__(_e_5420));
    (* src = "src/sm/irq.spade:23,9" *)
    
    \ferisc::bits::onehot8  \onehot8_2 (.i_i(_e_5420), .output__(_e_5419));
    assign _e_5401 = _e_28474 ? _e_5419 : _e_5423;
    assign _e_5379 = _e_28430 ? _e_5398 : _e_5401;
    assign _e_5364 = _e_28378 ? _e_5375 : _e_5379;
    assign output__ = _e_5364;
endmodule


module \ferisc::sm::next::next_pc  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[7:0] pc_i,
        input forced_i,
        input jmp_taken_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::sm::next::next_pc )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[7:0] \pc ;
    assign \pc  = pc_i;
    logic \forced ;
    assign \forced  = forced_i;
    logic \jmp_taken ;
    assign \jmp_taken  = jmp_taken_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    localparam[7:0] _e_5428 = 5;
    (* src = "src/sm/next.spade:15,31" *)
    logic[7:0] _e_5426;
    (* src = "src/sm/next.spade:15,25" *)
    logic[2:0] \page ;
    (* src = "src/sm/next.spade:16,49" *)
    logic[7:0] _e_5437;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28484;
    (* src = "src/sm/next.spade:16,64" *)
    logic[7:0] _e_5440;
    localparam[7:0] _e_5445 = 1;
    (* src = "src/sm/next.spade:16,89" *)
    logic[7:0] _e_5443;
    (* src = "src/sm/next.spade:16,40" *)
    logic[7:0] _e_5434;
    (* src = "src/sm/next.spade:16,18" *)
    logic[7:0] \pc_seq ;
    (* src = "src/sm/next.spade:17,8" *)
    logic[2:0] _e_5450;
    (* src = "src/sm/next.spade:17,18" *)
    logic[2:0] _e_5452;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28486;
    (* src = "src/sm/next.spade:17,30" *)
    logic[2:0] _e_5454;
    localparam[2:0] _e_5456 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28488;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28492;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28493;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28491;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28490;
    (* src = "src/sm/next.spade:18,9" *)
    logic[7:0] _e_5458;
    (* src = "src/sm/next.spade:19,15" *)
    logic[2:0] _e_5463;
    (* src = "src/sm/next.spade:19,25" *)
    logic[2:0] _e_5465;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28500;
    (* src = "src/sm/next.spade:19,37" *)
    logic[2:0] _e_5467;
    localparam[2:0] _e_5469 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5466;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28506;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28507;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28505;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5461;
    (* src = "src/sm/next.spade:20,9" *)
    logic[7:0] _e_5471;
    (* src = "src/sm/next.spade:21,15" *)
    logic[2:0] _e_5476;
    (* src = "src/sm/next.spade:21,25" *)
    logic[2:0] _e_5478;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5475;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28518;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28519;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28517;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5474;
    (* src = "src/sm/next.spade:22,21" *)
    logic[4:0] _e_5483;
    (* src = "src/sm/next.spade:22,9" *)
    logic[7:0] _e_5481;
    (* src = "src/sm/next.spade:21,12" *)
    logic[7:0] _e_5473;
    (* src = "src/sm/next.spade:19,12" *)
    logic[7:0] _e_5460;
    (* src = "src/sm/next.spade:17,5" *)
    logic[7:0] _e_5447;
    assign _e_5426 = \pc  >> _e_5428;
    assign \page  = _e_5426[2:0];
    assign _e_5437 = \cfg [134:127];
    assign _e_28484 = \pc  == _e_5437;
    assign _e_5440 = \cfg [142:135];
    (* src = "src/sm/next.spade:16,89" *)
    
    \core::ops::impl#79::wrapping_add[2615]  \wrapping_add_0 (.self_i(\pc ), .rhs_i(_e_5445), .output__(_e_5443));
    assign _e_5434 = _e_28484 ? _e_5440 : _e_5443;
    assign \pc_seq  = \forced  ? \pc  : _e_5434;
    assign _e_5450 = \ins [18:16];
    (* src = "src/sm/next.spade:17,18" *)
    
    \ferisc::sm::decode::op_out  \op_out_0 (.output__(_e_5452));
    assign _e_28486 = _e_5450 == _e_5452;
    assign _e_5454 = \ins [10:8];
    assign _e_28488 = _e_5454 == _e_5456;
    assign _e_28492 = {_e_28486};
    assign _e_28493 = {_e_28488};
    assign _e_28491 = _e_28492 & _e_28493;
    assign _e_28490 = _e_28491;
    assign _e_5458 = \out_data [7:0];
    assign _e_5463 = \ins [18:16];
    (* src = "src/sm/next.spade:19,25" *)
    
    \ferisc::sm::decode::op_mov  \op_mov_0 (.output__(_e_5465));
    assign _e_28500 = _e_5463 == _e_5465;
    assign _e_5467 = \ins [10:8];
    assign _e_5466 = _e_5467 == _e_5469;
    assign _e_28506 = {_e_28500};
    assign _e_28507 = {_e_5466};
    assign _e_28505 = _e_28506 & _e_28507;
    assign _e_5461 = _e_28505;
    assign _e_5471 = \mov_val [7:0];
    assign _e_5476 = \ins [18:16];
    (* src = "src/sm/next.spade:21,25" *)
    
    \ferisc::sm::decode::op_jmp  \op_jmp_0 (.output__(_e_5478));
    assign _e_5475 = _e_5476 == _e_5478;
    assign _e_28518 = {_e_5475};
    assign _e_28519 = {\jmp_taken };
    assign _e_28517 = _e_28518 & _e_28519;
    assign _e_5474 = _e_28517;
    assign _e_5483 = \ins [7:3];
    (* src = "src/sm/next.spade:22,9" *)
    
    \std::num::impl#32::concat[2602]  \concat_0 (.self_i(\page ), .other_i(_e_5483), .output__(_e_5481));
    assign _e_5473 = _e_5474 ? _e_5481 : \pc_seq ;
    assign _e_5460 = _e_5461 ? _e_5471 : _e_5473;
    assign _e_5447 = _e_28490 ? _e_5458 : _e_5460;
    assign output__ = _e_5447;
endmodule


module \ferisc::sm::next::next_scratch  (
        input[18:0] ins_i,
        input[2:0] dst_i,
        input[2:0] jmp_dec_i,
        input[31:0] value_i,
        input[31:0] dec_i,
        input zero_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::next::next_scratch )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[2:0] \dst ;
    assign \dst  = dst_i;
    logic[2:0] \jmp_dec ;
    assign \jmp_dec  = jmp_dec_i;
    logic[31:0] \value ;
    assign \value  = value_i;
    logic[31:0] \dec ;
    assign \dec  = dec_i;
    logic \zero ;
    assign \zero  = zero_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    (* src = "src/sm/next.spade:35,19" *)
    logic[2:0] _e_5489;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \written ;
    (* src = "src/sm/next.spade:36,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7122 = 0;
    logic _e_7121;
    (* src = "src/sm/next.spade:37,17" *)
    logic[2:0] _e_5500;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5499;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28532;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28531;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5503;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28540;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28541;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28539;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5498;
    (* src = "src/sm/next.spade:37,14" *)
    logic[31:0] _e_5497;
    localparam[2:0] _e_7124 = 3;
    logic _e_7123;
    (* src = "src/sm/next.spade:38,14" *)
    logic[31:0] _e_5510;
    localparam[2:0] _e_7126 = 5;
    logic _e_7125;
    (* src = "src/sm/next.spade:39,14" *)
    logic[31:0] _e_5517;
    localparam[2:0] _e_7128 = 7;
    logic _e_7127;
    (* src = "src/sm/next.spade:40,32" *)
    logic[4:0] _e_5528;
    logic[31:0] _e_5527;
    (* src = "src/sm/next.spade:40,14" *)
    logic[31:0] _e_5524;
    localparam[0:0] _e_7129 = 1;
    (* src = "src/sm/next.spade:36,5" *)
    logic[31:0] _e_5493;
    assign _e_5489 = \ins [10:8];
    assign \written  = _e_5489 == \dst ;
    assign \_  = \ins [18:16];
    assign _e_7121 = \_  == _e_7122;
    assign _e_5500 = \ins [10:8];
    assign _e_5499 = _e_5500 == \jmp_dec ;
    assign _e_28532 = {\zero };
    assign _e_28531 = ~_e_28532;
    assign _e_5503 = _e_28531;
    assign _e_28540 = {_e_5499};
    assign _e_28541 = {_e_5503};
    assign _e_28539 = _e_28540 & _e_28541;
    assign _e_5498 = _e_28539;
    assign _e_5497 = _e_5498 ? \dec  : \value ;
    assign _e_7123 = \_  == _e_7124;
    assign _e_5510 = \written  ? \out_data  : \value ;
    assign _e_7125 = \_  == _e_7126;
    assign _e_5517 = \written  ? \mov_val  : \value ;
    assign _e_7127 = \_  == _e_7128;
    assign _e_5528 = \ins [7:3];
    assign _e_5527 = {27'b0, _e_5528};
    assign _e_5524 = \written  ? _e_5527 : \value ;
    always_comb begin
        priority casez ({_e_7121, _e_7123, _e_7125, _e_7127, _e_7129})
            5'b1????: _e_5493 = _e_5497;
            5'b01???: _e_5493 = _e_5510;
            5'b001??: _e_5493 = _e_5517;
            5'b0001?: _e_5493 = _e_5524;
            5'b00001: _e_5493 = \value ;
            5'b?: _e_5493 = 32'dx;
        endcase
    end
    assign output__ = _e_5493;
endmodule


module \ferisc::sm::next::next_x  (
        input[18:0] ins_i,
        input[139:0] r_i,
        input[31:0] x_dec_i,
        input x_zero_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::next::next_x )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[31:0] \x_dec ;
    assign \x_dec  = x_dec_i;
    logic \x_zero ;
    assign \x_zero  = x_zero_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    localparam[2:0] _e_5537 = 1;
    localparam[2:0] _e_5538 = 2;
    (* src = "src/sm/next.spade:48,33" *)
    logic[31:0] _e_5539;
    (* src = "src/sm/next.spade:48,5" *)
    logic[31:0] _e_5535;
    assign _e_5539 = \r [139:108];
    (* src = "src/sm/next.spade:48,5" *)
    
    \ferisc::sm::next::next_scratch  \next_scratch_0 (.ins_i(\ins ), .dst_i(_e_5537), .jmp_dec_i(_e_5538), .value_i(_e_5539), .dec_i(\x_dec ), .zero_i(\x_zero ), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(_e_5535));
    assign output__ = _e_5535;
endmodule


module \ferisc::sm::next::next_y  (
        input[18:0] ins_i,
        input[139:0] r_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::next::next_y )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    localparam[2:0] _e_5548 = 2;
    localparam[2:0] _e_5549 = 4;
    (* src = "src/sm/next.spade:52,33" *)
    logic[31:0] _e_5550;
    (* src = "src/sm/next.spade:52,38" *)
    logic[31:0] _e_5553;
    localparam[31:0] _e_5555 = 32'd1;
    (* src = "src/sm/next.spade:52,38" *)
    logic[31:0] _e_5552;
    (* src = "src/sm/next.spade:52,51" *)
    logic[31:0] _e_5557;
    localparam[31:0] _e_5559 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28548;
    (* src = "src/sm/next.spade:52,5" *)
    logic[31:0] _e_5546;
    assign _e_5550 = \r [107:76];
    assign _e_5553 = \r [107:76];
    (* src = "src/sm/next.spade:52,38" *)
    
    \core::ops::impl#81::wrapping_sub[2611]  \wrapping_sub_0 (.self_i(_e_5553), .rhs_i(_e_5555), .output__(_e_5552));
    assign _e_5557 = \r [107:76];
    assign _e_28548 = _e_5557 == _e_5559;
    (* src = "src/sm/next.spade:52,5" *)
    
    \ferisc::sm::next::next_scratch  \next_scratch_0 (.ins_i(\ins ), .dst_i(_e_5548), .jmp_dec_i(_e_5549), .value_i(_e_5550), .dec_i(_e_5552), .zero_i(_e_28548), .out_data_i(\out_data ), .mov_val_i(\mov_val ), .output__(_e_5546));
    assign output__ = _e_5546;
endmodule


module \ferisc::sm::condition::jmp_flag  (
        input[166:0] cfg_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::condition::jmp_flag )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    (* src = "src/sm/condition.spade:10,11" *)
    logic[3:0] _e_5564;
    (* src = "src/sm/condition.spade:10,5" *)
    logic[2:0] _e_5563;
    assign _e_5564 = \cfg [126:123];
    assign _e_5563 = _e_5564[2:0];
    assign output__ = _e_5563;
endmodule


module \ferisc::sm::condition::jmp_taken  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[125:0] i_i,
        input[139:0] r_i,
        input x_zero_i,
        input osr_exhausted_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::condition::jmp_taken )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic[139:0] \r ;
    assign \r  = r_i;
    logic \x_zero ;
    assign \x_zero  = x_zero_i;
    logic \osr_exhausted ;
    assign \osr_exhausted  = osr_exhausted_i;
    (* src = "src/sm/condition.spade:14,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7131 = 0;
    logic _e_7130;
    localparam[0:0] _e_5571 = 1;
    localparam[2:0] _e_7133 = 1;
    logic _e_7132;
    localparam[2:0] _e_7135 = 2;
    logic _e_7134;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28552;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28551;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5575;
    localparam[2:0] _e_7137 = 3;
    logic _e_7136;
    (* src = "src/sm/condition.spade:18,14" *)
    logic[31:0] _e_5579;
    localparam[31:0] _e_5581 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28558;
    localparam[2:0] _e_7139 = 4;
    logic _e_7138;
    (* src = "src/sm/condition.spade:19,14" *)
    logic[31:0] _e_5584;
    localparam[31:0] _e_5586 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_28560;
    localparam[2:0] _e_7141 = 5;
    logic _e_7140;
    (* src = "src/sm/condition.spade:20,14" *)
    logic[31:0] _e_5589;
    (* src = "src/sm/condition.spade:20,21" *)
    logic[31:0] _e_5591;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_28562;
    localparam[2:0] _e_7143 = 6;
    logic _e_7142;
    (* src = "src/sm/condition.spade:21,17" *)
    logic _e_5595;
    (* src = "src/sm/condition.spade:21,36" *)
    logic[7:0] _e_5599;
    (* src = "src/sm/condition.spade:21,43" *)
    logic[2:0] _e_5601;
    (* src = "src/sm/condition.spade:21,31" *)
    logic _e_5598;
    (* src = "src/sm/condition.spade:21,73" *)
    logic[15:0] _e_5605;
    (* src = "src/sm/condition.spade:21,83" *)
    logic[3:0] _e_5607;
    (* src = "src/sm/condition.spade:21,67" *)
    logic _e_5604;
    (* src = "src/sm/condition.spade:21,14" *)
    logic _e_5594;
    localparam[0:0] _e_7144 = 1;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28566;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28565;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5610;
    (* src = "src/sm/condition.spade:14,5" *)
    logic _e_5567;
    assign \_  = \ins [10:8];
    assign _e_7130 = \_  == _e_7131;
    assign _e_7132 = \_  == _e_7133;
    assign _e_7134 = \_  == _e_7135;
    assign _e_28552 = {\x_zero };
    assign _e_28551 = ~_e_28552;
    assign _e_5575 = _e_28551;
    assign _e_7136 = \_  == _e_7137;
    assign _e_5579 = \r [107:76];
    assign _e_28558 = _e_5579 == _e_5581;
    assign _e_7138 = \_  == _e_7139;
    assign _e_5584 = \r [107:76];
    assign _e_28560 = _e_5584 != _e_5586;
    assign _e_7140 = \_  == _e_7141;
    assign _e_5589 = \r [139:108];
    assign _e_5591 = \r [107:76];
    assign _e_28562 = _e_5589 != _e_5591;
    assign _e_7142 = \_  == _e_7143;
    assign _e_5595 = \cfg [122];
    assign _e_5599 = \i [41:34];
    (* src = "src/sm/condition.spade:21,43" *)
    
    \ferisc::sm::condition::jmp_flag  \jmp_flag_0 (.cfg_i(\cfg ), .output__(_e_5601));
    (* src = "src/sm/condition.spade:21,31" *)
    
    \ferisc::bits::bit8  \bit8_0 (.v_i(_e_5599), .i_i(_e_5601), .output__(_e_5598));
    assign _e_5605 = \i [57:42];
    assign _e_5607 = \cfg [126:123];
    (* src = "src/sm/condition.spade:21,67" *)
    
    \ferisc::bits::bit16  \bit16_0 (.v_i(_e_5605), .i_i(_e_5607), .output__(_e_5604));
    assign _e_5594 = _e_5595 ? _e_5598 : _e_5604;
    assign _e_28566 = {\osr_exhausted };
    assign _e_28565 = ~_e_28566;
    assign _e_5610 = _e_28565;
    always_comb begin
        priority casez ({_e_7130, _e_7132, _e_7134, _e_7136, _e_7138, _e_7140, _e_7142, _e_7144})
            8'b1???????: _e_5567 = _e_5571;
            8'b01??????: _e_5567 = \x_zero ;
            8'b001?????: _e_5567 = _e_5575;
            8'b0001????: _e_5567 = _e_28558;
            8'b00001???: _e_5567 = _e_28560;
            8'b000001??: _e_5567 = _e_28562;
            8'b0000001?: _e_5567 = _e_5594;
            8'b00000001: _e_5567 = _e_5610;
            8'b?: _e_5567 = 1'dx;
        endcase
    end
    assign output__ = _e_5567;
endmodule


module \ferisc::sm::condition::wait_src  (
        input[18:0] ins_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::sm::condition::wait_src )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    (* src = "src/sm/condition.spade:28,11" *)
    logic[2:0] _e_5614;
    (* src = "src/sm/condition.spade:28,5" *)
    logic[1:0] _e_5613;
    assign _e_5614 = \ins [10:8];
    assign _e_5613 = _e_5614[1:0];
    assign output__ = _e_5613;
endmodule


module \ferisc::sm::condition::wait_flag  (
        input[18:0] ins_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::condition::wait_flag )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    (* src = "src/sm/condition.spade:32,11" *)
    logic[4:0] _e_5618;
    (* src = "src/sm/condition.spade:32,5" *)
    logic[2:0] _e_5617;
    assign _e_5618 = \ins [7:3];
    assign _e_5617 = _e_5618[2:0];
    assign output__ = _e_5617;
endmodule


module \ferisc::sm::condition::wait_level  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[125:0] i_i,
        input time_reached_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::condition::wait_level )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[125:0] \i ;
    assign \i  = i_i;
    logic \time_reached ;
    assign \time_reached  = time_reached_i;
    (* src = "src/sm/condition.spade:36,32" *)
    logic[4:0] _e_5622;
    (* src = "src/sm/condition.spade:36,26" *)
    logic[3:0] \index ;
    (* src = "src/sm/condition.spade:37,11" *)
    logic[1:0] \_ ;
    localparam[1:0] _e_7146 = 0;
    logic _e_7145;
    (* src = "src/sm/condition.spade:38,20" *)
    logic[15:0] _e_5630;
    (* src = "src/sm/condition.spade:38,14" *)
    logic _e_5629;
    localparam[1:0] _e_7148 = 1;
    logic _e_7147;
    (* src = "src/sm/condition.spade:39,27" *)
    logic[15:0] _e_5636;
    (* src = "src/sm/condition.spade:39,37" *)
    logic[3:0] _e_5638;
    (* src = "src/sm/condition.spade:39,20" *)
    logic[15:0] _e_5635;
    (* src = "src/sm/condition.spade:39,14" *)
    logic _e_5634;
    localparam[1:0] _e_7150 = 2;
    logic _e_7149;
    (* src = "src/sm/condition.spade:40,19" *)
    logic[7:0] _e_5643;
    (* src = "src/sm/condition.spade:40,26" *)
    logic[2:0] _e_5645;
    (* src = "src/sm/condition.spade:40,14" *)
    logic _e_5642;
    localparam[0:0] _e_7151 = 1;
    (* src = "src/sm/condition.spade:37,5" *)
    logic _e_5625;
    assign _e_5622 = \ins [7:3];
    assign \index  = _e_5622[3:0];
    (* src = "src/sm/condition.spade:37,11" *)
    
    \ferisc::sm::condition::wait_src  \wait_src_0 (.ins_i(\ins ), .output__(\_ ));
    assign _e_7145 = \_  == _e_7146;
    assign _e_5630 = \i [57:42];
    (* src = "src/sm/condition.spade:38,14" *)
    
    \ferisc::bits::bit16  \bit16_0 (.v_i(_e_5630), .i_i(\index ), .output__(_e_5629));
    assign _e_7147 = \_  == _e_7148;
    assign _e_5636 = \i [57:42];
    assign _e_5638 = \cfg [81:78];
    (* src = "src/sm/condition.spade:39,20" *)
    
    \ferisc::bits::rotr16  \rotr16_0 (.v_i(_e_5636), .s_i(_e_5638), .output__(_e_5635));
    (* src = "src/sm/condition.spade:39,14" *)
    
    \ferisc::bits::bit16  \bit16_1 (.v_i(_e_5635), .i_i(\index ), .output__(_e_5634));
    assign _e_7149 = \_  == _e_7150;
    assign _e_5643 = \i [41:34];
    (* src = "src/sm/condition.spade:40,26" *)
    
    \ferisc::sm::condition::wait_flag  \wait_flag_0 (.ins_i(\ins ), .output__(_e_5645));
    (* src = "src/sm/condition.spade:40,14" *)
    
    \ferisc::bits::bit8  \bit8_0 (.v_i(_e_5643), .i_i(_e_5645), .output__(_e_5642));
    always_comb begin
        priority casez ({_e_7145, _e_7147, _e_7149, _e_7151})
            4'b1???: _e_5625 = _e_5629;
            4'b01??: _e_5625 = _e_5634;
            4'b001?: _e_5625 = _e_5642;
            4'b0001: _e_5625 = \time_reached ;
            4'b?: _e_5625 = 1'dx;
        endcase
    end
    assign output__ = _e_5625;
endmodule


module \ferisc::sm::condition::deadline_reached  (
        input[31:0] since_deadline_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::condition::deadline_reached )
    logic[31:0] \since_deadline ;
    assign \since_deadline  = since_deadline_i;
    localparam[31:0] _e_5653 = 32'd31;
    (* src = "src/sm/condition.spade:48,5" *)
    logic[31:0] _e_5651;
    localparam[31:0] _e_5654 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5650;
    assign _e_5651 = \since_deadline  >> _e_5653;
    assign _e_5650 = _e_5651 == _e_5654;
    assign output__ = _e_5650;
endmodule


module \ferisc::sm::condition::deadline_missed  (
        input[31:0] since_deadline_i,
        input[166:0] cfg_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::condition::deadline_missed )
    logic[31:0] \since_deadline ;
    assign \since_deadline  = since_deadline_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    (* src = "src/sm/condition.spade:53,37" *)
    logic[15:0] _e_5658;
    logic[15:0] _e_5657;
    (* src = "src/sm/condition.spade:53,55" *)
    logic[7:0] _e_5662;
    localparam[7:0] _e_5664 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5661;
    localparam[15:0] _e_5666 = 0;
    localparam[15:0] _e_5668 = 1;
    (* src = "src/sm/condition.spade:53,51" *)
    logic[15:0] _e_5660;
    (* src = "src/sm/condition.spade:53,32" *)
    logic[16:0] \step_slack ;
    (* src = "src/sm/condition.spade:54,5" *)
    logic _e_5671;
    logic[31:0] _e_5675;
    (* src = "<compiler dir>/core/ops.spade:464,9" *)
    logic _e_5673;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28580;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28581;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28579;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28578;
    assign _e_5658 = \cfg [166:151];
    assign _e_5657 = _e_5658;
    assign _e_5662 = \cfg [150:143];
    assign _e_5661 = _e_5662 == _e_5664;
    assign _e_5660 = _e_5661 ? _e_5666 : _e_5668;
    assign \step_slack  = _e_5657 + _e_5660;
    (* src = "src/sm/condition.spade:54,5" *)
    
    \ferisc::sm::condition::deadline_reached  \deadline_reached_0 (.since_deadline_i(\since_deadline ), .output__(_e_5671));
    assign _e_5675 = {15'b0, \step_slack };
    assign _e_5673 = \since_deadline  > _e_5675;
    assign _e_28580 = {_e_5671};
    assign _e_28581 = {_e_5673};
    assign _e_28579 = _e_28580 & _e_28581;
    assign _e_28578 = _e_28579;
    assign output__ = _e_28578;
endmodule


module \ferisc::sm::pins::writes_pins  (
        input[18:0] ins_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::pins::writes_pins )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    (* src = "src/sm/pins.spade:18,11" *)
    logic[2:0] \_ ;
    localparam[2:0] _e_7153 = 3;
    logic _e_7152;
    localparam[0:0] _e_5682 = 1;
    localparam[2:0] _e_7155 = 5;
    logic _e_7154;
    (* src = "src/sm/pins.spade:20,14" *)
    logic[2:0] _e_5685;
    localparam[2:0] _e_5687 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5684;
    localparam[2:0] _e_7157 = 7;
    logic _e_7156;
    localparam[0:0] _e_5689 = 1;
    localparam[0:0] _e_7158 = 1;
    localparam[0:0] _e_5691 = 0;
    (* src = "src/sm/pins.spade:18,5" *)
    logic _e_5678;
    assign \_  = \ins [18:16];
    assign _e_7152 = \_  == _e_7153;
    assign _e_7154 = \_  == _e_7155;
    assign _e_5685 = \ins [10:8];
    assign _e_5684 = _e_5685 == _e_5687;
    assign _e_7156 = \_  == _e_7157;
    always_comb begin
        priority casez ({_e_7152, _e_7154, _e_7156, _e_7158})
            4'b1???: _e_5678 = _e_5682;
            4'b01??: _e_5678 = _e_5684;
            4'b001?: _e_5678 = _e_5689;
            4'b0001: _e_5678 = _e_5691;
            4'b?: _e_5678 = 1'dx;
        endcase
    end
    assign output__ = _e_5678;
endmodule


module \ferisc::sm::pins::pin_writes  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        input[12:0] side_i,
        input[1:0] code_line_i,
        input[31:0] out_data_i,
        input[31:0] mov_val_i,
        input write_i,
        input side_write_i,
        output[63:0] output__
    );
    `COCOTB_CODE( ferisc::sm::pins::pin_writes )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[12:0] \side ;
    assign \side  = side_i;
    logic[1:0] \code_line ;
    assign \code_line  = code_line_i;
    logic[31:0] \out_data ;
    assign \out_data  = out_data_i;
    logic[31:0] \mov_val ;
    assign \mov_val  = mov_val_i;
    logic \write ;
    assign \write  = write_i;
    logic \side_write ;
    assign \side_write  = side_write_i;
    (* src = "src/sm/pins.spade:35,18" *)
    logic[2:0] _e_5695;
    (* src = "src/sm/pins.spade:35,28" *)
    logic[2:0] _e_5697;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28590;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic \_ ;
    logic _e_28597;
    localparam[0:0] _e_28598 = 1;
    logic _e_28599;
    localparam[0:0] _e_28594 = 1;
    logic _e_28600;
    localparam[0:0] _e_28596 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_5699;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28608;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28607;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28606;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28616;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28617;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28615;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \is_set ;
    (* src = "src/sm/pins.spade:36,32" *)
    logic[3:0] _e_5703;
    (* src = "src/sm/pins.spade:36,51" *)
    logic[2:0] _e_5706;
    logic[4:0] _e_5705;
    (* src = "src/sm/pins.spade:36,21" *)
    logic[15:0] \set_group ;
    (* src = "src/sm/pins.spade:37,32" *)
    logic[3:0] _e_5710;
    (* src = "src/sm/pins.spade:37,46" *)
    logic[4:0] _e_5712;
    (* src = "src/sm/pins.spade:37,21" *)
    logic[15:0] \out_group ;
    (* src = "src/sm/pins.spade:38,17" *)
    logic[15:0] \group ;
    localparam[0:0] _e_5726 = 0;
    (* src = "src/sm/pins.spade:41,31" *)
    logic _e_5724;
    localparam[15:0] _e_5728 = 1;
    localparam[15:0] _e_5730 = 2;
    (* src = "src/sm/pins.spade:41,28" *)
    logic[15:0] _e_5723;
    (* src = "src/sm/pins.spade:41,82" *)
    logic[3:0] _e_5731;
    (* src = "src/sm/pins.spade:41,21" *)
    logic[15:0] \code_vals ;
    (* src = "src/sm/pins.spade:42,32" *)
    logic[4:0] _e_5736;
    logic[15:0] _e_5735;
    (* src = "src/sm/pins.spade:42,42" *)
    logic[3:0] _e_5738;
    (* src = "src/sm/pins.spade:42,20" *)
    logic[15:0] \set_vals ;
    (* src = "src/sm/pins.spade:43,27" *)
    logic[15:0] _e_5742;
    (* src = "src/sm/pins.spade:43,43" *)
    logic[3:0] _e_5744;
    (* src = "src/sm/pins.spade:43,20" *)
    logic[15:0] \mov_vals ;
    (* src = "src/sm/pins.spade:44,27" *)
    logic[15:0] _e_5748;
    (* src = "src/sm/pins.spade:44,44" *)
    logic[3:0] _e_5750;
    (* src = "src/sm/pins.spade:44,20" *)
    logic[15:0] \out_vals ;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic __n1;
    logic _e_28629;
    localparam[0:0] _e_28630 = 1;
    logic _e_28631;
    localparam[0:0] _e_28626 = 1;
    logic _e_28632;
    localparam[0:0] _e_28628 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_28624;
    (* src = "src/sm/pins.spade:49,15" *)
    logic[2:0] _e_5764;
    (* src = "src/sm/pins.spade:49,25" *)
    logic[2:0] _e_5766;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28638;
    (* src = "src/sm/pins.spade:49,12" *)
    logic[15:0] _e_5762;
    (* src = "src/sm/pins.spade:47,12" *)
    logic[15:0] _e_5758;
    (* src = "src/sm/pins.spade:45,16" *)
    logic[15:0] \vals ;
    (* src = "src/sm/pins.spade:55,28" *)
    logic[2:0] _e_5775;
    localparam[2:0] _e_5777 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5774;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28644;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28645;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28643;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \to_pins ;
    (* src = "src/sm/pins.spade:56,28" *)
    logic[2:0] _e_5782;
    localparam[2:0] _e_5784 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28652;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28656;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28657;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28655;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \to_dirs ;
    localparam[15:0] _e_5791 = 0;
    (* src = "src/sm/pins.spade:57,22" *)
    logic[15:0] \instr_mask ;
    localparam[15:0] _e_5798 = 0;
    (* src = "src/sm/pins.spade:58,22" *)
    logic[15:0] \instr_vals ;
    (* src = "src/sm/pins.spade:61,33" *)
    logic[3:0] _e_5801;
    (* src = "src/sm/pins.spade:61,53" *)
    logic[2:0] _e_5804;
    logic[4:0] _e_5803;
    (* src = "src/sm/pins.spade:61,22" *)
    logic[15:0] \side_group ;
    (* src = "src/sm/pins.spade:62,33" *)
    logic[4:0] _e_5809;
    logic[15:0] _e_5808;
    (* src = "src/sm/pins.spade:62,45" *)
    logic[3:0] _e_5811;
    (* src = "src/sm/pins.spade:62,21" *)
    logic[15:0] \side_vals ;
    localparam[15:0] _e_5819 = 0;
    (* src = "src/sm/pins.spade:63,21" *)
    logic[15:0] \side_mask ;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_28667;
    logic[15:0] \out_mask ;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_28674;
    logic[15:0] _e_5831;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28681;
    logic[15:0] _e_5829;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28689;
    logic[15:0] _e_5833;
    logic[15:0] lhs_n3;
    logic[15:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_28697;
    logic[15:0] _e_5828;
    logic[15:0] lhs_n4;
    logic[15:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28705;
    logic[15:0] _e_5827;
    localparam[15:0] _e_5842 = 0;
    (* src = "src/sm/pins.spade:68,19" *)
    logic[15:0] _e_5837;
    localparam[15:0] _e_5848 = 0;
    (* src = "src/sm/pins.spade:69,18" *)
    logic[15:0] _e_5843;
    (* src = "src/sm/pins.spade:65,5" *)
    logic[63:0] _e_5825;
    assign _e_5695 = \ins [18:16];
    (* src = "src/sm/pins.spade:35,28" *)
    
    \ferisc::sm::decode::op_set  \op_set_0 (.output__(_e_5697));
    assign _e_28590 = _e_5695 == _e_5697;
    assign \_  = \code_line [0:0];
    assign _e_28597 = \code_line [1] == 1'd1;
    assign _e_28599 = _e_28597 && _e_28598;
    assign _e_28600 = \code_line [1] == 1'd0;
    always_comb begin
        priority casez ({_e_28599, _e_28600})
            2'b1?: _e_5699 = _e_28594;
            2'b01: _e_5699 = _e_28596;
            2'b?: _e_5699 = 1'dx;
        endcase
    end
    assign _e_28608 = {_e_5699};
    assign _e_28607 = ~_e_28608;
    assign _e_28606 = _e_28607;
    assign _e_28616 = {_e_28590};
    assign _e_28617 = {_e_28606};
    assign _e_28615 = _e_28616 & _e_28617;
    assign \is_set  = _e_28615;
    assign _e_5703 = \cfg [95:92];
    assign _e_5706 = \cfg [91:89];
    assign _e_5705 = {2'b0, _e_5706};
    (* src = "src/sm/pins.spade:36,21" *)
    
    \ferisc::bits::group_mask  \group_mask_0 (.base_i(_e_5703), .count_i(_e_5705), .output__(\set_group ));
    assign _e_5710 = \cfg [104:101];
    assign _e_5712 = \cfg [100:96];
    (* src = "src/sm/pins.spade:37,21" *)
    
    \ferisc::bits::group_mask  \group_mask_1 (.base_i(_e_5710), .count_i(_e_5712), .output__(\out_group ));
    assign \group  = \is_set  ? \set_group  : \out_group ;
    (* src = "src/sm/pins.spade:41,31" *)
    
    \std::option::impl#40::unwrap_or[2619]  \unwrap_or_0 (.self_i(\code_line ), .default_i(_e_5726), .output__(_e_5724));
    assign _e_5723 = _e_5724 ? _e_5728 : _e_5730;
    assign _e_5731 = \cfg [104:101];
    (* src = "src/sm/pins.spade:41,21" *)
    
    \ferisc::bits::rotl16  \rotl16_0 (.v_i(_e_5723), .s_i(_e_5731), .output__(\code_vals ));
    assign _e_5736 = \ins [7:3];
    assign _e_5735 = {11'b0, _e_5736};
    assign _e_5738 = \cfg [95:92];
    (* src = "src/sm/pins.spade:42,20" *)
    
    \ferisc::bits::rotl16  \rotl16_1 (.v_i(_e_5735), .s_i(_e_5738), .output__(\set_vals ));
    assign _e_5742 = \mov_val [15:0];
    assign _e_5744 = \cfg [104:101];
    (* src = "src/sm/pins.spade:43,20" *)
    
    \ferisc::bits::rotl16  \rotl16_2 (.v_i(_e_5742), .s_i(_e_5744), .output__(\mov_vals ));
    assign _e_5748 = \out_data [15:0];
    assign _e_5750 = \cfg [104:101];
    (* src = "src/sm/pins.spade:44,20" *)
    
    \ferisc::bits::rotl16  \rotl16_3 (.v_i(_e_5748), .s_i(_e_5750), .output__(\out_vals ));
    assign __n1 = \code_line [0:0];
    assign _e_28629 = \code_line [1] == 1'd1;
    assign _e_28631 = _e_28629 && _e_28630;
    assign _e_28632 = \code_line [1] == 1'd0;
    always_comb begin
        priority casez ({_e_28631, _e_28632})
            2'b1?: _e_28624 = _e_28626;
            2'b01: _e_28624 = _e_28628;
            2'b?: _e_28624 = 1'dx;
        endcase
    end
    assign _e_5764 = \ins [18:16];
    (* src = "src/sm/pins.spade:49,25" *)
    
    \ferisc::sm::decode::op_mov  \op_mov_0 (.output__(_e_5766));
    assign _e_28638 = _e_5764 == _e_5766;
    assign _e_5762 = _e_28638 ? \mov_vals  : \out_vals ;
    assign _e_5758 = \is_set  ? \set_vals  : _e_5762;
    assign \vals  = _e_28624 ? \code_vals  : _e_5758;
    assign _e_5775 = \ins [10:8];
    assign _e_5774 = _e_5775 == _e_5777;
    assign _e_28644 = {\write };
    assign _e_28645 = {_e_5774};
    assign _e_28643 = _e_28644 & _e_28645;
    assign \to_pins  = _e_28643;
    assign _e_5782 = \ins [10:8];
    assign _e_28652 = _e_5782 == _e_5784;
    assign _e_28656 = {\write };
    assign _e_28657 = {_e_28652};
    assign _e_28655 = _e_28656 & _e_28657;
    assign \to_dirs  = _e_28655;
    assign \instr_mask  = \to_pins  ? \group  : _e_5791;
    assign \instr_vals  = \to_pins  ? \vals  : _e_5798;
    assign _e_5801 = \cfg [88:85];
    assign _e_5804 = \side [12:10];
    assign _e_5803 = {2'b0, _e_5804};
    (* src = "src/sm/pins.spade:61,22" *)
    
    \ferisc::bits::group_mask  \group_mask_2 (.base_i(_e_5801), .count_i(_e_5803), .output__(\side_group ));
    assign _e_5809 = \side [9:5];
    assign _e_5808 = {11'b0, _e_5809};
    assign _e_5811 = \cfg [88:85];
    (* src = "src/sm/pins.spade:62,21" *)
    
    \ferisc::bits::rotl16  \rotl16_4 (.v_i(_e_5808), .s_i(_e_5811), .output__(\side_vals ));
    assign \side_mask  = \side_write  ? \side_group  : _e_5819;
    assign \lhs  = \instr_mask ;
    assign \rhs  = \side_mask ;
    assign _e_28667 = \lhs  | \rhs ;
    assign \out_mask  = _e_28667;
    assign \bits  = \side_mask ;
    assign _e_28674 = ~\bits ;
    assign _e_5831 = _e_28674;
    assign lhs_n1 = \instr_vals ;
    assign rhs_n1 = _e_5831;
    assign _e_28681 = lhs_n1 & rhs_n1;
    assign _e_5829 = _e_28681;
    assign lhs_n2 = \side_vals ;
    assign rhs_n2 = \side_mask ;
    assign _e_28689 = lhs_n2 & rhs_n2;
    assign _e_5833 = _e_28689;
    assign lhs_n3 = _e_5829;
    assign rhs_n3 = _e_5833;
    assign _e_28697 = lhs_n3 | rhs_n3;
    assign _e_5828 = _e_28697;
    assign lhs_n4 = _e_5828;
    assign rhs_n4 = \out_mask ;
    assign _e_28705 = lhs_n4 & rhs_n4;
    assign _e_5827 = _e_28705;
    assign _e_5837 = \to_dirs  ? \group  : _e_5842;
    assign _e_5843 = \to_dirs  ? \vals  : _e_5848;
    assign _e_5825 = {\out_mask , _e_5827, _e_5837, _e_5843};
    assign output__ = _e_5825;
endmodule


module \ferisc::sm::decode::op_jmp  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_jmp )
    localparam[2:0] _e_5850 = 0;
    assign output__ = _e_5850;
endmodule


module \ferisc::sm::decode::op_wait  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_wait )
    localparam[2:0] _e_5852 = 1;
    assign output__ = _e_5852;
endmodule


module \ferisc::sm::decode::op_in  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_in )
    localparam[2:0] _e_5854 = 2;
    assign output__ = _e_5854;
endmodule


module \ferisc::sm::decode::op_out  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_out )
    localparam[2:0] _e_5856 = 3;
    assign output__ = _e_5856;
endmodule


module \ferisc::sm::decode::op_push_pull  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_push_pull )
    localparam[2:0] _e_5858 = 4;
    assign output__ = _e_5858;
endmodule


module \ferisc::sm::decode::op_mov  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_mov )
    localparam[2:0] _e_5860 = 5;
    assign output__ = _e_5860;
endmodule


module \ferisc::sm::decode::op_irq  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_irq )
    localparam[2:0] _e_5862 = 6;
    assign output__ = _e_5862;
endmodule


module \ferisc::sm::decode::op_set  (
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::op_set )
    localparam[2:0] _e_5864 = 7;
    assign output__ = _e_5864;
endmodule


module \ferisc::sm::decode::decode_instr  (
        input[15:0] instr_i,
        output[18:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::decode_instr )
    logic[15:0] \instr ;
    assign \instr  = instr_i;
    localparam[15:0] _e_5870 = 13;
    (* src = "src/sm/decode.spade:29,19" *)
    logic[15:0] _e_5868;
    (* src = "src/sm/decode.spade:29,13" *)
    logic[2:0] _e_5867;
    localparam[15:0] _e_5874 = 8;
    (* src = "src/sm/decode.spade:30,27" *)
    logic[15:0] _e_5872;
    (* src = "src/sm/decode.spade:30,21" *)
    logic[4:0] _e_5871;
    localparam[15:0] _e_5878 = 5;
    (* src = "src/sm/decode.spade:31,20" *)
    logic[15:0] _e_5876;
    (* src = "src/sm/decode.spade:31,14" *)
    logic[2:0] _e_5875;
    (* src = "src/sm/decode.spade:32,14" *)
    logic[4:0] _e_5879;
    localparam[15:0] _e_5885 = 7;
    (* src = "src/sm/decode.spade:33,16" *)
    logic[15:0] _e_5883;
    localparam[15:0] _e_5886 = 1;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28713;
    logic[15:0] _e_28712;
    localparam[15:0] _e_5887 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28718;
    localparam[15:0] _e_5892 = 6;
    (* src = "src/sm/decode.spade:34,16" *)
    logic[15:0] _e_5890;
    localparam[15:0] _e_5893 = 1;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28723;
    logic[15:0] _e_28722;
    localparam[15:0] _e_5894 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5888;
    localparam[15:0] _e_5899 = 5;
    (* src = "src/sm/decode.spade:35,16" *)
    logic[15:0] _e_5897;
    localparam[15:0] _e_5900 = 1;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28733;
    logic[15:0] _e_28732;
    localparam[15:0] _e_5901 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5895;
    (* src = "src/sm/decode.spade:28,5" *)
    logic[18:0] _e_5866;
    assign _e_5868 = \instr  >> _e_5870;
    assign _e_5867 = _e_5868[2:0];
    assign _e_5872 = \instr  >> _e_5874;
    assign _e_5871 = _e_5872[4:0];
    assign _e_5876 = \instr  >> _e_5878;
    assign _e_5875 = _e_5876[2:0];
    assign _e_5879 = \instr [4:0];
    assign _e_5883 = \instr  >> _e_5885;
    assign \lhs  = _e_5883;
    assign \rhs  = _e_5886;
    assign _e_28713 = \lhs  & \rhs ;
    assign _e_28712 = _e_28713;
    assign _e_28718 = _e_28712 == _e_5887;
    assign _e_5890 = \instr  >> _e_5892;
    assign lhs_n1 = _e_5890;
    assign rhs_n1 = _e_5893;
    assign _e_28723 = lhs_n1 & rhs_n1;
    assign _e_28722 = _e_28723;
    assign _e_5888 = _e_28722 == _e_5894;
    assign _e_5897 = \instr  >> _e_5899;
    assign lhs_n2 = _e_5897;
    assign rhs_n2 = _e_5900;
    assign _e_28733 = lhs_n2 & rhs_n2;
    assign _e_28732 = _e_28733;
    assign _e_5895 = _e_28732 == _e_5901;
    assign _e_5866 = {_e_5867, _e_5871, _e_5875, _e_5879, _e_28718, _e_5888, _e_5895};
    assign output__ = _e_5866;
endmodule


module \ferisc::sm::decode::split_side_delay  (
        input[4:0] field_i,
        input[2:0] side_count_i,
        output[12:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::split_side_delay )
    logic[4:0] \field ;
    assign \field  = field_i;
    logic[2:0] \side_count ;
    assign \side_count  = side_count_i;
    localparam[2:0] _e_5906 = 5;
    (* src = "<compiler dir>/core/ops.spade:464,9" *)
    logic _e_28740;
    localparam[2:0] _e_5908 = 5;
    (* src = "src/sm/decode.spade:47,30" *)
    logic[2:0] \side_bits ;
    localparam[2:0] _e_5913 = 5;
    (* src = "src/sm/decode.spade:48,31" *)
    logic[2:0] \delay_bits ;
    logic[5:0] _e_5920;
    logic[5:0] _e_5922;
    (* src = "src/sm/decode.spade:51,21" *)
    logic[5:0] _e_5919;
    (* src = "src/sm/decode.spade:51,15" *)
    logic[4:0] _e_5918;
    logic[5:0] _e_5928;
    (* src = "src/sm/decode.spade:52,30" *)
    logic[31:0] _e_5927;
    (* src = "src/sm/decode.spade:52,24" *)
    logic[4:0] _e_5926;
    logic[4:0] \lhs ;
    logic[4:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_28745;
    logic[4:0] _e_5924;
    (* src = "src/sm/decode.spade:49,5" *)
    logic[12:0] _e_5916;
    assign _e_28740 = \side_count  > _e_5906;
    assign \side_bits  = _e_28740 ? _e_5908 : \side_count ;
    (* src = "src/sm/decode.spade:48,31" *)
    
    \core::ops::impl#81::wrapping_sub[2621]  \wrapping_sub_0 (.self_i(_e_5913), .rhs_i(\side_bits ), .output__(\delay_bits ));
    assign _e_5920 = {1'b0, \field };
    assign _e_5922 = {3'b0, \delay_bits };
    assign _e_5919 = _e_5920 >> _e_5922;
    assign _e_5918 = _e_5919[4:0];
    assign _e_5928 = {3'b0, \delay_bits };
    (* src = "src/sm/decode.spade:52,30" *)
    
    \ferisc::bits::low_mask32  \low_mask32_0 (.n_i(_e_5928), .output__(_e_5927));
    assign _e_5926 = _e_5927[4:0];
    assign \lhs  = \field ;
    assign \rhs  = _e_5926;
    assign _e_28745 = \lhs  & \rhs ;
    assign _e_5924 = _e_28745;
    assign _e_5916 = {\side_bits , _e_5918, _e_5924};
    assign output__ = _e_5916;
endmodule


module \ferisc::sm::decode::count_of  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::sm::decode::count_of )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_5934 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5932;
    localparam[5:0] _e_5936 = 32;
    logic[5:0] _e_5938;
    (* src = "src/sm/decode.spade:58,5" *)
    logic[5:0] _e_5931;
    assign _e_5932 = \field  == _e_5934;
    assign _e_5938 = {1'b0, \field };
    assign _e_5931 = _e_5932 ? _e_5936 : _e_5938;
    assign output__ = _e_5931;
endmodule


module \ferisc::sm::line_coder::line_op  (
        input[18:0] ins_i,
        input[166:0] cfg_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::line_op )
    logic[18:0] \ins ;
    assign \ins  = ins_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    (* src = "src/sm/line_coder.spade:37,14" *)
    logic _e_5944;
    (* src = "src/sm/line_coder.spade:37,29" *)
    logic[2:0] _e_5947;
    (* src = "src/sm/line_coder.spade:37,39" *)
    logic[2:0] _e_5949;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5946;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28756;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28757;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28755;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28754;
    (* src = "src/sm/line_coder.spade:37,51" *)
    logic[2:0] _e_5951;
    localparam[2:0] _e_5953 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5950;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28768;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28769;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28767;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28766;
    (* src = "src/sm/line_coder.spade:38,16" *)
    logic _e_5956;
    (* src = "src/sm/line_coder.spade:38,31" *)
    logic[2:0] _e_5959;
    (* src = "src/sm/line_coder.spade:38,41" *)
    logic[2:0] _e_5961;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5958;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28780;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28781;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28779;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28778;
    (* src = "src/sm/line_coder.spade:38,52" *)
    logic[2:0] _e_5963;
    localparam[2:0] _e_5965 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5962;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28792;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28793;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28791;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28790;
    (* src = "src/sm/line_coder.spade:39,20" *)
    logic _e_5969;
    (* src = "src/sm/line_coder.spade:39,35" *)
    logic _e_5971;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28802;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28803;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28801;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5968;
    (* src = "src/sm/line_coder.spade:39,51" *)
    logic[2:0] _e_5974;
    (* src = "src/sm/line_coder.spade:39,61" *)
    logic[2:0] _e_5976;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5973;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28814;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28815;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28813;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5967;
    (* src = "src/sm/line_coder.spade:39,73" *)
    logic[2:0] _e_5978;
    localparam[2:0] _e_5980 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28822;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28826;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28827;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28825;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5966;
    (* src = "src/sm/line_coder.spade:36,5" *)
    logic[2:0] _e_5941;
    assign _e_5944 = \cfg [77];
    assign _e_5947 = \ins [18:16];
    (* src = "src/sm/line_coder.spade:37,39" *)
    
    \ferisc::sm::decode::op_out  \op_out_0 (.output__(_e_5949));
    assign _e_5946 = _e_5947 == _e_5949;
    assign _e_28756 = {_e_5944};
    assign _e_28757 = {_e_5946};
    assign _e_28755 = _e_28756 & _e_28757;
    assign _e_28754 = _e_28755;
    assign _e_5951 = \ins [10:8];
    assign _e_5950 = _e_5951 == _e_5953;
    assign _e_28768 = {_e_28754};
    assign _e_28769 = {_e_5950};
    assign _e_28767 = _e_28768 & _e_28769;
    assign _e_28766 = _e_28767;
    assign _e_5956 = \cfg [76];
    assign _e_5959 = \ins [18:16];
    (* src = "src/sm/line_coder.spade:38,41" *)
    
    \ferisc::sm::decode::op_in  \op_in_0 (.output__(_e_5961));
    assign _e_5958 = _e_5959 == _e_5961;
    assign _e_28780 = {_e_5956};
    assign _e_28781 = {_e_5958};
    assign _e_28779 = _e_28780 & _e_28781;
    assign _e_28778 = _e_28779;
    assign _e_5963 = \ins [10:8];
    assign _e_5962 = _e_5963 == _e_5965;
    assign _e_28792 = {_e_28778};
    assign _e_28793 = {_e_5962};
    assign _e_28791 = _e_28792 & _e_28793;
    assign _e_28790 = _e_28791;
    assign _e_5969 = \cfg [77];
    assign _e_5971 = \cfg [76];
    assign _e_28802 = {_e_5969};
    assign _e_28803 = {_e_5971};
    assign _e_28801 = _e_28802 | _e_28803;
    assign _e_5968 = _e_28801;
    assign _e_5974 = \ins [18:16];
    (* src = "src/sm/line_coder.spade:39,61" *)
    
    \ferisc::sm::decode::op_set  \op_set_0 (.output__(_e_5976));
    assign _e_5973 = _e_5974 == _e_5976;
    assign _e_28814 = {_e_5968};
    assign _e_28815 = {_e_5973};
    assign _e_28813 = _e_28814 & _e_28815;
    assign _e_5967 = _e_28813;
    assign _e_5978 = \ins [10:8];
    assign _e_28822 = _e_5978 == _e_5980;
    assign _e_28826 = {_e_5967};
    assign _e_28827 = {_e_28822};
    assign _e_28825 = _e_28826 & _e_28827;
    assign _e_5966 = _e_28825;
    assign _e_5941 = {_e_28766, _e_28790, _e_5966};
    assign output__ = _e_5941;
endmodule


module \ferisc::sm::line_coder::needs_extra  (
        input[2:0] line_i,
        input[166:0] cfg_i,
        input[42:0] c_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::needs_extra )
    logic[2:0] \line ;
    assign \line  = line_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    (* src = "src/sm/line_coder.spade:45,22" *)
    logic _e_5985;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28836;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28835;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5984;
    (* src = "src/sm/line_coder.spade:45,40" *)
    logic[2:0] _e_5988;
    localparam[2:0] _e_5990 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_28842;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28846;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28847;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28845;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5983;
    (* src = "src/sm/line_coder.spade:45,64" *)
    logic[2:0] _e_5992;
    (* src = "src/sm/line_coder.spade:45,73" *)
    logic[2:0] _e_5994;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_5991;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28858;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28859;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28857;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \stuff_due ;
    (* src = "src/sm/line_coder.spade:46,21" *)
    logic _e_5998;
    (* src = "src/sm/line_coder.spade:46,43" *)
    logic _e_6001;
    (* src = "src/sm/line_coder.spade:46,57" *)
    logic _e_6005;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28868;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28867;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_6004;
    (* src = "src/sm/line_coder.spade:46,73" *)
    logic _e_6008;
    (* src = "src/sm/line_coder.spade:46,39" *)
    logic _e_6000;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28876;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28877;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28875;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \manch_due ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28886;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28887;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28885;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28884;
    assign _e_5985 = \cfg [72];
    assign _e_28836 = {_e_5985};
    assign _e_28835 = ~_e_28836;
    assign _e_5984 = _e_28835;
    assign _e_5988 = \cfg [71:69];
    assign _e_28842 = _e_5988 != _e_5990;
    assign _e_28846 = {_e_5984};
    assign _e_28847 = {_e_28842};
    assign _e_28845 = _e_28846 & _e_28847;
    assign _e_5983 = _e_28845;
    assign _e_5992 = \c [10:8];
    assign _e_5994 = \cfg [71:69];
    assign _e_5991 = _e_5992 >= _e_5994;
    assign _e_28858 = {_e_5983};
    assign _e_28859 = {_e_5991};
    assign _e_28857 = _e_28858 & _e_28859;
    assign \stuff_due  = _e_28857;
    assign _e_5998 = \cfg [72];
    assign _e_6001 = \line [1];
    assign _e_6005 = \c [6];
    assign _e_28868 = {_e_6005};
    assign _e_28867 = ~_e_28868;
    assign _e_6004 = _e_28867;
    assign _e_6008 = \c [6];
    assign _e_6000 = _e_6001 ? _e_6004 : _e_6008;
    assign _e_28876 = {_e_5998};
    assign _e_28877 = {_e_6000};
    assign _e_28875 = _e_28876 & _e_28877;
    assign \manch_due  = _e_28875;
    assign _e_28886 = {\stuff_due };
    assign _e_28887 = {\manch_due };
    assign _e_28885 = _e_28886 | _e_28887;
    assign _e_28884 = _e_28885;
    assign output__ = _e_28884;
endmodule


module \ferisc::sm::line_coder::stuff_level  (
        input[166:0] cfg_i,
        input[42:0] c_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::stuff_level )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    (* src = "src/sm/line_coder.spade:52,8" *)
    logic _e_6016;
    (* src = "src/sm/line_coder.spade:52,25" *)
    logic _e_6020;
    (* src = "src/sm/line_coder.spade:52,38" *)
    logic _e_6023;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28896;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28895;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28894;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28904;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28905;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28903;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6019;
    (* src = "src/sm/line_coder.spade:52,56" *)
    logic _e_6027;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28914;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28913;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28912;
    (* src = "src/sm/line_coder.spade:52,5" *)
    logic _e_6015;
    assign _e_6016 = \cfg [74];
    assign _e_6020 = \cfg [75];
    assign _e_6023 = \c [7];
    assign _e_28896 = {_e_6023};
    assign _e_28895 = ~_e_28896;
    assign _e_28894 = _e_28895;
    assign _e_28904 = {_e_6020};
    assign _e_28905 = {_e_28894};
    assign _e_28903 = _e_28904 & _e_28905;
    assign _e_6019 = _e_28903;
    assign _e_6027 = \c [7];
    assign _e_28914 = {_e_6027};
    assign _e_28913 = ~_e_28914;
    assign _e_28912 = _e_28913;
    assign _e_6015 = _e_6016 ? _e_6019 : _e_28912;
    assign output__ = _e_6015;
endmodule


module \ferisc::sm::line_coder::extra_level  (
        input[166:0] cfg_i,
        input[42:0] c_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::extra_level )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    (* src = "src/sm/line_coder.spade:57,8" *)
    logic _e_6031;
    (* src = "src/sm/line_coder.spade:57,25" *)
    logic _e_6034;
    (* src = "src/sm/line_coder.spade:57,42" *)
    logic _e_6037;
    (* src = "src/sm/line_coder.spade:57,5" *)
    logic _e_6030;
    assign _e_6031 = \cfg [72];
    assign _e_6034 = \c [7];
    (* src = "src/sm/line_coder.spade:57,42" *)
    
    \ferisc::sm::line_coder::stuff_level  \stuff_level_0 (.cfg_i(\cfg ), .c_i(\c ), .output__(_e_6037));
    assign _e_6030 = _e_6031 ? _e_6034 : _e_6037;
    assign output__ = _e_6030;
endmodule


module \ferisc::sm::line_coder::line_error  (
        input[2:0] line_i,
        input[166:0] cfg_i,
        input[42:0] c_i,
        input slot_i,
        input bit_sampled_i,
        input sample_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::line_error )
    logic[2:0] \line ;
    assign \line  = line_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    logic \slot ;
    assign \slot  = slot_i;
    logic \bit_sampled ;
    assign \bit_sampled  = bit_sampled_i;
    logic \sample ;
    assign \sample  = sample_i;
    (* src = "src/sm/line_coder.spade:64,23" *)
    logic _e_6042;
    (* src = "src/sm/line_coder.spade:64,38" *)
    logic _e_6045;
    (* src = "src/sm/line_coder.spade:64,55" *)
    logic _e_6047;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28922;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28923;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28921;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6044;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28932;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28933;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28931;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_checks ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28942;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28943;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28941;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6053;
    (* src = "src/sm/line_coder.spade:65,30" *)
    logic _e_6057;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28952;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28951;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_6056;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28960;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28961;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28959;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28958;
    (* src = "src/sm/line_coder.spade:65,58" *)
    logic _e_6061;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_28968;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28972;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28973;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28971;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28970;
    (* src = "src/sm/line_coder.spade:66,28" *)
    logic _e_6067;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28982;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28983;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28981;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28980;
    (* src = "src/sm/line_coder.spade:66,56" *)
    logic _e_6071;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28990;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28994;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28995;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28993;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28992;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29004;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29005;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29003;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29002;
    assign _e_6042 = \line [1];
    assign _e_6045 = \line [0];
    assign _e_6047 = \cfg [76];
    assign _e_28922 = {_e_6045};
    assign _e_28923 = {_e_6047};
    assign _e_28921 = _e_28922 & _e_28923;
    assign _e_6044 = _e_28921;
    assign _e_28932 = {_e_6042};
    assign _e_28933 = {_e_6044};
    assign _e_28931 = _e_28932 | _e_28933;
    assign \slot_checks  = _e_28931;
    assign _e_28942 = {\slot };
    assign _e_28943 = {\slot_checks };
    assign _e_28941 = _e_28942 & _e_28943;
    assign _e_6053 = _e_28941;
    assign _e_6057 = \cfg [72];
    assign _e_28952 = {_e_6057};
    assign _e_28951 = ~_e_28952;
    assign _e_6056 = _e_28951;
    assign _e_28960 = {_e_6053};
    assign _e_28961 = {_e_6056};
    assign _e_28959 = _e_28960 & _e_28961;
    assign _e_28958 = _e_28959;
    (* src = "src/sm/line_coder.spade:65,58" *)
    
    \ferisc::sm::line_coder::stuff_level  \stuff_level_0 (.cfg_i(\cfg ), .c_i(\c ), .output__(_e_6061));
    assign _e_28968 = \sample  != _e_6061;
    assign _e_28972 = {_e_28958};
    assign _e_28973 = {_e_28968};
    assign _e_28971 = _e_28972 & _e_28973;
    assign _e_28970 = _e_28971;
    assign _e_6067 = \cfg [72];
    assign _e_28982 = {\bit_sampled };
    assign _e_28983 = {_e_6067};
    assign _e_28981 = _e_28982 & _e_28983;
    assign _e_28980 = _e_28981;
    assign _e_6071 = \c [7];
    assign _e_28990 = \sample  == _e_6071;
    assign _e_28994 = {_e_28980};
    assign _e_28995 = {_e_28990};
    assign _e_28993 = _e_28994 & _e_28995;
    assign _e_28992 = _e_28993;
    assign _e_29004 = {_e_28970};
    assign _e_29005 = {_e_28992};
    assign _e_29003 = _e_29004 | _e_29005;
    assign _e_29002 = _e_29003;
    assign output__ = _e_29002;
endmodule


module \ferisc::sm::line_coder::rx_decode  (
        input[166:0] cfg_i,
        input[42:0] c_i,
        input sample_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::rx_decode )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    logic \sample ;
    assign \sample  = sample_i;
    (* src = "src/sm/line_coder.spade:70,8" *)
    logic _e_6075;
    (* src = "src/sm/line_coder.spade:70,42" *)
    logic _e_6080;
    (* src = "src/sm/line_coder.spade:70,63" *)
    logic _e_6085;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_29012;
    (* src = "src/sm/line_coder.spade:70,39" *)
    logic _e_6079;
    (* src = "src/sm/line_coder.spade:70,5" *)
    logic _e_6074;
    assign _e_6075 = \cfg [72];
    assign _e_6080 = \cfg [75];
    assign _e_6085 = \c [7];
    assign _e_29012 = \sample  == _e_6085;
    assign _e_6079 = _e_6080 ? _e_29012 : \sample ;
    assign _e_6074 = _e_6075 ? \sample  : _e_6079;
    assign output__ = _e_6074;
endmodule


module \ferisc::sm::line_coder::first_bit  (
        input[166:0] cfg_i,
        input[31:0] osr_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::first_bit )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[31:0] \osr ;
    assign \osr  = osr_i;
    (* src = "src/sm/line_coder.spade:75,8" *)
    logic _e_6091;
    localparam[31:0] _e_6097 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_29017;
    logic[31:0] _e_29016;
    localparam[31:0] _e_6098 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29022;
    localparam[31:0] _e_6103 = 32'd31;
    (* src = "src/sm/line_coder.spade:75,54" *)
    logic[31:0] _e_6101;
    localparam[31:0] _e_6104 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6100;
    (* src = "src/sm/line_coder.spade:75,5" *)
    logic _e_6090;
    assign _e_6091 = \cfg [117];
    assign \lhs  = \osr ;
    assign \rhs  = _e_6097;
    assign _e_29017 = \lhs  & \rhs ;
    assign _e_29016 = _e_29017;
    assign _e_29022 = _e_29016 == _e_6098;
    assign _e_6101 = \osr  >> _e_6103;
    assign _e_6100 = _e_6101 == _e_6104;
    assign _e_6090 = _e_6091 ? _e_29022 : _e_6100;
    assign output__ = _e_6090;
endmodule


module \ferisc::sm::line_coder::tx_encode  (
        input[166:0] cfg_i,
        input[42:0] c_i,
        input tx_bit_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::tx_encode )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    logic \tx_bit ;
    assign \tx_bit  = tx_bit_i;
    (* src = "src/sm/line_coder.spade:79,8" *)
    logic _e_6107;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29028;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29027;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_6110;
    (* src = "src/sm/line_coder.spade:79,43" *)
    logic _e_6113;
    (* src = "src/sm/line_coder.spade:79,64" *)
    logic _e_6118;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_29034;
    (* src = "src/sm/line_coder.spade:79,40" *)
    logic _e_6112;
    (* src = "src/sm/line_coder.spade:79,5" *)
    logic _e_6106;
    assign _e_6107 = \cfg [72];
    assign _e_29028 = {\tx_bit };
    assign _e_29027 = ~_e_29028;
    assign _e_6110 = _e_29027;
    assign _e_6113 = \cfg [75];
    assign _e_6118 = \c [7];
    assign _e_29034 = \tx_bit  == _e_6118;
    assign _e_6112 = _e_6113 ? _e_29034 : \tx_bit ;
    assign _e_6106 = _e_6107 ? _e_6110 : _e_6112;
    assign output__ = _e_6106;
endmodule


module \ferisc::sm::line_coder::crc_step  (
        input[31:0] crc_i,
        input[31:0] poly_i,
        input d_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::crc_step )
    logic[31:0] \crc ;
    assign \crc  = crc_i;
    logic[31:0] \poly ;
    assign \poly  = poly_i;
    logic \d ;
    assign \d  = d_i;
    localparam[31:0] _e_6127 = 32'd31;
    (* src = "src/sm/line_coder.spade:84,21" *)
    logic[31:0] _e_6125;
    localparam[31:0] _e_6128 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6124;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic \feedback ;
    localparam[31:0] _e_6133 = 32'd1;
    (* src = "src/sm/line_coder.spade:85,19" *)
    logic[31:0] \shifted ;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:417,34" *)
    logic[31:0] _e_29043;
    logic[31:0] _e_6138;
    (* src = "src/sm/line_coder.spade:86,5" *)
    logic[31:0] _e_6135;
    assign _e_6125 = \crc  >> _e_6127;
    assign _e_6124 = _e_6125 == _e_6128;
    assign \feedback  = _e_6124 != \d ;
    assign \shifted  = \crc  << _e_6133;
    assign \lhs  = \shifted ;
    assign \rhs  = \poly ;
    assign _e_29043 = \lhs  ^ \rhs ;
    assign _e_6138 = _e_29043;
    assign _e_6135 = \feedback  ? _e_6138 : \shifted ;
    assign output__ = _e_6135;
endmodule


module \ferisc::sm::line_coder::next_coder  (
        input[2:0] line_i,
        input[166:0] cfg_i,
        input[42:0] c_i,
        input[41:0] e_i,
        output[42:0] output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::next_coder )
    logic[2:0] \line ;
    assign \line  = line_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[42:0] \c ;
    assign \c  = c_i;
    logic[41:0] \e ;
    assign \e  = e_i;
    (* src = "src/sm/line_coder.spade:109,21" *)
    logic _e_6145;
    (* src = "src/sm/line_coder.spade:109,36" *)
    logic _e_6148;
    (* src = "src/sm/line_coder.spade:109,48" *)
    logic _e_6150;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29050;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29051;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29049;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6147;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29060;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29061;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29059;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \code_done ;
    (* src = "src/sm/line_coder.spade:110,20" *)
    logic _e_6154;
    (* src = "src/sm/line_coder.spade:110,34" *)
    logic _e_6156;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29070;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29071;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29069;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \set_done ;
    (* src = "src/sm/line_coder.spade:111,23" *)
    logic _e_6160;
    (* src = "src/sm/line_coder.spade:111,34" *)
    logic _e_6163;
    (* src = "src/sm/line_coder.spade:111,52" *)
    logic _e_6166;
    (* src = "src/sm/line_coder.spade:111,20" *)
    logic \code_bit ;
    (* src = "src/sm/line_coder.spade:112,25" *)
    logic _e_6170;
    (* src = "src/sm/line_coder.spade:112,36" *)
    logic _e_6173;
    (* src = "src/sm/line_coder.spade:112,55" *)
    logic _e_6176;
    (* src = "src/sm/line_coder.spade:112,22" *)
    logic \code_level ;
    (* src = "src/sm/line_coder.spade:114,34" *)
    logic[2:0] _e_6181;
    localparam[2:0] _e_6183 = 1;
    (* src = "src/sm/line_coder.spade:114,34" *)
    logic[3:0] _e_6180;
    (* src = "src/sm/line_coder.spade:114,28" *)
    logic[2:0] \run_inc ;
    (* src = "src/sm/line_coder.spade:115,32" *)
    logic _e_6186;
    localparam[2:0] _e_6194 = 0;
    (* src = "src/sm/line_coder.spade:116,9" *)
    logic[2:0] _e_6189;
    (* src = "src/sm/line_coder.spade:118,26" *)
    logic _e_6199;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_6197;
    localparam[2:0] _e_6204 = 1;
    (* src = "src/sm/line_coder.spade:118,9" *)
    logic[2:0] _e_6196;
    (* src = "src/sm/line_coder.spade:115,29" *)
    logic[2:0] \run_data ;
    (* src = "src/sm/line_coder.spade:121,21" *)
    logic[32:0] _e_6215;
    (* src = "src/sm/line_coder.spade:122,9" *)
    logic[31:0] \value ;
    logic _e_7160;
    localparam[0:0] _e_7161 = 1;
    logic _e_7162;
    (* src = "src/sm/line_coder.spade:122,32" *)
    logic[31:0] _e_6213;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_29083;
    logic[31:0] _e_29082;
    logic _e_7164;
    (* src = "src/sm/line_coder.spade:123,41" *)
    logic[31:0] _e_6220;
    (* src = "src/sm/line_coder.spade:123,48" *)
    logic[31:0] _e_6222;
    (* src = "src/sm/line_coder.spade:123,32" *)
    logic[31:0] _e_6219;
    (* src = "src/sm/line_coder.spade:123,81" *)
    logic[31:0] _e_6226;
    (* src = "src/sm/line_coder.spade:123,17" *)
    logic[31:0] _e_6216;
    (* src = "src/sm/line_coder.spade:121,15" *)
    logic[31:0] \crc ;
    localparam[2:0] _e_6232 = 0;
    (* src = "src/sm/line_coder.spade:127,15" *)
    logic _e_6234;
    (* src = "src/sm/line_coder.spade:128,12" *)
    logic _e_6238;
    localparam[2:0] _e_6241 = 0;
    localparam[2:0] _e_6243 = 1;
    (* src = "src/sm/line_coder.spade:128,9" *)
    logic[2:0] _e_6237;
    (* src = "src/sm/line_coder.spade:132,9" *)
    logic[2:0] _e_6249;
    (* src = "src/sm/line_coder.spade:129,12" *)
    logic[2:0] _e_6244;
    (* src = "src/sm/line_coder.spade:127,12" *)
    logic[2:0] _e_6233;
    (* src = "src/sm/line_coder.spade:125,15" *)
    logic[2:0] \run ;
    (* src = "src/sm/line_coder.spade:134,20" *)
    logic _e_6253;
    (* src = "src/sm/line_coder.spade:135,12" *)
    logic _e_6257;
    (* src = "src/sm/line_coder.spade:135,25" *)
    logic _e_6260;
    (* src = "src/sm/line_coder.spade:135,43" *)
    logic _e_6263;
    (* src = "src/sm/line_coder.spade:135,9" *)
    logic _e_6256;
    (* src = "src/sm/line_coder.spade:137,9" *)
    logic _e_6269;
    (* src = "src/sm/line_coder.spade:140,12" *)
    logic _e_6276;
    (* src = "src/sm/line_coder.spade:140,30" *)
    logic _e_6278;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29090;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29091;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29089;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29088;
    (* src = "src/sm/line_coder.spade:140,41" *)
    logic _e_6281;
    (* src = "src/sm/line_coder.spade:140,9" *)
    logic _e_6274;
    (* src = "src/sm/line_coder.spade:142,9" *)
    logic _e_6286;
    (* src = "src/sm/line_coder.spade:138,12" *)
    logic _e_6271;
    (* src = "src/sm/line_coder.spade:136,12" *)
    logic _e_6266;
    (* src = "src/sm/line_coder.spade:134,17" *)
    logic \level ;
    localparam[0:0] _e_6292 = 0;
    (* src = "src/sm/line_coder.spade:146,15" *)
    logic _e_6295;
    (* src = "src/sm/line_coder.spade:146,25" *)
    logic _e_6297;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29100;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29101;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29099;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29098;
    (* src = "src/sm/line_coder.spade:147,10" *)
    logic _e_6301;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29110;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29109;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_6300;
    (* src = "src/sm/line_coder.spade:148,28" *)
    logic _e_6306;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29118;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29119;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29117;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29116;
    (* src = "src/sm/line_coder.spade:149,9" *)
    logic _e_6309;
    (* src = "src/sm/line_coder.spade:151,9" *)
    logic _e_6312;
    (* src = "src/sm/line_coder.spade:148,12" *)
    logic _e_6303;
    (* src = "src/sm/line_coder.spade:146,12" *)
    logic _e_6293;
    (* src = "src/sm/line_coder.spade:144,16" *)
    logic \half ;
    (* src = "src/sm/line_coder.spade:153,19" *)
    logic _e_6316;
    (* src = "src/sm/line_coder.spade:153,28" *)
    logic _e_6319;
    (* src = "src/sm/line_coder.spade:153,46" *)
    logic _e_6322;
    (* src = "src/sm/line_coder.spade:153,16" *)
    logic \last ;
    (* src = "src/sm/line_coder.spade:155,21" *)
    logic _e_6327;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29128;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29129;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29127;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6326;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29138;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29139;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29137;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \line_done ;
    (* src = "src/sm/line_coder.spade:156,66" *)
    logic[4:0] _e_6340;
    (* src = "src/sm/line_coder.spade:156,85" *)
    logic _e_6343;
    (* src = "src/sm/line_coder.spade:156,93" *)
    logic _e_6345;
    (* src = "src/sm/line_coder.spade:156,51" *)
    logic[4:0] _e_6338;
    (* src = "src/sm/line_coder.spade:156,5" *)
    logic[42:0] _e_6332;
    assign _e_6145 = \e [39];
    assign _e_6148 = \line [2];
    assign _e_6150 = \line [1];
    assign _e_29050 = {_e_6148};
    assign _e_29051 = {_e_6150};
    assign _e_29049 = _e_29050 | _e_29051;
    assign _e_6147 = _e_29049;
    assign _e_29060 = {_e_6145};
    assign _e_29061 = {_e_6147};
    assign _e_29059 = _e_29060 & _e_29061;
    assign \code_done  = _e_29059;
    assign _e_6154 = \e [39];
    assign _e_6156 = \line [0];
    assign _e_29070 = {_e_6154};
    assign _e_29071 = {_e_6156};
    assign _e_29069 = _e_29070 & _e_29071;
    assign \set_done  = _e_29069;
    assign _e_6160 = \line [2];
    assign _e_6163 = \e [36];
    assign _e_6166 = \e [34];
    assign \code_bit  = _e_6160 ? _e_6163 : _e_6166;
    assign _e_6170 = \line [2];
    assign _e_6173 = \e [35];
    assign _e_6176 = \e [38];
    assign \code_level  = _e_6170 ? _e_6173 : _e_6176;
    assign _e_6181 = \c [10:8];
    assign _e_6180 = _e_6181 + _e_6183;
    assign \run_inc  = _e_6180[2:0];
    assign _e_6186 = \cfg [74];
    assign _e_6189 = \code_bit  ? \run_inc  : _e_6194;
    assign _e_6199 = \c [7];
    assign _e_6197 = \code_level  == _e_6199;
    assign _e_6196 = _e_6197 ? \run_inc  : _e_6204;
    assign \run_data  = _e_6186 ? _e_6189 : _e_6196;
    assign _e_6215 = \e [32:0];
    assign \value  = _e_6215[31:0];
    assign _e_7160 = _e_6215[32] == 1'd1;
    assign _e_7162 = _e_7160 && _e_7161;
    assign _e_6213 = \cfg [31:0];
    assign \lhs  = \value ;
    assign \rhs  = _e_6213;
    assign _e_29083 = \lhs  & \rhs ;
    assign _e_29082 = _e_29083;
    assign _e_7164 = _e_6215[32] == 1'd0;
    assign _e_6220 = \c [42:11];
    assign _e_6222 = \cfg [63:32];
    (* src = "src/sm/line_coder.spade:123,32" *)
    
    \ferisc::sm::line_coder::crc_step  \crc_step_0 (.crc_i(_e_6220), .poly_i(_e_6222), .d_i(\code_bit ), .output__(_e_6219));
    assign _e_6226 = \c [42:11];
    assign _e_6216 = \code_done  ? _e_6219 : _e_6226;
    always_comb begin
        priority casez ({_e_7162, _e_7164})
            2'b1?: \crc  = _e_29082;
            2'b01: \crc  = _e_6216;
            2'b?: \crc  = 32'dx;
        endcase
    end
    assign _e_6234 = \e [40];
    assign _e_6238 = \cfg [74];
    assign _e_6237 = _e_6238 ? _e_6241 : _e_6243;
    assign _e_6249 = \c [10:8];
    assign _e_6244 = \code_done  ? \run_data  : _e_6249;
    assign _e_6233 = _e_6234 ? _e_6237 : _e_6244;
    assign \run  = \set_done  ? _e_6232 : _e_6233;
    assign _e_6253 = \e [40];
    assign _e_6257 = \line [1];
    assign _e_6260 = \e [38];
    (* src = "src/sm/line_coder.spade:135,43" *)
    
    \ferisc::sm::line_coder::extra_level  \extra_level_0 (.cfg_i(\cfg ), .c_i(\c ), .output__(_e_6263));
    assign _e_6256 = _e_6257 ? _e_6260 : _e_6263;
    assign _e_6269 = \e [33];
    assign _e_6276 = \cfg [72];
    assign _e_6278 = \line [2];
    assign _e_29090 = {_e_6276};
    assign _e_29091 = {_e_6278};
    assign _e_29089 = _e_29090 & _e_29091;
    assign _e_29088 = _e_29089;
    assign _e_6281 = \e [36];
    assign _e_6274 = _e_29088 ? _e_6281 : \code_level ;
    assign _e_6286 = \c [7];
    assign _e_6271 = \code_done  ? _e_6274 : _e_6286;
    assign _e_6266 = \set_done  ? _e_6269 : _e_6271;
    assign \level  = _e_6253 ? _e_6256 : _e_6266;
    assign _e_6295 = \e [40];
    assign _e_6297 = \cfg [72];
    assign _e_29100 = {_e_6295};
    assign _e_29101 = {_e_6297};
    assign _e_29099 = _e_29100 & _e_29101;
    assign _e_29098 = _e_29099;
    assign _e_6301 = \c [6];
    assign _e_29110 = {_e_6301};
    assign _e_29109 = ~_e_29110;
    assign _e_6300 = _e_29109;
    assign _e_6306 = \cfg [72];
    assign _e_29118 = {\code_done };
    assign _e_29119 = {_e_6306};
    assign _e_29117 = _e_29118 & _e_29119;
    assign _e_29116 = _e_29117;
    assign _e_6309 = \line [2];
    assign _e_6312 = \c [6];
    assign _e_6303 = _e_29116 ? _e_6309 : _e_6312;
    assign _e_6293 = _e_29098 ? _e_6300 : _e_6303;
    assign \half  = \set_done  ? _e_6292 : _e_6293;
    assign _e_6316 = \e [41];
    assign _e_6319 = \e [38];
    assign _e_6322 = \c [5];
    assign \last  = _e_6316 ? _e_6319 : _e_6322;
    assign _e_6327 = \e [40];
    assign _e_29128 = {_e_6327};
    assign _e_29129 = {\code_done };
    assign _e_29127 = _e_29128 | _e_29129;
    assign _e_6326 = _e_29127;
    assign _e_29138 = {_e_6326};
    assign _e_29139 = {\set_done };
    assign _e_29137 = _e_29138 | _e_29139;
    assign \line_done  = _e_29137;
    assign _e_6340 = \c [4:0];
    assign _e_6343 = \e [37];
    assign _e_6345 = \e [41];
    (* src = "src/sm/line_coder.spade:156,51" *)
    
    \ferisc::sm::line_coder::next_pace  \next_pace_0 (.cfg_i(\cfg ), .pace_i(_e_6340), .line_done_i(\line_done ), .edge_i(_e_6343), .step_i(_e_6345), .output__(_e_6338));
    assign _e_6332 = {\crc , \run , \level , \half , \last , _e_6338};
    assign output__ = _e_6332;
endmodule


module \ferisc::sm::line_coder::next_pace  (
        input[166:0] cfg_i,
        input[4:0] pace_i,
        input line_done_i,
        input edge_i,
        input step_i,
        output[4:0] output__
    );
    `COCOTB_CODE( ferisc::sm::line_coder::next_pace )
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[4:0] \pace ;
    assign \pace  = pace_i;
    logic \line_done ;
    assign \line_done  = line_done_i;
    logic \edge ;
    assign \edge  = edge_i;
    logic \step ;
    assign \step  = step_i;
    (* src = "src/sm/line_coder.spade:167,35" *)
    logic[4:0] _e_6350;
    localparam[4:0] _e_6352 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6349;
    localparam[4:0] _e_6354 = 0;
    (* src = "src/sm/line_coder.spade:167,72" *)
    logic[4:0] _e_6358;
    localparam[4:0] _e_6360 = 1;
    (* src = "src/sm/line_coder.spade:167,71" *)
    logic[4:0] _e_6357;
    localparam[4:0] _e_6361 = 1;
    (* src = "src/sm/line_coder.spade:167,71" *)
    logic[4:0] _e_6356;
    (* src = "src/sm/line_coder.spade:167,32" *)
    logic[4:0] \half_period ;
    (* src = "src/sm/line_coder.spade:168,45" *)
    logic[4:0] _e_6367;
    localparam[4:0] _e_6369 = 31;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_6366;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29152;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29153;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29151;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29150;
    (* src = "src/sm/line_coder.spade:168,75" *)
    logic[4:0] _e_6373;
    localparam[4:0] _e_6375 = 1;
    (* src = "src/sm/line_coder.spade:168,75" *)
    logic[5:0] _e_6372;
    (* src = "src/sm/line_coder.spade:168,69" *)
    logic[4:0] _e_6371;
    (* src = "src/sm/line_coder.spade:168,105" *)
    logic[4:0] _e_6377;
    (* src = "src/sm/line_coder.spade:168,34" *)
    logic[4:0] \period_nudged ;
    localparam[4:0] _e_6393 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_6391;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29164;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29165;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29163;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6389;
    localparam[4:0] _e_6397 = 1;
    (* src = "src/sm/line_coder.spade:174,9" *)
    logic[4:0] _e_6395;
    (* src = "src/sm/line_coder.spade:173,12" *)
    logic[4:0] _e_6388;
    (* src = "src/sm/line_coder.spade:171,12" *)
    logic[4:0] _e_6384;
    (* src = "src/sm/line_coder.spade:169,5" *)
    logic[4:0] _e_6380;
    assign _e_6350 = \cfg [68:64];
    assign _e_6349 = _e_6350 == _e_6352;
    assign _e_6358 = \cfg [68:64];
    (* src = "src/sm/line_coder.spade:167,71" *)
    
    \core::ops::impl#81::wrapping_sub[2613]  \wrapping_sub_0 (.self_i(_e_6358), .rhs_i(_e_6360), .output__(_e_6357));
    assign _e_6356 = _e_6357 >> _e_6361;
    assign \half_period  = _e_6349 ? _e_6354 : _e_6356;
    assign _e_6367 = \cfg [68:64];
    assign _e_6366 = _e_6367 != _e_6369;
    assign _e_29152 = {\edge };
    assign _e_29153 = {_e_6366};
    assign _e_29151 = _e_29152 & _e_29153;
    assign _e_29150 = _e_29151;
    assign _e_6373 = \cfg [68:64];
    assign _e_6372 = _e_6373 + _e_6375;
    assign _e_6371 = _e_6372[4:0];
    assign _e_6377 = \cfg [68:64];
    assign \period_nudged  = _e_29150 ? _e_6371 : _e_6377;
    assign _e_6391 = \pace  != _e_6393;
    assign _e_29164 = {\step };
    assign _e_29165 = {_e_6391};
    assign _e_29163 = _e_29164 & _e_29165;
    assign _e_6389 = _e_29163;
    (* src = "src/sm/line_coder.spade:174,9" *)
    
    \core::ops::impl#81::wrapping_sub[2613]  \wrapping_sub_1 (.self_i(\pace ), .rhs_i(_e_6397), .output__(_e_6395));
    assign _e_6388 = _e_6389 ? _e_6395 : \pace ;
    assign _e_6384 = \edge  ? \half_period  : _e_6388;
    assign _e_6380 = \line_done  ? \period_nudged  : _e_6384;
    assign output__ = _e_6380;
endmodule


module \ferisc::sm::config::thresh  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::sm::config::thresh )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_6404 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6402;
    localparam[5:0] _e_6406 = 32;
    logic[5:0] _e_6408;
    (* src = "src/sm/config.spade:52,5" *)
    logic[5:0] _e_6401;
    assign _e_6402 = \field  == _e_6404;
    assign _e_6408 = {1'b0, \field };
    assign _e_6401 = _e_6402 ? _e_6406 : _e_6408;
    assign output__ = _e_6401;
endmodule


module \ferisc::sm::config::crc_mask  (
        input[31:0] poly_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::config::crc_mask )
    logic[31:0] \poly ;
    assign \poly  = poly_i;
    localparam[31:0] _e_6415 = 32'd1;
    (* src = "src/sm/config.spade:57,21" *)
    logic[31:0] _e_6413;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_29177;
    logic[31:0] \m1 ;
    localparam[31:0] _e_6421 = 32'd2;
    (* src = "src/sm/config.spade:58,19" *)
    logic[31:0] _e_6419;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_29185;
    logic[31:0] \m2 ;
    localparam[31:0] _e_6427 = 32'd4;
    (* src = "src/sm/config.spade:59,19" *)
    logic[31:0] _e_6425;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_29193;
    logic[31:0] \m4 ;
    localparam[31:0] _e_6433 = 32'd8;
    (* src = "src/sm/config.spade:60,19" *)
    logic[31:0] _e_6431;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_29201;
    logic[31:0] \m8 ;
    localparam[31:0] _e_6439 = 32'd16;
    (* src = "src/sm/config.spade:61,10" *)
    logic[31:0] _e_6437;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_29209;
    logic[31:0] _e_6435;
    assign _e_6413 = \poly  << _e_6415;
    assign \lhs  = \poly ;
    assign \rhs  = _e_6413;
    assign _e_29177 = \lhs  | \rhs ;
    assign \m1  = _e_29177;
    assign _e_6419 = \m1  << _e_6421;
    assign lhs_n1 = \m1 ;
    assign rhs_n1 = _e_6419;
    assign _e_29185 = lhs_n1 | rhs_n1;
    assign \m2  = _e_29185;
    assign _e_6425 = \m2  << _e_6427;
    assign lhs_n2 = \m2 ;
    assign rhs_n2 = _e_6425;
    assign _e_29193 = lhs_n2 | rhs_n2;
    assign \m4  = _e_29193;
    assign _e_6431 = \m4  << _e_6433;
    assign lhs_n3 = \m4 ;
    assign rhs_n3 = _e_6431;
    assign _e_29201 = lhs_n3 | rhs_n3;
    assign \m8  = _e_29201;
    assign _e_6437 = \m8  << _e_6439;
    assign lhs_n4 = \m8 ;
    assign rhs_n4 = _e_6437;
    assign _e_29209 = lhs_n4 | rhs_n4;
    assign _e_6435 = _e_29209;
    assign output__ = _e_6435;
endmodule


module \ferisc::sm::config::decode_config  (
        input[31:0] clkdiv_i,
        input[31:0] execctrl_i,
        input[31:0] shiftctrl_i,
        input[31:0] pinctrl_i,
        input[31:0] codectrl_i,
        input[31:0] crcpoly_i,
        output[166:0] output__
    );
    `COCOTB_CODE( ferisc::sm::config::decode_config )
    logic[31:0] \clkdiv ;
    assign \clkdiv  = clkdiv_i;
    logic[31:0] \execctrl ;
    assign \execctrl  = execctrl_i;
    logic[31:0] \shiftctrl ;
    assign \shiftctrl  = shiftctrl_i;
    logic[31:0] \pinctrl ;
    assign \pinctrl  = pinctrl_i;
    logic[31:0] \codectrl ;
    assign \codectrl  = codectrl_i;
    logic[31:0] \crcpoly ;
    assign \crcpoly  = crcpoly_i;
    (* src = "src/sm/config.spade:73,17" *)
    logic[15:0] _e_6442;
    localparam[31:0] _e_6446 = 32'd16;
    (* src = "src/sm/config.spade:74,18" *)
    logic[7:0] _e_6444;
    localparam[31:0] _e_6449 = 32'd0;
    (* src = "src/sm/config.spade:75,22" *)
    logic[7:0] _e_6447;
    localparam[31:0] _e_6452 = 32'd8;
    (* src = "src/sm/config.spade:76,19" *)
    logic[7:0] _e_6450;
    localparam[31:0] _e_6455 = 32'd16;
    (* src = "src/sm/config.spade:77,18" *)
    logic[3:0] _e_6453;
    localparam[31:0] _e_6458 = 32'd20;
    (* src = "src/sm/config.spade:78,18" *)
    logic _e_6456;
    localparam[31:0] _e_6461 = 32'd21;
    (* src = "src/sm/config.spade:79,23" *)
    logic _e_6459;
    localparam[31:0] _e_6464 = 32'd0;
    (* src = "src/sm/config.spade:80,19" *)
    logic _e_6462;
    localparam[31:0] _e_6467 = 32'd1;
    (* src = "src/sm/config.spade:81,19" *)
    logic _e_6465;
    localparam[31:0] _e_6470 = 32'd2;
    (* src = "src/sm/config.spade:82,19" *)
    logic _e_6468;
    localparam[31:0] _e_6473 = 32'd3;
    (* src = "src/sm/config.spade:83,20" *)
    logic _e_6471;
    localparam[31:0] _e_6477 = 32'd8;
    (* src = "src/sm/config.spade:84,29" *)
    logic[4:0] _e_6475;
    (* src = "src/sm/config.spade:84,22" *)
    logic[5:0] _e_6474;
    localparam[31:0] _e_6481 = 32'd16;
    (* src = "src/sm/config.spade:85,29" *)
    logic[4:0] _e_6479;
    (* src = "src/sm/config.spade:85,22" *)
    logic[5:0] _e_6478;
    localparam[31:0] _e_6484 = 32'd0;
    (* src = "src/sm/config.spade:86,19" *)
    logic[3:0] _e_6482;
    localparam[31:0] _e_6487 = 32'd4;
    (* src = "src/sm/config.spade:87,20" *)
    logic[4:0] _e_6485;
    localparam[31:0] _e_6490 = 32'd9;
    (* src = "src/sm/config.spade:88,19" *)
    logic[3:0] _e_6488;
    localparam[31:0] _e_6493 = 32'd13;
    (* src = "src/sm/config.spade:89,20" *)
    logic[2:0] _e_6491;
    localparam[31:0] _e_6496 = 32'd16;
    (* src = "src/sm/config.spade:90,20" *)
    logic[3:0] _e_6494;
    localparam[31:0] _e_6499 = 32'd20;
    (* src = "src/sm/config.spade:91,21" *)
    logic[2:0] _e_6497;
    localparam[31:0] _e_6502 = 32'd24;
    (* src = "src/sm/config.spade:92,18" *)
    logic[3:0] _e_6500;
    localparam[31:0] _e_6505 = 32'd0;
    (* src = "src/sm/config.spade:93,18" *)
    logic _e_6503;
    localparam[31:0] _e_6508 = 32'd1;
    (* src = "src/sm/config.spade:94,18" *)
    logic _e_6506;
    localparam[31:0] _e_6511 = 32'd2;
    (* src = "src/sm/config.spade:95,15" *)
    logic _e_6509;
    localparam[31:0] _e_6514 = 32'd3;
    (* src = "src/sm/config.spade:96,21" *)
    logic _e_6512;
    localparam[31:0] _e_6517 = 32'd7;
    (* src = "src/sm/config.spade:97,17" *)
    logic _e_6515;
    localparam[31:0] _e_6520 = 32'd13;
    (* src = "src/sm/config.spade:98,21" *)
    logic _e_6518;
    localparam[31:0] _e_6523 = 32'd4;
    (* src = "src/sm/config.spade:99,20" *)
    logic[2:0] _e_6521;
    localparam[31:0] _e_6526 = 32'd8;
    (* src = "src/sm/config.spade:100,20" *)
    logic[4:0] _e_6524;
    (* src = "src/sm/config.spade:102,19" *)
    logic[31:0] _e_6528;
    (* src = "src/sm/config.spade:72,5" *)
    logic[166:0] _e_6441;
    assign _e_6442 = \clkdiv [15:0];
    (* src = "src/sm/config.spade:74,18" *)
    
    \ferisc::bits::field[2625]  \field_0 (.v_i(\clkdiv ), .lsb_i(_e_6446), .output__(_e_6444));
    (* src = "src/sm/config.spade:75,22" *)
    
    \ferisc::bits::field[2625]  \field_1 (.v_i(\execctrl ), .lsb_i(_e_6449), .output__(_e_6447));
    (* src = "src/sm/config.spade:76,19" *)
    
    \ferisc::bits::field[2625]  \field_2 (.v_i(\execctrl ), .lsb_i(_e_6452), .output__(_e_6450));
    (* src = "src/sm/config.spade:77,18" *)
    
    \ferisc::bits::field[2626]  \field_3 (.v_i(\execctrl ), .lsb_i(_e_6455), .output__(_e_6453));
    (* src = "src/sm/config.spade:78,18" *)
    
    \ferisc::bits::flag  \flag_0 (.v_i(\execctrl ), .b_i(_e_6458), .output__(_e_6456));
    (* src = "src/sm/config.spade:79,23" *)
    
    \ferisc::bits::flag  \flag_1 (.v_i(\execctrl ), .b_i(_e_6461), .output__(_e_6459));
    (* src = "src/sm/config.spade:80,19" *)
    
    \ferisc::bits::flag  \flag_2 (.v_i(\shiftctrl ), .b_i(_e_6464), .output__(_e_6462));
    (* src = "src/sm/config.spade:81,19" *)
    
    \ferisc::bits::flag  \flag_3 (.v_i(\shiftctrl ), .b_i(_e_6467), .output__(_e_6465));
    (* src = "src/sm/config.spade:82,19" *)
    
    \ferisc::bits::flag  \flag_4 (.v_i(\shiftctrl ), .b_i(_e_6470), .output__(_e_6468));
    (* src = "src/sm/config.spade:83,20" *)
    
    \ferisc::bits::flag  \flag_5 (.v_i(\shiftctrl ), .b_i(_e_6473), .output__(_e_6471));
    (* src = "src/sm/config.spade:84,29" *)
    
    \ferisc::bits::field[2627]  \field_4 (.v_i(\shiftctrl ), .lsb_i(_e_6477), .output__(_e_6475));
    (* src = "src/sm/config.spade:84,22" *)
    
    \ferisc::sm::config::thresh  \thresh_0 (.field_i(_e_6475), .output__(_e_6474));
    (* src = "src/sm/config.spade:85,29" *)
    
    \ferisc::bits::field[2627]  \field_5 (.v_i(\shiftctrl ), .lsb_i(_e_6481), .output__(_e_6479));
    (* src = "src/sm/config.spade:85,22" *)
    
    \ferisc::sm::config::thresh  \thresh_1 (.field_i(_e_6479), .output__(_e_6478));
    (* src = "src/sm/config.spade:86,19" *)
    
    \ferisc::bits::field[2626]  \field_6 (.v_i(\pinctrl ), .lsb_i(_e_6484), .output__(_e_6482));
    (* src = "src/sm/config.spade:87,20" *)
    
    \ferisc::bits::field[2627]  \field_7 (.v_i(\pinctrl ), .lsb_i(_e_6487), .output__(_e_6485));
    (* src = "src/sm/config.spade:88,19" *)
    
    \ferisc::bits::field[2626]  \field_8 (.v_i(\pinctrl ), .lsb_i(_e_6490), .output__(_e_6488));
    (* src = "src/sm/config.spade:89,20" *)
    
    \ferisc::bits::field[2628]  \field_9 (.v_i(\pinctrl ), .lsb_i(_e_6493), .output__(_e_6491));
    (* src = "src/sm/config.spade:90,20" *)
    
    \ferisc::bits::field[2626]  \field_10 (.v_i(\pinctrl ), .lsb_i(_e_6496), .output__(_e_6494));
    (* src = "src/sm/config.spade:91,21" *)
    
    \ferisc::bits::field[2628]  \field_11 (.v_i(\pinctrl ), .lsb_i(_e_6499), .output__(_e_6497));
    (* src = "src/sm/config.spade:92,18" *)
    
    \ferisc::bits::field[2626]  \field_12 (.v_i(\pinctrl ), .lsb_i(_e_6502), .output__(_e_6500));
    (* src = "src/sm/config.spade:93,18" *)
    
    \ferisc::bits::flag  \flag_6 (.v_i(\codectrl ), .b_i(_e_6505), .output__(_e_6503));
    (* src = "src/sm/config.spade:94,18" *)
    
    \ferisc::bits::flag  \flag_7 (.v_i(\codectrl ), .b_i(_e_6508), .output__(_e_6506));
    (* src = "src/sm/config.spade:95,15" *)
    
    \ferisc::bits::flag  \flag_8 (.v_i(\codectrl ), .b_i(_e_6511), .output__(_e_6509));
    (* src = "src/sm/config.spade:96,21" *)
    
    \ferisc::bits::flag  \flag_9 (.v_i(\codectrl ), .b_i(_e_6514), .output__(_e_6512));
    (* src = "src/sm/config.spade:97,17" *)
    
    \ferisc::bits::flag  \flag_10 (.v_i(\codectrl ), .b_i(_e_6517), .output__(_e_6515));
    (* src = "src/sm/config.spade:98,21" *)
    
    \ferisc::bits::flag  \flag_11 (.v_i(\codectrl ), .b_i(_e_6520), .output__(_e_6518));
    (* src = "src/sm/config.spade:99,20" *)
    
    \ferisc::bits::field[2628]  \field_13 (.v_i(\codectrl ), .lsb_i(_e_6523), .output__(_e_6521));
    (* src = "src/sm/config.spade:100,20" *)
    
    \ferisc::bits::field[2627]  \field_14 (.v_i(\codectrl ), .lsb_i(_e_6526), .output__(_e_6524));
    (* src = "src/sm/config.spade:102,19" *)
    
    \ferisc::sm::config::crc_mask  \crc_mask_0 (.poly_i(\crcpoly ), .output__(_e_6528));
    assign _e_6441 = {_e_6442, _e_6444, _e_6447, _e_6450, _e_6453, _e_6456, _e_6459, _e_6462, _e_6465, _e_6468, _e_6471, _e_6474, _e_6478, _e_6482, _e_6485, _e_6488, _e_6491, _e_6494, _e_6497, _e_6500, _e_6503, _e_6506, _e_6509, _e_6512, _e_6515, _e_6518, _e_6521, _e_6524, \crcpoly , _e_6528};
    assign output__ = _e_6441;
endmodule


module pynq_top (
        input clk,
        input ja_sck,
        input ja_csn,
        input ja_mosi,
        output ja_miso,
        output[3:0] leds_4bits_tri_o,
        output[5:0] rgbleds_6bits_tri_o
    );
    `COCOTB_CODE( pynq_top )
    logic \ja_miso_mut ;
    assign ja_miso = \ja_miso_mut ;
    logic[3:0] \leds_4bits_tri_o_mut ;
    assign leds_4bits_tri_o = \leds_4bits_tri_o_mut ;
    logic[5:0] \rgbleds_6bits_tri_o_mut ;
    assign rgbleds_6bits_tri_o = \rgbleds_6bits_tri_o_mut ;
    (* src = "src/fpga.spade:17,36" *)
    logic _e_7165;
    (* src = "src/fpga.spade:17,36" *)
    logic _e_7166_mut;
    (* src = "src/fpga.spade:17,36" *)
    logic _e_6534;
    (* src = "src/fpga.spade:17,36" *)
    logic _e_6534_mut;
    (* src = "src/fpga.spade:17,9" *)
    logic \core_clk ;
    (* src = "src/fpga.spade:17,9" *)
    logic \core_clk_out_mut ;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_7167;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_7168_mut;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6535;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6535_mut;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked ;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked_out_mut ;
    localparam[0:0] _e_6545 = 0;
    (* src = "src/fpga.spade:22,19" *)
    reg \locked_meta ;
    localparam[0:0] _e_6549 = 0;
    (* src = "src/fpga.spade:23,19" *)
    reg \locked_sync ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29216;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29215;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \rst ;
    localparam[15:0] _e_6557 = 0;
    localparam[3:0] _e_6563 = 1;
    localparam[3:0] _e_6565 = 0;
    (* src = "src/fpga.spade:26,70" *)
    logic[3:0] _e_6560;
    (* src = "src/fpga.spade:26,16" *)
    logic[36:0] \pads ;
    (* src = "src/fpga.spade:27,20" *)
    logic[3:0] _e_6570;
    localparam[3:0] _e_6572 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_29225;
    logic[3:0] _e_6569;
    localparam[3:0] _e_6573 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6568;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_6577;
    localparam[15:0] _e_6579 = 8;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_6576;
    (* src = "src/fpga.spade:28,28" *)
    logic[3:0] _e_6575;
    localparam[5:0] _e_6581 = 0;
    
    assign _e_7165 = _e_7166_mut;
    assign _e_6534 = {_e_7165};
    assign {_e_7166_mut} = _e_6534_mut;
    assign \core_clk  = _e_6534;
    assign _e_6534_mut = \core_clk_out_mut ;
    
    assign _e_7167 = _e_7168_mut;
    assign _e_6535 = {_e_7167};
    assign {_e_7168_mut} = _e_6535_mut;
    assign \locked  = _e_6535;
    assign _e_6535_mut = \locked_out_mut ;
    (* src = "src/fpga.spade:19,5" *)
    
    clk_wiz_core \clk_wiz_core_0 (.clk_in1(\clk ), .clk_out1(\core_clk_out_mut ), .locked(\locked_out_mut ));
    initial begin
        \locked_meta  = 'b0;
    end
    always @(posedge \core_clk ) begin
        \locked_meta  <= \locked ;
    end
    initial begin
        \locked_sync  = 'b0;
    end
    always @(posedge \core_clk ) begin
        \locked_sync  <= \locked_meta ;
    end
    assign _e_29216 = {\locked_sync };
    assign _e_29215 = ~_e_29216;
    assign \rst  = _e_29215;
    assign _e_6560 = \ja_mosi  ? _e_6563 : _e_6565;
    (* src = "src/fpga.spade:26,16" *)
    
    \ferisc::core::ferisc_core  \ferisc_core_0 (.clk_i(\core_clk ), .rst_i(\rst ), .in_vec_i(_e_6557), .host_sck_i(\ja_sck ), .host_csn_i(\ja_csn ), .host_din_i(_e_6560), .output__(\pads ));
    assign _e_6570 = \pads [4:1];
    assign \lhs  = _e_6570;
    assign \rhs  = _e_6572;
    assign _e_29225 = \lhs  & \rhs ;
    assign _e_6569 = _e_29225;
    assign _e_6568 = _e_6569 == _e_6573;
    assign \ja_miso_mut  = _e_6568;
    assign _e_6577 = \pads [36:21];
    assign _e_6576 = _e_6577 >> _e_6579;
    assign _e_6575 = _e_6576[3:0];
    assign \leds_4bits_tri_o_mut  = _e_6575;
    assign \rgbleds_6bits_tri_o_mut  = _e_6581;
    
endmodule


module \ferisc::ram::latch_ram[2648]  (
        input clk_i,
        input we_i,
        input[2:0] addr_i,
        input odd_next_i,
        input[31:0] data_i,
        output[255:0] output__
    );
    `COCOTB_CODE( ferisc::ram::latch_ram[2648] )
    logic \clk ;
    assign \clk  = clk_i;
    logic \we ;
    assign \we  = we_i;
    logic[2:0] \addr ;
    assign \addr  = addr_i;
    logic \odd_next ;
    assign \odd_next  = odd_next_i;
    logic[31:0] \data ;
    assign \data  = data_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_29234;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_29235_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_29233;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_29233_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] \q_mut ;
    (* src = "src/ram.spade:28,10" *)
    logic[255:0] _e_6593;
    
    assign _e_29234 = _e_29235_mut;
    assign _e_29233 = {_e_29234};
    assign {_e_29235_mut} = _e_29233_mut;
    assign _e_29233_mut[255:0] = \q_mut ;
    (* src = "src/ram.spade:27,13" *)
    
    ferisc_latch_ram#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_latch_ram_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .odd_next(\odd_next ), .data(\data ), .q(\q_mut ));
    assign _e_6593 = \q_mut ;
    assign output__ = _e_6593;
endmodule


module \ferisc::ram::read_port[2649]  (
        input[255:0] words_i,
        input[2:0] addr_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::ram::read_port[2649] )
    logic[255:0] \words ;
    assign \words  = words_i;
    logic[2:0] \addr ;
    assign \addr  = addr_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_29240;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_29241_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_29239;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_29239_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] \q_mut ;
    (* src = "src/ram.spade:46,10" *)
    logic[31:0] _e_6603;
    
    assign _e_29240 = _e_29241_mut;
    assign _e_29239 = {_e_29240};
    assign {_e_29241_mut} = _e_29239_mut;
    assign _e_29239_mut[31:0] = \q_mut ;
    (* src = "src/ram.spade:45,13" *)
    
    ferisc_read_port#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_read_port_0 (.words(\words ), .addr(\addr ), .q(\q_mut ));
    assign _e_6603 = \q_mut ;
    assign output__ = _e_6603;
endmodule


module \ferisc::ram::imem  (
        input clk_i,
        input we_i,
        input[7:0] addr_i,
        input[15:0] data_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::ram::imem )
    logic \clk ;
    assign \clk  = clk_i;
    logic \we ;
    assign \we  = we_i;
    logic[7:0] \addr ;
    assign \addr  = addr_i;
    logic[15:0] \data ;
    assign \data  = data_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_29246;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_29247_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_29245;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_29245_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] \q_mut ;
    (* src = "src/ram.spade:57,10" *)
    logic[15:0] _e_6615;
    
    assign _e_29246 = _e_29247_mut;
    assign _e_29245 = {_e_29246};
    assign {_e_29247_mut} = _e_29245_mut;
    assign _e_29245_mut[15:0] = \q_mut ;
    (* src = "src/ram.spade:56,13" *)
    
    ferisc_imem \ferisc_imem_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .data(\data ), .q(\q_mut ));
    assign _e_6615 = \q_mut ;
    assign output__ = _e_6615;
endmodule


module \std::array::impl#0::concat[2678]  (
        input self_i,
        input other_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2678] )
    logic \self ;
    assign \self  = self_i;
    logic \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/array.spade:156,39" *)
    logic[1:0] _e_110;
    logic[1:0] _e_109;
    assign _e_110 = {\other , \self };
    assign _e_109 = _e_110;
    assign output__ = _e_109;
endmodule


module \std::array::impl#0::concat[2670]  (
        input[1:0] self_i,
        input[1:0] other_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2670] )
    logic[1:0] \self ;
    assign \self  = self_i;
    logic[1:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/array.spade:156,39" *)
    logic[3:0] _e_110;
    logic[3:0] _e_109;
    assign _e_110 = {\other , \self };
    assign _e_109 = _e_110;
    assign output__ = _e_109;
endmodule


module \std::array::impl#0::concat[2660]  (
        input[3:0] self_i,
        input[3:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2660] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/array.spade:156,39" *)
    logic[7:0] _e_110;
    logic[7:0] _e_109;
    assign _e_110 = {\other , \self };
    assign _e_109 = _e_110;
    assign output__ = _e_109;
endmodule


module \std::array::impl#0::concat[2644]  (
        input[7:0] self_i,
        input[7:0] other_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2644] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/array.spade:156,39" *)
    logic[15:0] _e_110;
    logic[15:0] _e_109;
    assign _e_110 = {\other , \self };
    assign _e_109 = _e_110;
    assign output__ = _e_109;
endmodule


module \std::array::impl#0::concat[2641]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2641] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/array.spade:156,39" *)
    logic[31:0] _e_110;
    logic[31:0] _e_109;
    assign _e_110 = {\other , \self };
    assign _e_109 = _e_110;
    assign output__ = _e_109;
endmodule


module \std::array::impl#0::split_at[2676]  (
        input[1:0] self_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2676] )
    logic[1:0] \self ;
    assign \self  = self_i;
    logic[1:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[1:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[1];
    assign \l  = _e_282[0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2690]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2690] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[3:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[3:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[7:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[7:4];
    assign \l  = _e_282[3:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2696]  (
        input[9:0] self_i,
        output[9:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2696] )
    logic[9:0] \self ;
    assign \self  = self_i;
    logic[9:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[4:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[4:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[9:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[9:5];
    assign \l  = _e_282[4:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2668]  (
        input[3:0] self_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2668] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[1:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[1:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[3:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[3:2];
    assign \l  = _e_282[1:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2681]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2681] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[7:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[7:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[15:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[15:8];
    assign \l  = _e_282[7:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2688]  (
        input[19:0] self_i,
        output[19:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2688] )
    logic[19:0] \self ;
    assign \self  = self_i;
    logic[19:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[9:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[9:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[19:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[19:10];
    assign \l  = _e_282[9:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2658]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2658] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[3:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[3:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[7:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[7:4];
    assign \l  = _e_282[3:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2666]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2666] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[15:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[15:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[31:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[31:16];
    assign \l  = _e_282[15:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2679]  (
        input[39:0] self_i,
        output[39:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2679] )
    logic[39:0] \self ;
    assign \self  = self_i;
    logic[39:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[19:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[19:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[39:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[39:20];
    assign \l  = _e_282[19:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2642]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2642] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[7:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[7:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[15:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[15:8];
    assign \l  = _e_282[7:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2652]  (
        input[63:0] self_i,
        output[63:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2652] )
    logic[63:0] \self ;
    assign \self  = self_i;
    logic[63:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[31:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[31:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[63:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[63:32];
    assign \l  = _e_282[31:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2664]  (
        input[79:0] self_i,
        output[79:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2664] )
    logic[79:0] \self ;
    assign \self  = self_i;
    logic[79:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[39:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[39:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[79:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[79:40];
    assign \l  = _e_282[39:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2640]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2640] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[15:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[15:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[31:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[31:16];
    assign \l  = _e_282[15:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::array::impl#0::split_at[2650]  (
        input[159:0] self_i,
        output[159:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2650] )
    logic[159:0] \self ;
    assign \self  = self_i;
    logic[159:0] _e_282;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[79:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:331,13" *)
    logic[79:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:332,9" *)
    logic[159:0] _e_287;
    assign _e_282 = \self ;
    assign \r  = _e_282[159:80];
    assign \l  = _e_282[79:0];
    assign _e_287 = {\l , \r };
    assign output__ = _e_287;
endmodule


module \std::conv::impl#9::as_uint[2577]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2577] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_860;
    assign _e_860 = \self ;
    assign output__ = _e_860;
endmodule


module \std::conv::impl#9::as_uint[2570]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2570] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] _e_860;
    assign _e_860 = \self ;
    assign output__ = _e_860;
endmodule


module \std::conv::impl#10::as_clock  (
        input self_i,
        output output__
    );
    `COCOTB_CODE( std::conv::impl#10::as_clock )
    logic \self ;
    assign \self  = self_i;
    logic _e_870;
    assign _e_870 = \self ;
    assign output__ = _e_870;
endmodule


module \std::conv::impl#10::as_uint  (
        input self_i,
        output output__
    );
    `COCOTB_CODE( std::conv::impl#10::as_uint )
    logic \self ;
    assign \self  = self_i;
    logic _e_874;
    assign _e_874 = \self ;
    assign output__ = _e_874;
endmodule


module \std::conv::impl#11::as_bool  (
        input self_i,
        output output__
    );
    `COCOTB_CODE( std::conv::impl#11::as_bool )
    logic \self ;
    assign \self  = self_i;
    logic _e_885;
    assign _e_885 = \self ;
    assign output__ = _e_885;
endmodule


module \std::conv::impl#12::as_bool  (
        input self_i,
        output output__
    );
    `COCOTB_CODE( std::conv::impl#12::as_bool )
    logic \self ;
    assign \self  = self_i;
    logic _e_893;
    assign _e_893 = \self ;
    assign output__ = _e_893;
endmodule


module \std::conv::impl#14::as_bits[2580]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2580] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_915;
    assign _e_915 = \self ;
    assign output__ = _e_915;
endmodule


module \std::conv::impl#14::as_bits[2578]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2578] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] _e_915;
    assign _e_915 = \self ;
    assign output__ = _e_915;
endmodule


module \std::default::impl#17::default  (
        output output__
    );
    `COCOTB_CODE( std::default::impl#17::default )
    localparam[0:0] _e_969 = 0;
    assign output__ = _e_969;
endmodule


module \std::default::impl#18::default  (
        
    );
    `COCOTB_CODE( std::default::impl#18::default )
    
endmodule


module \std::num::impl#32::concat[2566]  (
        input[2:0] self_i,
        input[3:0] other_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2566] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[3:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[6:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2602]  (
        input[2:0] self_i,
        input[4:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2602] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[4:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2567]  (
        input self_i,
        input[6:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2567] )
    logic \self ;
    assign \self  = self_i;
    logic[6:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2563]  (
        input[4:0] self_i,
        input[7:0] other_i,
        output[12:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2563] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[7:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[12:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2572]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2572] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[31:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::option::impl#40::unwrap_or[2619]  (
        input[1:0] self_i,
        input default_i,
        output output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2619] )
    logic[1:0] \self ;
    assign \self  = self_i;
    logic \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic \val ;
    logic _e_7246;
    localparam[0:0] _e_7247 = 1;
    logic _e_7248;
    logic _e_7250;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic _e_1567;
    assign \val  = \self [0:0];
    assign _e_7246 = \self [1] == 1'd1;
    assign _e_7248 = _e_7246 && _e_7247;
    assign _e_7250 = \self [1] == 1'd0;
    always_comb begin
        priority casez ({_e_7248, _e_7250})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 1'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#40::unwrap_or[2600]  (
        input[7:0] self_i,
        input[6:0] default_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2600] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[6:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[6:0] \val ;
    logic _e_7214;
    localparam[0:0] _e_7215 = 1;
    logic _e_7216;
    logic _e_7218;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[6:0] _e_1567;
    assign \val  = \self [6:0];
    assign _e_7214 = \self [7] == 1'd1;
    assign _e_7216 = _e_7214 && _e_7215;
    assign _e_7218 = \self [7] == 1'd0;
    always_comb begin
        priority casez ({_e_7216, _e_7218})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 7'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#40::unwrap_or[2647]  (
        input[32:0] self_i,
        input[31:0] default_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2647] )
    logic[32:0] \self ;
    assign \self  = self_i;
    logic[31:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[31:0] \val ;
    logic _e_7260;
    localparam[0:0] _e_7261 = 1;
    logic _e_7262;
    logic _e_7264;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[31:0] _e_1567;
    assign \val  = \self [31:0];
    assign _e_7260 = \self [32] == 1'd1;
    assign _e_7262 = _e_7260 && _e_7261;
    assign _e_7264 = \self [32] == 1'd0;
    always_comb begin
        priority casez ({_e_7262, _e_7264})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 32'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#42::eq[2590]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output output__
    );
    `COCOTB_CODE( std::option::impl#42::eq[2590] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/stdlib/option.spade:259,15" *)
    logic[15:0] _e_1737;
    (* src = "<compiler dir>/stdlib/option.spade:260,13" *)
    logic[7:0] _e_1722;
    (* src = "<compiler dir>/stdlib/option.spade:260,14" *)
    logic[6:0] \lhs ;
    (* src = "<compiler dir>/stdlib/option.spade:260,13" *)
    logic[7:0] _e_1724;
    (* src = "<compiler dir>/stdlib/option.spade:260,25" *)
    logic[6:0] rhs_n1;
    logic _e_7171;
    localparam[0:0] _e_7172 = 1;
    logic _e_7173;
    logic _e_7175;
    localparam[0:0] _e_7176 = 1;
    logic _e_7177;
    logic _e_7178;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_1726;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1730;
    (* src = "<compiler dir>/stdlib/option.spade:261,14" *)
    logic[6:0] \_ ;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1731;
    logic _e_7181;
    localparam[0:0] _e_7182 = 1;
    logic _e_7183;
    logic _e_7185;
    logic _e_7186;
    localparam[0:0] _e_1733 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1734;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1736;
    (* src = "<compiler dir>/stdlib/option.spade:262,20" *)
    logic[6:0] __n1;
    logic _e_7189;
    logic _e_7191;
    localparam[0:0] _e_7192 = 1;
    logic _e_7193;
    logic _e_7194;
    localparam[0:0] _e_1738 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1739;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1740;
    logic _e_7197;
    logic _e_7199;
    logic _e_7200;
    localparam[0:0] _e_1742 = 1;
    (* src = "<compiler dir>/stdlib/option.spade:259,9" *)
    logic _e_1717;
    assign _e_1737 = {\self , \rhs };
    assign _e_1722 = _e_1737[15:8];
    assign \lhs  = _e_1722[6:0];
    assign _e_1724 = _e_1737[7:0];
    assign rhs_n1 = _e_1724[6:0];
    assign _e_7171 = _e_1722[7] == 1'd1;
    assign _e_7173 = _e_7171 && _e_7172;
    assign _e_7175 = _e_1724[7] == 1'd1;
    assign _e_7177 = _e_7175 && _e_7176;
    assign _e_7178 = _e_7173 && _e_7177;
    assign _e_1726 = \lhs  == rhs_n1;
    assign _e_1730 = _e_1737[15:8];
    assign \_  = _e_1730[6:0];
    assign _e_1731 = _e_1737[7:0];
    assign _e_7181 = _e_1730[7] == 1'd1;
    assign _e_7183 = _e_7181 && _e_7182;
    assign _e_7185 = _e_1731[7] == 1'd0;
    assign _e_7186 = _e_7183 && _e_7185;
    assign _e_1734 = _e_1737[15:8];
    assign _e_1736 = _e_1737[7:0];
    assign __n1 = _e_1736[6:0];
    assign _e_7189 = _e_1734[7] == 1'd0;
    assign _e_7191 = _e_1736[7] == 1'd1;
    assign _e_7193 = _e_7191 && _e_7192;
    assign _e_7194 = _e_7189 && _e_7193;
    assign _e_1739 = _e_1737[15:8];
    assign _e_1740 = _e_1737[7:0];
    assign _e_7197 = _e_1739[7] == 1'd0;
    assign _e_7199 = _e_1740[7] == 1'd0;
    assign _e_7200 = _e_7197 && _e_7199;
    always_comb begin
        priority casez ({_e_7178, _e_7186, _e_7194, _e_7200})
            4'b1???: _e_1717 = _e_1726;
            4'b01??: _e_1717 = _e_1733;
            4'b001?: _e_1717 = _e_1738;
            4'b0001: _e_1717 = _e_1742;
            4'b?: _e_1717 = 1'dx;
        endcase
    end
    assign output__ = _e_1717;
endmodule


module \ferisc::bits::impl#44::call[2702]  (
        input[4:0] self_i,
        input[4:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#44::call[2702] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[4:0] \args ;
    assign \args  = args_i;
    (* src = "<str>:1,1" *)
    logic[4:0] \i ;
    (* src = "src/bits.spade:12,21" *)
    logic[4:0] \field ;
    localparam[4:0] _e_1907 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29252;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_1908;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29258;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29259;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29257;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29256;
    assign \i  = \args [4:0];
    assign \field  = \self [4:0];
    assign _e_29252 = \field  == _e_1907;
    assign _e_1908 = \i  < \field ;
    assign _e_29258 = {_e_29252};
    assign _e_29259 = {_e_1908};
    assign _e_29257 = _e_29258 | _e_29259;
    assign _e_29256 = _e_29257;
    assign output__ = _e_29256;
endmodule


module \ferisc::bits::impl#45::call[2698]  (
        input[8:0] self_i,
        input[3:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#45::call[2698] )
    logic[8:0] \self ;
    assign \self  = self_i;
    logic[3:0] \args ;
    assign \args  = args_i;
    (* src = "<str>:1,1" *)
    logic[3:0] \i ;
    (* src = "src/bits.spade:64,19" *)
    logic[3:0] \base ;
    (* src = "src/bits.spade:64,34" *)
    logic[4:0] \count ;
    (* src = "src/bits.spade:66,34" *)
    logic[3:0] _e_2133;
    logic[4:0] _e_2132;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_2131;
    assign \i  = \args [3:0];
    assign \base  = \self [8:5];
    assign \count  = \self [4:0];
    (* src = "src/bits.spade:66,34" *)
    
    \core::ops::impl#81::wrapping_sub[2645]  \wrapping_sub_0 (.self_i(\i ), .rhs_i(\base ), .output__(_e_2133));
    assign _e_2132 = {1'b0, _e_2133};
    assign _e_2131 = _e_2132 < \count ;
    assign output__ = _e_2131;
endmodule


module \core::ops::impl#79::wrapping_add[2646]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2646] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[4:0] _e_6757;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[3:0] _e_6762;
    logic[3:0] _e_6761;
    assign _e_6757 = \self  + \rhs ;
    assign \bits  = _e_6757;
    assign _e_6762 = \bits [3-:4];
    assign _e_6761 = _e_6762;
    assign output__ = _e_6761;
endmodule


module \core::ops::impl#79::wrapping_add[2594]  (
        input[6:0] self_i,
        input[6:0] rhs_i,
        output[6:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2594] )
    logic[6:0] \self ;
    assign \self  = self_i;
    logic[6:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[7:0] _e_6757;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[6:0] _e_6762;
    logic[6:0] _e_6761;
    assign _e_6757 = \self  + \rhs ;
    assign \bits  = _e_6757;
    assign _e_6762 = \bits [6-:7];
    assign _e_6761 = _e_6762;
    assign output__ = _e_6761;
endmodule


module \core::ops::impl#79::wrapping_add[2615]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output[7:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2615] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[8:0] _e_6757;
    logic[8:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[7:0] _e_6762;
    logic[7:0] _e_6761;
    assign _e_6757 = \self  + \rhs ;
    assign \bits  = _e_6757;
    assign _e_6762 = \bits [7-:8];
    assign _e_6761 = _e_6762;
    assign output__ = _e_6761;
endmodule


module \core::ops::impl#79::wrapping_add[2591]  (
        input[31:0] self_i,
        input[31:0] rhs_i,
        output[31:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2591] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[32:0] _e_6757;
    logic[32:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[31:0] _e_6762;
    logic[31:0] _e_6761;
    assign _e_6757 = \self  + \rhs ;
    assign \bits  = _e_6757;
    assign _e_6762 = \bits [31-:32];
    assign _e_6761 = _e_6762;
    assign output__ = _e_6761;
endmodule


module \core::ops::impl#81::wrapping_sub[2621]  (
        input[2:0] self_i,
        input[2:0] rhs_i,
        output[2:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2621] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[2:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[3:0] _e_6779;
    logic[3:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[2:0] _e_6784;
    logic[2:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [2-:3];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule


module \core::ops::impl#81::wrapping_sub[2645]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2645] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[4:0] _e_6779;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[3:0] _e_6784;
    logic[3:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [3-:4];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule


module \core::ops::impl#81::wrapping_sub[2613]  (
        input[4:0] self_i,
        input[4:0] rhs_i,
        output[4:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2613] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[4:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[5:0] _e_6779;
    logic[5:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[4:0] _e_6784;
    logic[4:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [4-:5];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule


module \core::ops::impl#81::wrapping_sub[2614]  (
        input[5:0] self_i,
        input[5:0] rhs_i,
        output[5:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2614] )
    logic[5:0] \self ;
    assign \self  = self_i;
    logic[5:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[6:0] _e_6779;
    logic[6:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[5:0] _e_6784;
    logic[5:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [5-:6];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule


module \core::ops::impl#81::wrapping_sub[2609]  (
        input[16:0] self_i,
        input[16:0] rhs_i,
        output[16:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2609] )
    logic[16:0] \self ;
    assign \self  = self_i;
    logic[16:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[17:0] _e_6779;
    logic[17:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[16:0] _e_6784;
    logic[16:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [16-:17];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule


module \core::ops::impl#81::wrapping_sub[2611]  (
        input[31:0] self_i,
        input[31:0] rhs_i,
        output[31:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2611] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[32:0] _e_6779;
    logic[32:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[31:0] _e_6784;
    logic[31:0] _e_6783;
    assign _e_6779 = \self  - \rhs ;
    assign \bits  = _e_6779;
    assign _e_6784 = \bits [31-:32];
    assign _e_6783 = _e_6784;
    assign output__ = _e_6783;
endmodule

`default_nettype none