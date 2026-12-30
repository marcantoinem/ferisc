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


module \std::cdc::sync2[2185]  (
        input clk_i,
        input input_i,
        output output__
    );
    `COCOTB_CODE( std::cdc::sync2[2185] )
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
    
    \std::cdc::sync2[2185]  \sync2_0 (.clk_i(\clk ), .input_i(\input ), .output__(_e_542));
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
    logic _e_8704;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8703;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1068;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8712;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8713;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8711;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1066;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8704 = {\old_value };
    assign _e_8703 = ~_e_8704;
    assign _e_1068 = _e_8703;
    assign _e_8712 = {\value };
    assign _e_8713 = {_e_1068};
    assign _e_8711 = _e_8712 & _e_8713;
    assign _e_1066 = _e_8711;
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
    logic _e_8722;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8721;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1075;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8730;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8731;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8729;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8728;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8722 = {\value };
    assign _e_8721 = ~_e_8722;
    assign _e_1075 = _e_8721;
    assign _e_8730 = {_e_1075};
    assign _e_8731 = {\old_value };
    assign _e_8729 = _e_8730 & _e_8731;
    assign _e_8728 = _e_8729;
    assign output__ = _e_8728;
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
    logic _e_8740;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8739;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8738;
    (* src = "src/main.spade:24,14" *)
    reg \rst ;
    localparam[7:0] _e_1772 = 3;
    (* src = "src/main.spade:26,37" *)
    logic[7:0] _e_1770;
    (* src = "src/main.spade:26,31" *)
    logic[4:0] \general_in ;
    (* src = "src/main.spade:29,39" *)
    logic[12:0] _e_1777;
    logic[15:0] _e_1776;
    (* src = "src/main.spade:29,14" *)
    reg[15:0] \in_meta ;
    (* src = "src/main.spade:30,14" *)
    reg[15:0] \in_vec ;
    localparam[7:0] _e_1786 = 1;
    logic[7:0] \lhs ;
    logic[7:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_8749;
    logic[7:0] _e_1784;
    localparam[7:0] _e_1787 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sck ;
    localparam[7:0] _e_1792 = 2;
    logic[7:0] lhs_n1;
    logic[7:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_8759;
    logic[7:0] _e_1790;
    localparam[7:0] _e_1793 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \csn ;
    localparam[7:0] _e_1798 = 2;
    (* src = "src/main.spade:34,35" *)
    logic[7:0] _e_1796;
    (* src = "src/main.spade:34,29" *)
    logic[3:0] \host_din ;
    (* src = "src/main.spade:36,16" *)
    logic[36:0] \pads ;
    (* src = "src/main.spade:38,34" *)
    logic[15:0] _e_1810;
    localparam[15:0] _e_1812 = 8;
    (* src = "src/main.spade:38,34" *)
    logic[15:0] _e_1809;
    (* src = "src/main.spade:38,28" *)
    logic[6:0] \gpio_hi ;
    (* src = "src/main.spade:40,28" *)
    logic[3:0] \gpio_lo ;
    (* src = "src/main.spade:41,36" *)
    logic[3:0] _e_1819;
    localparam[3:0] _e_1821 = 1;
    (* src = "src/main.spade:41,36" *)
    logic[3:0] _e_1818;
    (* src = "src/main.spade:41,30" *)
    logic[2:0] \lanes_out ;
    (* src = "src/main.spade:42,30" *)
    logic _e_1824;
    (* src = "src/main.spade:42,42" *)
    logic[6:0] _e_1827;
    (* src = "src/main.spade:42,27" *)
    logic[6:0] \uo_low ;
    (* src = "src/main.spade:43,31" *)
    logic[3:0] _e_1834;
    (* src = "src/main.spade:43,25" *)
    logic \miso ;
    (* src = "src/main.spade:44,18" *)
    logic[7:0] _e_1838;
    (* src = "src/main.spade:45,25" *)
    logic[15:0] _e_1843;
    (* src = "src/main.spade:45,19" *)
    logic[7:0] _e_1842;
    (* src = "src/main.spade:46,24" *)
    logic[15:0] _e_1847;
    (* src = "src/main.spade:46,18" *)
    logic[7:0] _e_1846;
    logic \_unused ;
    assign _e_8740 = {\rst_n };
    assign _e_8739 = ~_e_8740;
    assign _e_8738 = _e_8739;
    initial begin
        \rst  = 'b1;
    end
    always @(posedge \clk ) begin
        \rst  <= _e_8738;
    end
    assign _e_1770 = \ui_in  >> _e_1772;
    assign \general_in  = _e_1770[4:0];
    (* src = "src/main.spade:29,39" *)
    
    \std::num::impl#32::concat[2186]  \concat_0 (.self_i(\general_in ), .other_i(\uio_in ), .output__(_e_1777));
    assign _e_1776 = {3'b0, _e_1777};
    always @(posedge \clk ) begin
        \in_meta  <= _e_1776;
    end
    always @(posedge \clk ) begin
        \in_vec  <= \in_meta ;
    end
    assign \lhs  = \ui_in ;
    assign \rhs  = _e_1786;
    assign _e_8749 = \lhs  & \rhs ;
    assign _e_1784 = _e_8749;
    assign \sck  = _e_1784 == _e_1787;
    assign lhs_n1 = \ui_in ;
    assign rhs_n1 = _e_1792;
    assign _e_8759 = lhs_n1 & rhs_n1;
    assign _e_1790 = _e_8759;
    assign \csn  = _e_1790 == _e_1793;
    assign _e_1796 = \ui_in  >> _e_1798;
    assign \host_din  = _e_1796[3:0];
    (* src = "src/main.spade:36,16" *)
    
    \ferisc::core::ferisc_core  \ferisc_core_0 (.clk_i(\clk ), .rst_i(\rst ), .in_vec_i(\in_vec ), .host_sck_i(\sck ), .host_csn_i(\csn ), .host_din_i(\host_din ), .output__(\pads ));
    assign _e_1810 = \pads [36:21];
    assign _e_1809 = _e_1810 >> _e_1812;
    assign \gpio_hi  = _e_1809[6:0];
    assign \gpio_lo  = \gpio_hi [3:0];
    assign _e_1819 = \pads [4:1];
    assign _e_1818 = _e_1819 >> _e_1821;
    assign \lanes_out  = _e_1818[2:0];
    assign _e_1824 = \pads [0];
    (* src = "src/main.spade:42,42" *)
    
    \std::num::impl#32::concat[2189]  \concat_1 (.self_i(\lanes_out ), .other_i(\gpio_lo ), .output__(_e_1827));
    assign \uo_low  = _e_1824 ? _e_1827 : \gpio_hi ;
    assign _e_1834 = \pads [4:1];
    assign \miso  = _e_1834[0:0];
    (* src = "src/main.spade:44,18" *)
    
    \std::num::impl#32::concat[2190]  \concat_2 (.self_i(\miso ), .other_i(\uo_low ), .output__(_e_1838));
    assign \uo_out_mut  = _e_1838;
    assign _e_1843 = \pads [36:21];
    assign _e_1842 = _e_1843[7:0];
    assign \uio_out_mut  = _e_1842;
    assign _e_1847 = \pads [20:5];
    assign _e_1846 = _e_1847[7:0];
    assign \uio_oe_mut  = _e_1846;
    
    assign \_unused  = \ena ;
endmodule


module \ferisc::host::is_fifo_addr  (
        input[6:0] addr_i,
        output output__
    );
    `COCOTB_CODE( ferisc::host::is_fifo_addr )
    logic[6:0] \addr ;
    assign \addr  = addr_i;
    localparam[6:0] _e_1855 = 40;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_1853;
    localparam[6:0] _e_1858 = 48;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_8768;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8772;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8773;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8771;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1852;
    assign _e_1853 = \addr  >= _e_1855;
    assign _e_8768 = \addr  < _e_1858;
    assign _e_8772 = {_e_1853};
    assign _e_8773 = {_e_8768};
    assign _e_8771 = _e_8772 & _e_8773;
    assign _e_1852 = _e_8771;
    assign output__ = _e_1852;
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
    localparam[0:0] _e_1863 = 0;
    (* src = "src/host.spade:48,14" *)
    reg \meta ;
    localparam[0:0] _e_1868 = 0;
    (* src = "src/host.spade:49,14" *)
    reg \level ;
    localparam[0:0] _e_1873 = 0;
    (* src = "src/host.spade:50,14" *)
    reg \seen ;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_1875;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \meta  <= _e_1863;
        end
        else begin
            \meta  <= \toggle ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \level  <= _e_1868;
        end
        else begin
            \level  <= \meta ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \seen  <= _e_1873;
        end
        else begin
            \seen  <= \level ;
        end
    end
    assign _e_1875 = \level  != \seen ;
    assign output__ = _e_1875;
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
    logic[3:0] _e_8784;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8785_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8783;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8783_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] \dout_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8790;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8791_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8789;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8789_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \cmd_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8796;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8797_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8795;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8795_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \wr_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8802;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8803_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8801;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8801_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \take_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8808;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8809_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8807;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8807_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] \cmd_w_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8814;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8815_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8813;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8813_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] \wr_data_w_mut ;
    (* src = "src/host.spade:90,29" *)
    logic[7:0] \cmd ;
    (* src = "src/host.spade:91,34" *)
    logic[31:0] \wr_data ;
    (* src = "src/host.spade:92,29" *)
    logic[6:0] \cmd_addr ;
    localparam[7:0] _e_1917 = 7;
    (* src = "src/host.spade:93,21" *)
    logic[7:0] _e_1915;
    localparam[7:0] _e_1918 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \cmd_write ;
    (* src = "src/host.spade:95,54" *)
    logic _e_1923;
    (* src = "src/host.spade:95,21" *)
    logic \commanded ;
    (* src = "src/host.spade:96,52" *)
    logic _e_1929;
    (* src = "src/host.spade:96,19" *)
    logic \written ;
    (* src = "src/host.spade:97,50" *)
    logic _e_1935;
    (* src = "src/host.spade:97,17" *)
    logic \taken ;
    (* src = "src/host.spade:100,24" *)
    logic _e_1939;
    localparam[6:0] _e_1946 = 1;
    (* src = "src/host.spade:100,59" *)
    logic[6:0] _e_1944;
    (* src = "src/host.spade:100,21" *)
    logic[6:0] \next_addr ;
    localparam[6:0] _e_1951 = 0;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_8822;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_8823;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_8821;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_1957;
    (* src = "src/host.spade:102,40" *)
    logic[6:0] _e_1956;
    (* src = "src/host.spade:102,9" *)
    logic[6:0] _e_1952;
    (* src = "src/host.spade:101,14" *)
    reg[6:0] \addr ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8832;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8831;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1966;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8840;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8841;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8839;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \read_first ;
    localparam[0:0] _e_1972 = 0;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_8850;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_8851;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_8849;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_1973;
    (* src = "src/host.spade:107,14" *)
    reg \load ;
    localparam[31:0] _e_1979 = 32'd0;
    (* src = "src/host.spade:108,51" *)
    logic[31:0] _e_1980;
    (* src = "src/host.spade:108,14" *)
    reg[31:0] \rd_hold ;
    (* src = "src/host.spade:112,34" *)
    logic[38:0] _e_1992;
    (* src = "src/host.spade:112,29" *)
    logic[39:0] _e_1991;
    (* src = "src/host.spade:112,60" *)
    logic[39:0] _e_1996;
    (* src = "src/host.spade:112,16" *)
    logic[39:0] _e_1988;
    (* src = "src/host.spade:114,13" *)
    logic[7:0] _e_2000;
    (* src = "src/host.spade:116,13" *)
    logic[7:0] _e_2005;
    (* src = "src/host.spade:118,13" *)
    logic[7:0] _e_2008;
    (* src = "src/host.spade:115,16" *)
    logic[7:0] _e_2002;
    (* src = "src/host.spade:113,19" *)
    logic[7:0] _e_1997;
    (* src = "src/host.spade:121,31" *)
    logic[7:0] _e_2013;
    (* src = "src/host.spade:121,51" *)
    logic[7:0] _e_2016;
    (* src = "src/host.spade:121,20" *)
    logic[7:0] _e_2010;
    (* src = "src/host.spade:122,20" *)
    logic[3:0] _e_2017;
    (* src = "src/host.spade:110,5" *)
    logic[67:0] _e_1986;
    
    assign _e_8784 = _e_8785_mut;
    assign _e_8783 = {_e_8784};
    assign {_e_8785_mut} = _e_8783_mut;
    assign _e_8783_mut[3:0] = \dout_mut ;
    
    assign _e_8790 = _e_8791_mut;
    assign _e_8789 = {_e_8790};
    assign {_e_8791_mut} = _e_8789_mut;
    assign _e_8789_mut = \cmd_t_mut ;
    
    assign _e_8796 = _e_8797_mut;
    assign _e_8795 = {_e_8796};
    assign {_e_8797_mut} = _e_8795_mut;
    assign _e_8795_mut = \wr_t_mut ;
    
    assign _e_8802 = _e_8803_mut;
    assign _e_8801 = {_e_8802};
    assign {_e_8803_mut} = _e_8801_mut;
    assign _e_8801_mut = \take_t_mut ;
    
    assign _e_8808 = _e_8809_mut;
    assign _e_8807 = {_e_8808};
    assign {_e_8809_mut} = _e_8807_mut;
    assign _e_8807_mut[7:0] = \cmd_w_mut ;
    
    assign _e_8814 = _e_8815_mut;
    assign _e_8813 = {_e_8814};
    assign {_e_8815_mut} = _e_8813_mut;
    assign _e_8813_mut[31:0] = \wr_data_w_mut ;
    (* src = "src/host.spade:87,13" *)
    
    ferisc_spi_front \ferisc_spi_front_0 (.sck(\sck ), .csn(\csn ), .rst(\rst ), .din(\din ), .quad(\quad ), .rd_data(\rd_hold ), .dout(\dout_mut ), .cmd_t(\cmd_t_mut ), .wr_t(\wr_t_mut ), .take_t(\take_t_mut ), .cmd(\cmd_w_mut ), .wr_data(\wr_data_w_mut ));
    assign \cmd  = \cmd_w_mut ;
    assign \wr_data  = \wr_data_w_mut ;
    assign \cmd_addr  = \cmd [6:0];
    assign _e_1915 = \cmd  >> _e_1917;
    assign \cmd_write  = _e_1915 == _e_1918;
    assign _e_1923 = \cmd_t_mut ;
    (* src = "src/host.spade:95,21" *)
    
    \ferisc::host::toggle_event  \toggle_event_0 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_1923), .output__(\commanded ));
    assign _e_1929 = \wr_t_mut ;
    (* src = "src/host.spade:96,19" *)
    
    \ferisc::host::toggle_event  \toggle_event_1 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_1929), .output__(\written ));
    assign _e_1935 = \take_t_mut ;
    (* src = "src/host.spade:97,17" *)
    
    \ferisc::host::toggle_event  \toggle_event_2 (.clk_i(\clk ), .rst_i(\rst ), .toggle_i(_e_1935), .output__(\taken ));
    (* src = "src/host.spade:100,24" *)
    
    \ferisc::host::is_fifo_addr  \is_fifo_addr_0 (.addr_i(\addr ), .output__(_e_1939));
    (* src = "src/host.spade:100,59" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_0 (.self_i(\addr ), .rhs_i(_e_1946), .output__(_e_1944));
    assign \next_addr  = _e_1939 ? \addr  : _e_1944;
    assign _e_8822 = {\written };
    assign _e_8823 = {\taken };
    assign _e_8821 = _e_8822 | _e_8823;
    assign _e_1957 = _e_8821;
    assign _e_1956 = _e_1957 ? \next_addr  : \addr ;
    assign _e_1952 = \commanded  ? \cmd_addr  : _e_1956;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \addr  <= _e_1951;
        end
        else begin
            \addr  <= _e_1952;
        end
    end
    assign _e_8832 = {\cmd_write };
    assign _e_8831 = ~_e_8832;
    assign _e_1966 = _e_8831;
    assign _e_8840 = {\commanded };
    assign _e_8841 = {_e_1966};
    assign _e_8839 = _e_8840 & _e_8841;
    assign \read_first  = _e_8839;
    assign _e_8850 = {\read_first };
    assign _e_8851 = {\taken };
    assign _e_8849 = _e_8850 | _e_8851;
    assign _e_1973 = _e_8849;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \load  <= _e_1972;
        end
        else begin
            \load  <= _e_1973;
        end
    end
    assign _e_1980 = \load  ? \rd_data  : \rd_hold ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \rd_hold  <= _e_1979;
        end
        else begin
            \rd_hold  <= _e_1980;
        end
    end
    assign _e_1992 = {\addr , \wr_data };
    assign _e_1991 = {1'd1, _e_1992};
    assign _e_1996 = {1'd0, 39'bX};
    assign _e_1988 = \written  ? _e_1991 : _e_1996;
    assign _e_2000 = {1'd1, \cmd_addr };
    assign _e_2005 = {1'd1, \next_addr };
    assign _e_2008 = {1'd0, 7'bX};
    assign _e_2002 = \taken  ? _e_2005 : _e_2008;
    assign _e_1997 = \read_first  ? _e_2000 : _e_2002;
    assign _e_2013 = {1'd1, \addr };
    assign _e_2016 = {1'd0, 7'bX};
    assign _e_2010 = \taken  ? _e_2013 : _e_2016;
    assign _e_2017 = \dout_mut ;
    assign _e_1986 = {\addr , _e_1988, _e_1997, \load , _e_2010, _e_2017};
    assign output__ = _e_1986;
endmodule


module \ferisc::fifo::fifo_held[2256]  (
        input clk_i,
        input rst_i,
        input[3:0] depth_i,
        input flush_i,
        input[32:0] push_i,
        input pop_i,
        output[33:0] output__
    );
    `COCOTB_CODE( ferisc::fifo::fifo_held[2256] )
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
    (* src = "src/fifo.spade:30,17" *)
    logic[3:0] \count ;
    localparam[3:0] _e_2026 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \empty ;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \full ;
    (* src = "src/fifo.spade:35,9" *)
    logic[31:0] \_ ;
    logic _e_6802;
    localparam[0:0] _e_6803 = 1;
    logic _e_6804;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8864;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8863;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2036;
    logic _e_6806;
    localparam[0:0] _e_2039 = 0;
    (* src = "src/fifo.spade:34,19" *)
    logic \do_push ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8872;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8871;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2043;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8880;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8881;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8879;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \do_pop ;
    (* src = "src/fifo.spade:40,29" *)
    logic[2:0] \wr_addr ;
    (* src = "src/fifo.spade:41,29" *)
    logic[2:0] \rd_addr ;
    localparam[3:0] _e_2055 = 0;
    localparam[3:0] _e_2061 = 1;
    (* src = "src/fifo.spade:45,54" *)
    logic[3:0] _e_2059;
    (* src = "src/fifo.spade:45,41" *)
    logic[3:0] _e_2056;
    (* src = "src/fifo.spade:45,19" *)
    logic[3:0] \wr_next ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8890;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8889;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8888;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8898;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8899;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8897;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2067;
    localparam[3:0] _e_2075 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_8909;
    logic[3:0] _e_2073;
    localparam[3:0] _e_2076 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_8914;
    localparam[31:0] _e_2079 = 32'd0;
    (* src = "src/fifo.spade:47,66" *)
    logic[31:0] _e_2077;
    (* src = "src/fifo.spade:46,30" *)
    logic[255:0] \mem ;
    (* src = "src/fifo.spade:50,16" *)
    logic[31:0] \head ;
    localparam[3:0] _e_2088 = 0;
    (* src = "src/fifo.spade:52,14" *)
    reg[3:0] \wr_ptr ;
    localparam[3:0] _e_2093 = 0;
    localparam[3:0] _e_2097 = 0;
    localparam[3:0] _e_2103 = 1;
    (* src = "src/fifo.spade:54,43" *)
    logic[3:0] _e_2101;
    (* src = "src/fifo.spade:54,31" *)
    logic[3:0] _e_2098;
    (* src = "src/fifo.spade:54,9" *)
    logic[3:0] _e_2094;
    (* src = "src/fifo.spade:53,14" *)
    reg[3:0] \rd_ptr ;
    (* src = "src/fifo.spade:56,5" *)
    logic[33:0] _e_2106;
    (* src = "src/fifo.spade:30,17" *)
    
    \core::ops::impl#81::wrapping_sub[2264]  \wrapping_sub_0 (.self_i(\wr_ptr ), .rhs_i(\rd_ptr ), .output__(\count ));
    assign \empty  = \count  == _e_2026;
    assign \full  = \count  == \depth ;
    assign \_  = \push [31:0];
    assign _e_6802 = \push [32] == 1'd1;
    assign _e_6804 = _e_6802 && _e_6803;
    assign _e_8864 = {\full };
    assign _e_8863 = ~_e_8864;
    assign _e_2036 = _e_8863;
    assign _e_6806 = \push [32] == 1'd0;
    always_comb begin
        priority casez ({_e_6804, _e_6806})
            2'b1?: \do_push  = _e_2036;
            2'b01: \do_push  = _e_2039;
            2'b?: \do_push  = 1'dx;
        endcase
    end
    assign _e_8872 = {\empty };
    assign _e_8871 = ~_e_8872;
    assign _e_2043 = _e_8871;
    assign _e_8880 = {\pop };
    assign _e_8881 = {_e_2043};
    assign _e_8879 = _e_8880 & _e_8881;
    assign \do_pop  = _e_8879;
    assign \wr_addr  = \wr_ptr [2:0];
    assign \rd_addr  = \rd_ptr [2:0];
    (* src = "src/fifo.spade:45,54" *)
    
    \core::ops::impl#79::wrapping_add[2265]  \wrapping_add_0 (.self_i(\wr_ptr ), .rhs_i(_e_2061), .output__(_e_2059));
    assign _e_2056 = \do_push  ? _e_2059 : \wr_ptr ;
    assign \wr_next  = \flush  ? _e_2055 : _e_2056;
    assign _e_8890 = {\flush };
    assign _e_8889 = ~_e_8890;
    assign _e_8888 = _e_8889;
    assign _e_8898 = {\do_push };
    assign _e_8899 = {_e_8888};
    assign _e_8897 = _e_8898 & _e_8899;
    assign _e_2067 = _e_8897;
    assign \lhs  = \wr_next ;
    assign \rhs  = _e_2075;
    assign _e_8909 = \lhs  & \rhs ;
    assign _e_2073 = _e_8909;
    assign _e_8914 = _e_2073 == _e_2076;
    (* src = "src/fifo.spade:47,66" *)
    
    \std::option::impl#40::unwrap_or[2266]  \unwrap_or_0 (.self_i(\push ), .default_i(_e_2079), .output__(_e_2077));
    (* src = "src/fifo.spade:46,30" *)
    
    \ferisc::ram::latch_ram[2267]  \latch_ram_0 (.clk_i(\clk ), .we_i(_e_2067), .addr_i(\wr_addr ), .odd_next_i(_e_8914), .data_i(_e_2077), .output__(\mem ));
    (* src = "src/fifo.spade:50,16" *)
    
    \ferisc::ram::read_port[2268]  \read_port_0 (.words_i(\mem ), .addr_i(\rd_addr ), .output__(\head ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \wr_ptr  <= _e_2088;
        end
        else begin
            \wr_ptr  <= \wr_next ;
        end
    end
    (* src = "src/fifo.spade:54,43" *)
    
    \core::ops::impl#79::wrapping_add[2265]  \wrapping_add_1 (.self_i(\rd_ptr ), .rhs_i(_e_2103), .output__(_e_2101));
    assign _e_2098 = \do_pop  ? _e_2101 : \rd_ptr ;
    assign _e_2094 = \flush  ? _e_2097 : _e_2098;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \rd_ptr  <= _e_2093;
        end
        else begin
            \rd_ptr  <= _e_2094;
        end
    end
    assign _e_2106 = {\head , \empty , \full };
    assign output__ = _e_2106;
endmodule


module \ferisc::bits::low_mask32  (
        input[5:0] n_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::low_mask32 )
    logic[5:0] \n ;
    assign \n  = n_i;
    localparam[5:0] _e_2114 = 32;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_2112;
    localparam[31:0] _e_2116 = 32'd4294967295;
    localparam[32:0] _e_2121 = 33'd1;
    logic[32:0] _e_2122;
    (* src = "src/bits.spade:8,15" *)
    logic[32:0] _e_2120;
    localparam[32:0] _e_2124 = 33'd1;
    (* src = "src/bits.spade:8,15" *)
    logic[33:0] _e_2119;
    (* src = "src/bits.spade:8,9" *)
    logic[31:0] _e_2118;
    (* src = "src/bits.spade:5,5" *)
    logic[31:0] _e_2111;
    assign _e_2112 = \n  >= _e_2114;
    assign _e_2122 = {27'b0, \n };
    assign _e_2120 = _e_2121 << _e_2122;
    assign _e_2119 = _e_2120 - _e_2124;
    assign _e_2118 = _e_2119[31:0];
    assign _e_2111 = _e_2112 ? _e_2116 : _e_2118;
    assign output__ = _e_2111;
endmodule


module \ferisc::bits::count_mask32  (
        input[4:0] field_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::count_mask32 )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_2129 = 0;
    localparam[4:0] _e_2130 = 1;
    localparam[4:0] _e_2131 = 2;
    localparam[4:0] _e_2132 = 3;
    localparam[4:0] _e_2133 = 4;
    localparam[4:0] _e_2134 = 5;
    localparam[4:0] _e_2135 = 6;
    localparam[4:0] _e_2136 = 7;
    localparam[4:0] _e_2137 = 8;
    localparam[4:0] _e_2138 = 9;
    localparam[4:0] _e_2139 = 10;
    localparam[4:0] _e_2140 = 11;
    localparam[4:0] _e_2141 = 12;
    localparam[4:0] _e_2142 = 13;
    localparam[4:0] _e_2143 = 14;
    localparam[4:0] _e_2144 = 15;
    localparam[4:0] _e_2145 = 16;
    localparam[4:0] _e_2146 = 17;
    localparam[4:0] _e_2147 = 18;
    localparam[4:0] _e_2148 = 19;
    localparam[4:0] _e_2149 = 20;
    localparam[4:0] _e_2150 = 21;
    localparam[4:0] _e_2151 = 22;
    localparam[4:0] _e_2152 = 23;
    localparam[4:0] _e_2153 = 24;
    localparam[4:0] _e_2154 = 25;
    localparam[4:0] _e_2155 = 26;
    localparam[4:0] _e_2156 = 27;
    localparam[4:0] _e_2157 = 28;
    localparam[4:0] _e_2158 = 29;
    localparam[4:0] _e_2159 = 30;
    localparam[4:0] _e_2160 = 31;
    (* src = "src/bits.spade:15,5" *)
    logic[159:0] _e_2128;
    (* src = "src/bits.spade:17,14" *)
    logic[4:0] _e_2161;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[159:0] _e_8924;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[79:0] _e_8976;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_9050;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_9144;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9258;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9392;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9391;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9390;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9536;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9535;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9534;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9668;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9802;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9801;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9800;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9946;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9945;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9944;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_10064;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10179;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10313;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10312;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10311;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10457;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10456;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10455;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10589;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10723;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10722;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10721;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10867;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10866;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10865;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_10971;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_11065;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11181;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11314;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11313;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11312;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11458;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11457;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11456;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11590;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11724;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11723;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11722;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11868;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11867;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11866;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_11986;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12102;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12235;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12234;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12233;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12379;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12378;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12377;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12512;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12645;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12644;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12643;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12789;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12788;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12787;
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
    logic[79:0] _e_12880;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_12953;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_13047;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13161;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n19;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13295;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13294;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13293;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13439;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13438;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13437;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13572;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n20;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n20;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13705;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13704;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13703;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13849;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13848;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13847;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_13968;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14083;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n22;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14216;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14215;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14214;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14360;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14359;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14358;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14492;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n23;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n23;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14626;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14625;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14624;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14770;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14769;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14768;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n45;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_14874;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_14968;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15083;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n26;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n26;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15217;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15216;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15215;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n46;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15361;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15360;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15359;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n47;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n48;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15493;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n27;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n27;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15627;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15626;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15625;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n49;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15771;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15770;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15769;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n50;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n51;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n52;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_15890;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16004;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n29;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n29;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16138;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16137;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16136;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n53;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16282;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16281;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16280;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n54;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n55;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16414;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n30;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n30;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16548;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16547;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16546;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n56;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16692;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16691;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16690;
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
    (* src = "src/bits.spade:15,5" *)
    logic[31:0] _e_2126;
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
    assign _e_2128 = {_e_2160, _e_2159, _e_2158, _e_2157, _e_2156, _e_2155, _e_2154, _e_2153, _e_2152, _e_2151, _e_2150, _e_2149, _e_2148, _e_2147, _e_2146, _e_2145, _e_2144, _e_2143, _e_2142, _e_2141, _e_2140, _e_2139, _e_2138, _e_2137, _e_2136, _e_2135, _e_2134, _e_2133, _e_2132, _e_2131, _e_2130, _e_2129};
    assign _e_2161 = {\field };
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2269]  \split_at_0 (.self_i(_e_2128), .output__(_e_8924));
    assign \l  = _e_8924[159:80];
    assign \r  = _e_8924[79:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2283]  \split_at_1 (.self_i(\l ), .output__(_e_8976));
    assign l_n1 = _e_8976[79:40];
    assign r_n1 = _e_8976[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2298]  \split_at_2 (.self_i(l_n1), .output__(_e_9050));
    assign l_n2 = _e_9050[39:20];
    assign r_n2 = _e_9050[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_3 (.self_i(l_n2), .output__(_e_9144));
    assign l_n3 = _e_9144[19:10];
    assign r_n3 = _e_9144[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_4 (.self_i(l_n3), .output__(_e_9258));
    assign l_n4 = _e_9258[9:5];
    assign r_n4 = _e_9258[4:0];
    assign _e_9392 = l_n4;
    assign _e_9391 = {_e_9392};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_0 (.self_i(_e_2161), .args_i(_e_9391), .output__(_e_9390));
    assign \result  = {_e_9390};
    assign _e_9536 = r_n4;
    assign _e_9535 = {_e_9536};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_1 (.self_i(_e_2161), .args_i(_e_9535), .output__(_e_9534));
    assign result_n1 = {_e_9534};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_5 (.self_i(r_n3), .output__(_e_9668));
    assign l_n5 = _e_9668[9:5];
    assign r_n5 = _e_9668[4:0];
    assign _e_9802 = l_n5;
    assign _e_9801 = {_e_9802};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_2 (.self_i(_e_2161), .args_i(_e_9801), .output__(_e_9800));
    assign result_n3 = {_e_9800};
    assign _e_9946 = r_n5;
    assign _e_9945 = {_e_9946};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_3 (.self_i(_e_2161), .args_i(_e_9945), .output__(_e_9944));
    assign result_n4 = {_e_9944};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_6 (.self_i(r_n2), .output__(_e_10064));
    assign l_n6 = _e_10064[19:10];
    assign r_n6 = _e_10064[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_7 (.self_i(l_n6), .output__(_e_10179));
    assign l_n7 = _e_10179[9:5];
    assign r_n7 = _e_10179[4:0];
    assign _e_10313 = l_n7;
    assign _e_10312 = {_e_10313};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_4 (.self_i(_e_2161), .args_i(_e_10312), .output__(_e_10311));
    assign result_n7 = {_e_10311};
    assign _e_10457 = r_n7;
    assign _e_10456 = {_e_10457};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_5 (.self_i(_e_2161), .args_i(_e_10456), .output__(_e_10455));
    assign result_n8 = {_e_10455};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_8 (.self_i(r_n6), .output__(_e_10589));
    assign l_n8 = _e_10589[9:5];
    assign r_n8 = _e_10589[4:0];
    assign _e_10723 = l_n8;
    assign _e_10722 = {_e_10723};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_6 (.self_i(_e_2161), .args_i(_e_10722), .output__(_e_10721));
    assign result_n10 = {_e_10721};
    assign _e_10867 = r_n8;
    assign _e_10866 = {_e_10867};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_7 (.self_i(_e_2161), .args_i(_e_10866), .output__(_e_10865));
    assign result_n11 = {_e_10865};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2298]  \split_at_9 (.self_i(r_n1), .output__(_e_10971));
    assign l_n9 = _e_10971[39:20];
    assign r_n9 = _e_10971[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_10 (.self_i(l_n9), .output__(_e_11065));
    assign l_n10 = _e_11065[19:10];
    assign r_n10 = _e_11065[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_11 (.self_i(l_n10), .output__(_e_11181));
    assign l_n11 = _e_11181[9:5];
    assign r_n11 = _e_11181[4:0];
    assign _e_11314 = l_n11;
    assign _e_11313 = {_e_11314};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_8 (.self_i(_e_2161), .args_i(_e_11313), .output__(_e_11312));
    assign result_n15 = {_e_11312};
    assign _e_11458 = r_n11;
    assign _e_11457 = {_e_11458};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_9 (.self_i(_e_2161), .args_i(_e_11457), .output__(_e_11456));
    assign result_n16 = {_e_11456};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_12 (.self_i(r_n10), .output__(_e_11590));
    assign l_n12 = _e_11590[9:5];
    assign r_n12 = _e_11590[4:0];
    assign _e_11724 = l_n12;
    assign _e_11723 = {_e_11724};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_10 (.self_i(_e_2161), .args_i(_e_11723), .output__(_e_11722));
    assign result_n18 = {_e_11722};
    assign _e_11868 = r_n12;
    assign _e_11867 = {_e_11868};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_11 (.self_i(_e_2161), .args_i(_e_11867), .output__(_e_11866));
    assign result_n19 = {_e_11866};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_13 (.self_i(r_n9), .output__(_e_11986));
    assign l_n13 = _e_11986[19:10];
    assign r_n13 = _e_11986[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_14 (.self_i(l_n13), .output__(_e_12102));
    assign l_n14 = _e_12102[9:5];
    assign r_n14 = _e_12102[4:0];
    assign _e_12235 = l_n14;
    assign _e_12234 = {_e_12235};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_12 (.self_i(_e_2161), .args_i(_e_12234), .output__(_e_12233));
    assign result_n22 = {_e_12233};
    assign _e_12379 = r_n14;
    assign _e_12378 = {_e_12379};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_13 (.self_i(_e_2161), .args_i(_e_12378), .output__(_e_12377));
    assign result_n23 = {_e_12377};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_15 (.self_i(r_n13), .output__(_e_12512));
    assign l_n15 = _e_12512[9:5];
    assign r_n15 = _e_12512[4:0];
    assign _e_12645 = l_n15;
    assign _e_12644 = {_e_12645};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_14 (.self_i(_e_2161), .args_i(_e_12644), .output__(_e_12643));
    assign result_n25 = {_e_12643};
    assign _e_12789 = r_n15;
    assign _e_12788 = {_e_12789};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_15 (.self_i(_e_2161), .args_i(_e_12788), .output__(_e_12787));
    assign result_n26 = {_e_12787};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2283]  \split_at_16 (.self_i(\r ), .output__(_e_12880));
    assign l_n16 = _e_12880[79:40];
    assign r_n16 = _e_12880[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2298]  \split_at_17 (.self_i(l_n16), .output__(_e_12953));
    assign l_n17 = _e_12953[39:20];
    assign r_n17 = _e_12953[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_18 (.self_i(l_n17), .output__(_e_13047));
    assign l_n18 = _e_13047[19:10];
    assign r_n18 = _e_13047[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_19 (.self_i(l_n18), .output__(_e_13161));
    assign l_n19 = _e_13161[9:5];
    assign r_n19 = _e_13161[4:0];
    assign _e_13295 = l_n19;
    assign _e_13294 = {_e_13295};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_16 (.self_i(_e_2161), .args_i(_e_13294), .output__(_e_13293));
    assign result_n31 = {_e_13293};
    assign _e_13439 = r_n19;
    assign _e_13438 = {_e_13439};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_17 (.self_i(_e_2161), .args_i(_e_13438), .output__(_e_13437));
    assign result_n32 = {_e_13437};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_15 (.self_i(result_n31), .other_i(result_n32), .output__(result_n33));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_20 (.self_i(r_n18), .output__(_e_13572));
    assign l_n20 = _e_13572[9:5];
    assign r_n20 = _e_13572[4:0];
    assign _e_13705 = l_n20;
    assign _e_13704 = {_e_13705};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_18 (.self_i(_e_2161), .args_i(_e_13704), .output__(_e_13703));
    assign result_n34 = {_e_13703};
    assign _e_13849 = r_n20;
    assign _e_13848 = {_e_13849};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_19 (.self_i(_e_2161), .args_i(_e_13848), .output__(_e_13847));
    assign result_n35 = {_e_13847};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_16 (.self_i(result_n34), .other_i(result_n35), .output__(result_n36));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_17 (.self_i(result_n33), .other_i(result_n36), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_21 (.self_i(r_n17), .output__(_e_13968));
    assign l_n21 = _e_13968[19:10];
    assign r_n21 = _e_13968[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_22 (.self_i(l_n21), .output__(_e_14083));
    assign l_n22 = _e_14083[9:5];
    assign r_n22 = _e_14083[4:0];
    assign _e_14216 = l_n22;
    assign _e_14215 = {_e_14216};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_20 (.self_i(_e_2161), .args_i(_e_14215), .output__(_e_14214));
    assign result_n38 = {_e_14214};
    assign _e_14360 = r_n22;
    assign _e_14359 = {_e_14360};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_21 (.self_i(_e_2161), .args_i(_e_14359), .output__(_e_14358));
    assign result_n39 = {_e_14358};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_18 (.self_i(result_n38), .other_i(result_n39), .output__(result_n40));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_23 (.self_i(r_n21), .output__(_e_14492));
    assign l_n23 = _e_14492[9:5];
    assign r_n23 = _e_14492[4:0];
    assign _e_14626 = l_n23;
    assign _e_14625 = {_e_14626};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_22 (.self_i(_e_2161), .args_i(_e_14625), .output__(_e_14624));
    assign result_n41 = {_e_14624};
    assign _e_14770 = r_n23;
    assign _e_14769 = {_e_14770};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_23 (.self_i(_e_2161), .args_i(_e_14769), .output__(_e_14768));
    assign result_n42 = {_e_14768};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_19 (.self_i(result_n41), .other_i(result_n42), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_20 (.self_i(result_n40), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_21 (.self_i(result_n37), .other_i(result_n44), .output__(result_n45));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2298]  \split_at_24 (.self_i(r_n16), .output__(_e_14874));
    assign l_n24 = _e_14874[39:20];
    assign r_n24 = _e_14874[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_25 (.self_i(l_n24), .output__(_e_14968));
    assign l_n25 = _e_14968[19:10];
    assign r_n25 = _e_14968[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_26 (.self_i(l_n25), .output__(_e_15083));
    assign l_n26 = _e_15083[9:5];
    assign r_n26 = _e_15083[4:0];
    assign _e_15217 = l_n26;
    assign _e_15216 = {_e_15217};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_24 (.self_i(_e_2161), .args_i(_e_15216), .output__(_e_15215));
    assign result_n46 = {_e_15215};
    assign _e_15361 = r_n26;
    assign _e_15360 = {_e_15361};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_25 (.self_i(_e_2161), .args_i(_e_15360), .output__(_e_15359));
    assign result_n47 = {_e_15359};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_22 (.self_i(result_n46), .other_i(result_n47), .output__(result_n48));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_27 (.self_i(r_n25), .output__(_e_15493));
    assign l_n27 = _e_15493[9:5];
    assign r_n27 = _e_15493[4:0];
    assign _e_15627 = l_n27;
    assign _e_15626 = {_e_15627};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_26 (.self_i(_e_2161), .args_i(_e_15626), .output__(_e_15625));
    assign result_n49 = {_e_15625};
    assign _e_15771 = r_n27;
    assign _e_15770 = {_e_15771};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_27 (.self_i(_e_2161), .args_i(_e_15770), .output__(_e_15769));
    assign result_n50 = {_e_15769};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_23 (.self_i(result_n49), .other_i(result_n50), .output__(result_n51));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_24 (.self_i(result_n48), .other_i(result_n51), .output__(result_n52));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_28 (.self_i(r_n24), .output__(_e_15890));
    assign l_n28 = _e_15890[19:10];
    assign r_n28 = _e_15890[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_29 (.self_i(l_n28), .output__(_e_16004));
    assign l_n29 = _e_16004[9:5];
    assign r_n29 = _e_16004[4:0];
    assign _e_16138 = l_n29;
    assign _e_16137 = {_e_16138};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_28 (.self_i(_e_2161), .args_i(_e_16137), .output__(_e_16136));
    assign result_n53 = {_e_16136};
    assign _e_16282 = r_n29;
    assign _e_16281 = {_e_16282};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_29 (.self_i(_e_2161), .args_i(_e_16281), .output__(_e_16280));
    assign result_n54 = {_e_16280};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_25 (.self_i(result_n53), .other_i(result_n54), .output__(result_n55));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2315]  \split_at_30 (.self_i(r_n28), .output__(_e_16414));
    assign l_n30 = _e_16414[9:5];
    assign r_n30 = _e_16414[4:0];
    assign _e_16548 = l_n30;
    assign _e_16547 = {_e_16548};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_30 (.self_i(_e_2161), .args_i(_e_16547), .output__(_e_16546));
    assign result_n56 = {_e_16546};
    assign _e_16692 = r_n30;
    assign _e_16691 = {_e_16692};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2321]  \call_31 (.self_i(_e_2161), .args_i(_e_16691), .output__(_e_16690));
    assign result_n57 = {_e_16690};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_26 (.self_i(result_n56), .other_i(result_n57), .output__(result_n58));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_27 (.self_i(result_n55), .other_i(result_n58), .output__(result_n59));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_28 (.self_i(result_n52), .other_i(result_n59), .output__(result_n60));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_29 (.self_i(result_n45), .other_i(result_n60), .output__(result_n61));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2260]  \concat_30 (.self_i(result_n30), .other_i(result_n61), .output__(result_n62));
    (* src = "src/bits.spade:15,5" *)
    
    \std::conv::impl#9::as_uint[2200]  \as_uint_0 (.self_i(result_n62), .output__(_e_2126));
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
    assign output__ = _e_2126;
endmodule


module \ferisc::bits::low_mask16  (
        input[4:0] n_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::low_mask16 )
    logic[4:0] \n ;
    assign \n  = n_i;
    localparam[4:0] _e_2177 = 16;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_16744;
    localparam[15:0] _e_2179 = 65535;
    localparam[16:0] _e_2184 = 1;
    logic[16:0] _e_2185;
    (* src = "src/bits.spade:26,15" *)
    logic[16:0] _e_2183;
    localparam[16:0] _e_2187 = 1;
    (* src = "src/bits.spade:26,15" *)
    logic[17:0] _e_2182;
    (* src = "src/bits.spade:26,9" *)
    logic[15:0] _e_2181;
    (* src = "src/bits.spade:23,5" *)
    logic[15:0] _e_2174;
    assign _e_16744 = \n  >= _e_2177;
    assign _e_2185 = {12'b0, \n };
    assign _e_2183 = _e_2184 << _e_2185;
    assign _e_2182 = _e_2183 - _e_2187;
    assign _e_2181 = _e_2182[15:0];
    assign _e_2174 = _e_16744 ? _e_2179 : _e_2181;
    assign output__ = _e_2174;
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
    (* src = "src/bits.spade:32,29" *)
    logic[31:0] \doubled ;
    logic[31:0] _e_2197;
    (* src = "src/bits.spade:33,11" *)
    logic[31:0] _e_2195;
    localparam[31:0] _e_2199 = 32'd16;
    (* src = "src/bits.spade:33,11" *)
    logic[31:0] _e_2194;
    (* src = "src/bits.spade:33,5" *)
    logic[15:0] _e_2193;
    (* src = "src/bits.spade:32,29" *)
    
    \std::num::impl#32::concat[2202]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
    assign _e_2197 = {28'b0, \s };
    assign _e_2195 = \doubled  << _e_2197;
    assign _e_2194 = _e_2195 >> _e_2199;
    assign _e_2193 = _e_2194[15:0];
    assign output__ = _e_2193;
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
    (* src = "src/bits.spade:38,29" *)
    logic[31:0] \doubled ;
    logic[31:0] _e_2208;
    (* src = "src/bits.spade:39,11" *)
    logic[31:0] _e_2206;
    (* src = "src/bits.spade:39,5" *)
    logic[15:0] _e_2205;
    (* src = "src/bits.spade:38,29" *)
    
    \std::num::impl#32::concat[2202]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
    assign _e_2208 = {28'b0, \s };
    assign _e_2206 = \doubled  >> _e_2208;
    assign _e_2205 = _e_2206[15:0];
    assign output__ = _e_2205;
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
    (* src = "src/bits.spade:43,6" *)
    logic[4:0] _e_2213;
    localparam[4:0] _e_2216 = 1;
    logic[4:0] \lhs ;
    logic[4:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_16749;
    logic[4:0] _e_2212;
    localparam[4:0] _e_2217 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_16754;
    assign _e_2213 = \s  >> \i ;
    assign \lhs  = _e_2213;
    assign \rhs  = _e_2216;
    assign _e_16749 = \lhs  & \rhs ;
    assign _e_2212 = _e_16749;
    assign _e_16754 = _e_2212 == _e_2217;
    assign output__ = _e_16754;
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
    localparam[4:0] _e_2222 = 0;
    (* src = "src/bits.spade:51,16" *)
    logic _e_2220;
    localparam[31:0] _e_2227 = 32'd1;
    (* src = "src/bits.spade:51,31" *)
    logic[31:0] _e_2225;
    localparam[31:0] _e_2230 = 32'd31;
    (* src = "src/bits.spade:51,45" *)
    logic[31:0] _e_2228;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16759;
    logic[31:0] _e_2224;
    (* src = "src/bits.spade:51,13" *)
    logic[31:0] \a ;
    localparam[4:0] _e_2237 = 1;
    (* src = "src/bits.spade:52,16" *)
    logic _e_2235;
    localparam[31:0] _e_2242 = 32'd2;
    (* src = "src/bits.spade:52,31" *)
    logic[31:0] _e_2240;
    localparam[31:0] _e_2245 = 32'd30;
    (* src = "src/bits.spade:52,45" *)
    logic[31:0] _e_2243;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16767;
    logic[31:0] _e_16766;
    (* src = "src/bits.spade:52,13" *)
    logic[31:0] \b ;
    localparam[4:0] _e_2252 = 2;
    (* src = "src/bits.spade:53,16" *)
    logic _e_2250;
    localparam[31:0] _e_2257 = 32'd4;
    (* src = "src/bits.spade:53,31" *)
    logic[31:0] _e_2255;
    localparam[31:0] _e_2260 = 32'd28;
    (* src = "src/bits.spade:53,45" *)
    logic[31:0] _e_2258;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16775;
    logic[31:0] _e_2254;
    (* src = "src/bits.spade:53,13" *)
    logic[31:0] \c ;
    localparam[4:0] _e_2267 = 3;
    (* src = "src/bits.spade:54,16" *)
    logic _e_2265;
    localparam[31:0] _e_2272 = 32'd8;
    (* src = "src/bits.spade:54,31" *)
    logic[31:0] _e_2270;
    localparam[31:0] _e_2275 = 32'd24;
    (* src = "src/bits.spade:54,45" *)
    logic[31:0] _e_2273;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16783;
    logic[31:0] _e_16782;
    (* src = "src/bits.spade:54,13" *)
    logic[31:0] \d ;
    localparam[4:0] _e_2282 = 4;
    (* src = "src/bits.spade:55,8" *)
    logic _e_2280;
    localparam[31:0] _e_2287 = 32'd16;
    (* src = "src/bits.spade:55,23" *)
    logic[31:0] _e_2285;
    localparam[31:0] _e_2290 = 32'd16;
    (* src = "src/bits.spade:55,38" *)
    logic[31:0] _e_2288;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16791;
    logic[31:0] _e_16790;
    (* src = "src/bits.spade:55,5" *)
    logic[31:0] _e_2279;
    (* src = "src/bits.spade:51,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_2222), .output__(_e_2220));
    assign _e_2225 = \v  >> _e_2227;
    assign _e_2228 = \v  << _e_2230;
    assign \lhs  = _e_2225;
    assign \rhs  = _e_2228;
    assign _e_16759 = \lhs  | \rhs ;
    assign _e_2224 = _e_16759;
    assign \a  = _e_2220 ? _e_2224 : \v ;
    (* src = "src/bits.spade:52,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_2237), .output__(_e_2235));
    assign _e_2240 = \a  >> _e_2242;
    assign _e_2243 = \a  << _e_2245;
    assign lhs_n1 = _e_2240;
    assign rhs_n1 = _e_2243;
    assign _e_16767 = lhs_n1 | rhs_n1;
    assign _e_16766 = _e_16767;
    assign \b  = _e_2235 ? _e_16766 : \a ;
    (* src = "src/bits.spade:53,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_2252), .output__(_e_2250));
    assign _e_2255 = \b  >> _e_2257;
    assign _e_2258 = \b  << _e_2260;
    assign lhs_n2 = _e_2255;
    assign rhs_n2 = _e_2258;
    assign _e_16775 = lhs_n2 | rhs_n2;
    assign _e_2254 = _e_16775;
    assign \c  = _e_2250 ? _e_2254 : \b ;
    (* src = "src/bits.spade:54,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2267), .output__(_e_2265));
    assign _e_2270 = \c  >> _e_2272;
    assign _e_2273 = \c  << _e_2275;
    assign lhs_n3 = _e_2270;
    assign rhs_n3 = _e_2273;
    assign _e_16783 = lhs_n3 | rhs_n3;
    assign _e_16782 = _e_16783;
    assign \d  = _e_2265 ? _e_16782 : \c ;
    (* src = "src/bits.spade:55,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2282), .output__(_e_2280));
    assign _e_2285 = \d  >> _e_2287;
    assign _e_2288 = \d  << _e_2290;
    assign lhs_n4 = _e_2285;
    assign rhs_n4 = _e_2288;
    assign _e_16791 = lhs_n4 | rhs_n4;
    assign _e_16790 = _e_16791;
    assign _e_2279 = _e_2280 ? _e_16790 : \d ;
    assign output__ = _e_2279;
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
    localparam[4:0] _e_2297 = 0;
    (* src = "src/bits.spade:60,16" *)
    logic _e_2295;
    localparam[31:0] _e_2302 = 32'd1;
    (* src = "src/bits.spade:60,31" *)
    logic[31:0] _e_2300;
    localparam[31:0] _e_2305 = 32'd31;
    (* src = "src/bits.spade:60,45" *)
    logic[31:0] _e_2303;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16799;
    logic[31:0] _e_2299;
    (* src = "src/bits.spade:60,13" *)
    logic[31:0] \a ;
    localparam[4:0] _e_2312 = 1;
    (* src = "src/bits.spade:61,16" *)
    logic _e_2310;
    localparam[31:0] _e_2317 = 32'd2;
    (* src = "src/bits.spade:61,31" *)
    logic[31:0] _e_2315;
    localparam[31:0] _e_2320 = 32'd30;
    (* src = "src/bits.spade:61,45" *)
    logic[31:0] _e_2318;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16807;
    logic[31:0] _e_16806;
    (* src = "src/bits.spade:61,13" *)
    logic[31:0] \b ;
    localparam[4:0] _e_2327 = 2;
    (* src = "src/bits.spade:62,16" *)
    logic _e_2325;
    localparam[31:0] _e_2332 = 32'd4;
    (* src = "src/bits.spade:62,31" *)
    logic[31:0] _e_2330;
    localparam[31:0] _e_2335 = 32'd28;
    (* src = "src/bits.spade:62,45" *)
    logic[31:0] _e_2333;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16815;
    logic[31:0] _e_16814;
    (* src = "src/bits.spade:62,13" *)
    logic[31:0] \c ;
    localparam[4:0] _e_2342 = 3;
    (* src = "src/bits.spade:63,16" *)
    logic _e_2340;
    localparam[31:0] _e_2347 = 32'd8;
    (* src = "src/bits.spade:63,31" *)
    logic[31:0] _e_2345;
    localparam[31:0] _e_2350 = 32'd24;
    (* src = "src/bits.spade:63,45" *)
    logic[31:0] _e_2348;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16823;
    logic[31:0] _e_2344;
    (* src = "src/bits.spade:63,13" *)
    logic[31:0] \d ;
    localparam[4:0] _e_2357 = 4;
    (* src = "src/bits.spade:64,8" *)
    logic _e_2355;
    localparam[31:0] _e_2362 = 32'd16;
    (* src = "src/bits.spade:64,23" *)
    logic[31:0] _e_2360;
    localparam[31:0] _e_2365 = 32'd16;
    (* src = "src/bits.spade:64,38" *)
    logic[31:0] _e_2363;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_16831;
    logic[31:0] _e_2359;
    (* src = "src/bits.spade:64,5" *)
    logic[31:0] _e_2354;
    (* src = "src/bits.spade:60,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_2297), .output__(_e_2295));
    assign _e_2300 = \v  << _e_2302;
    assign _e_2303 = \v  >> _e_2305;
    assign \lhs  = _e_2300;
    assign \rhs  = _e_2303;
    assign _e_16799 = \lhs  | \rhs ;
    assign _e_2299 = _e_16799;
    assign \a  = _e_2295 ? _e_2299 : \v ;
    (* src = "src/bits.spade:61,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_2312), .output__(_e_2310));
    assign _e_2315 = \a  << _e_2317;
    assign _e_2318 = \a  >> _e_2320;
    assign lhs_n1 = _e_2315;
    assign rhs_n1 = _e_2318;
    assign _e_16807 = lhs_n1 | rhs_n1;
    assign _e_16806 = _e_16807;
    assign \b  = _e_2310 ? _e_16806 : \a ;
    (* src = "src/bits.spade:62,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_2327), .output__(_e_2325));
    assign _e_2330 = \b  << _e_2332;
    assign _e_2333 = \b  >> _e_2335;
    assign lhs_n2 = _e_2330;
    assign rhs_n2 = _e_2333;
    assign _e_16815 = lhs_n2 | rhs_n2;
    assign _e_16814 = _e_16815;
    assign \c  = _e_2325 ? _e_16814 : \b ;
    (* src = "src/bits.spade:63,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2342), .output__(_e_2340));
    assign _e_2345 = \c  << _e_2347;
    assign _e_2348 = \c  >> _e_2350;
    assign lhs_n3 = _e_2345;
    assign rhs_n3 = _e_2348;
    assign _e_16823 = lhs_n3 | rhs_n3;
    assign _e_2344 = _e_16823;
    assign \d  = _e_2340 ? _e_2344 : \c ;
    (* src = "src/bits.spade:64,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2357), .output__(_e_2355));
    assign _e_2360 = \d  << _e_2362;
    assign _e_2363 = \d  >> _e_2365;
    assign lhs_n4 = _e_2360;
    assign rhs_n4 = _e_2363;
    assign _e_16831 = lhs_n4 | rhs_n4;
    assign _e_2359 = _e_16831;
    assign _e_2354 = _e_2355 ? _e_2359 : \d ;
    assign output__ = _e_2354;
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
    localparam[3:0] _e_2372 = 0;
    localparam[3:0] _e_2373 = 1;
    localparam[3:0] _e_2374 = 2;
    localparam[3:0] _e_2375 = 3;
    localparam[3:0] _e_2376 = 4;
    localparam[3:0] _e_2377 = 5;
    localparam[3:0] _e_2378 = 6;
    localparam[3:0] _e_2379 = 7;
    localparam[3:0] _e_2380 = 8;
    localparam[3:0] _e_2381 = 9;
    localparam[3:0] _e_2382 = 10;
    localparam[3:0] _e_2383 = 11;
    localparam[3:0] _e_2384 = 12;
    localparam[3:0] _e_2385 = 13;
    localparam[3:0] _e_2386 = 14;
    localparam[3:0] _e_2387 = 15;
    (* src = "src/bits.spade:72,5" *)
    logic[63:0] _e_2371;
    (* src = "src/bits.spade:73,14" *)
    logic[8:0] _e_2388;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[63:0] _e_16842;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_16895;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_16967;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17061;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17174;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17173;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17172;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17297;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17296;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17295;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17408;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17521;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17520;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17519;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17644;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17643;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17642;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_17741;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17835;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17948;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17947;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17946;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18071;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18070;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18069;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18183;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18295;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18294;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18293;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18418;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18417;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18416;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_18501;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_18574;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18668;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18781;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18780;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18779;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18904;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18903;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18902;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19016;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19128;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19127;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19126;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19251;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19250;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19249;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_19348;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19442;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19555;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19554;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19553;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19678;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19677;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19676;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19790;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19902;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19901;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19900;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_20025;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_20024;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_20023;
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
    (* src = "src/bits.spade:72,5" *)
    logic[15:0] _e_2369;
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
    assign _e_2371 = {_e_2387, _e_2386, _e_2385, _e_2384, _e_2383, _e_2382, _e_2381, _e_2380, _e_2379, _e_2378, _e_2377, _e_2376, _e_2375, _e_2374, _e_2373, _e_2372};
    assign _e_2388 = {\base , \count };
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2271]  \split_at_0 (.self_i(_e_2371), .output__(_e_16842));
    assign \l  = _e_16842[63:32];
    assign \r  = _e_16842[31:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2285]  \split_at_1 (.self_i(\l ), .output__(_e_16895));
    assign l_n1 = _e_16895[31:16];
    assign r_n1 = _e_16895[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2300]  \split_at_2 (.self_i(l_n1), .output__(_e_16967));
    assign l_n2 = _e_16967[15:8];
    assign r_n2 = _e_16967[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_3 (.self_i(l_n2), .output__(_e_17061));
    assign l_n3 = _e_17061[7:4];
    assign r_n3 = _e_17061[3:0];
    assign _e_17174 = l_n3;
    assign _e_17173 = {_e_17174};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_0 (.self_i(_e_2388), .args_i(_e_17173), .output__(_e_17172));
    assign \result  = {_e_17172};
    assign _e_17297 = r_n3;
    assign _e_17296 = {_e_17297};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_1 (.self_i(_e_2388), .args_i(_e_17296), .output__(_e_17295));
    assign result_n1 = {_e_17295};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_4 (.self_i(r_n2), .output__(_e_17408));
    assign l_n4 = _e_17408[7:4];
    assign r_n4 = _e_17408[3:0];
    assign _e_17521 = l_n4;
    assign _e_17520 = {_e_17521};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_2 (.self_i(_e_2388), .args_i(_e_17520), .output__(_e_17519));
    assign result_n3 = {_e_17519};
    assign _e_17644 = r_n4;
    assign _e_17643 = {_e_17644};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_3 (.self_i(_e_2388), .args_i(_e_17643), .output__(_e_17642));
    assign result_n4 = {_e_17642};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2300]  \split_at_5 (.self_i(r_n1), .output__(_e_17741));
    assign l_n5 = _e_17741[15:8];
    assign r_n5 = _e_17741[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_6 (.self_i(l_n5), .output__(_e_17835));
    assign l_n6 = _e_17835[7:4];
    assign r_n6 = _e_17835[3:0];
    assign _e_17948 = l_n6;
    assign _e_17947 = {_e_17948};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_4 (.self_i(_e_2388), .args_i(_e_17947), .output__(_e_17946));
    assign result_n7 = {_e_17946};
    assign _e_18071 = r_n6;
    assign _e_18070 = {_e_18071};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_5 (.self_i(_e_2388), .args_i(_e_18070), .output__(_e_18069));
    assign result_n8 = {_e_18069};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_7 (.self_i(r_n5), .output__(_e_18183));
    assign l_n7 = _e_18183[7:4];
    assign r_n7 = _e_18183[3:0];
    assign _e_18295 = l_n7;
    assign _e_18294 = {_e_18295};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_6 (.self_i(_e_2388), .args_i(_e_18294), .output__(_e_18293));
    assign result_n10 = {_e_18293};
    assign _e_18418 = r_n7;
    assign _e_18417 = {_e_18418};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_7 (.self_i(_e_2388), .args_i(_e_18417), .output__(_e_18416));
    assign result_n11 = {_e_18416};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2285]  \split_at_8 (.self_i(\r ), .output__(_e_18501));
    assign l_n8 = _e_18501[31:16];
    assign r_n8 = _e_18501[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2300]  \split_at_9 (.self_i(l_n8), .output__(_e_18574));
    assign l_n9 = _e_18574[15:8];
    assign r_n9 = _e_18574[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_10 (.self_i(l_n9), .output__(_e_18668));
    assign l_n10 = _e_18668[7:4];
    assign r_n10 = _e_18668[3:0];
    assign _e_18781 = l_n10;
    assign _e_18780 = {_e_18781};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_8 (.self_i(_e_2388), .args_i(_e_18780), .output__(_e_18779));
    assign result_n15 = {_e_18779};
    assign _e_18904 = r_n10;
    assign _e_18903 = {_e_18904};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_9 (.self_i(_e_2388), .args_i(_e_18903), .output__(_e_18902));
    assign result_n16 = {_e_18902};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_11 (.self_i(r_n9), .output__(_e_19016));
    assign l_n11 = _e_19016[7:4];
    assign r_n11 = _e_19016[3:0];
    assign _e_19128 = l_n11;
    assign _e_19127 = {_e_19128};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_10 (.self_i(_e_2388), .args_i(_e_19127), .output__(_e_19126));
    assign result_n18 = {_e_19126};
    assign _e_19251 = r_n11;
    assign _e_19250 = {_e_19251};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_11 (.self_i(_e_2388), .args_i(_e_19250), .output__(_e_19249));
    assign result_n19 = {_e_19249};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2300]  \split_at_12 (.self_i(r_n8), .output__(_e_19348));
    assign l_n12 = _e_19348[15:8];
    assign r_n12 = _e_19348[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_13 (.self_i(l_n12), .output__(_e_19442));
    assign l_n13 = _e_19442[7:4];
    assign r_n13 = _e_19442[3:0];
    assign _e_19555 = l_n13;
    assign _e_19554 = {_e_19555};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_12 (.self_i(_e_2388), .args_i(_e_19554), .output__(_e_19553));
    assign result_n22 = {_e_19553};
    assign _e_19678 = r_n13;
    assign _e_19677 = {_e_19678};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_13 (.self_i(_e_2388), .args_i(_e_19677), .output__(_e_19676));
    assign result_n23 = {_e_19676};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_14 (.self_i(r_n12), .output__(_e_19790));
    assign l_n14 = _e_19790[7:4];
    assign r_n14 = _e_19790[3:0];
    assign _e_19902 = l_n14;
    assign _e_19901 = {_e_19902};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_14 (.self_i(_e_2388), .args_i(_e_19901), .output__(_e_19900));
    assign result_n25 = {_e_19900};
    assign _e_20025 = r_n14;
    assign _e_20024 = {_e_20025};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2317]  \call_15 (.self_i(_e_2388), .args_i(_e_20024), .output__(_e_20023));
    assign result_n26 = {_e_20023};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "src/bits.spade:72,5" *)
    
    \std::conv::impl#9::as_uint[2207]  \as_uint_0 (.self_i(result_n30), .output__(_e_2369));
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
    assign output__ = _e_2369;
endmodule


module \ferisc::bits::reverse32  (
        input[31:0] v_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::bits::reverse32 )
    logic[31:0] \v ;
    assign \v  = v_i;
    (* src = "src/bits.spade:79,5" *)
    logic[31:0] _e_2402;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[31:0] _e_20072;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_20104;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_20146;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20201;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20268;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20494;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20713;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20779;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21004;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_21218;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21272;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21339;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21565;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21783;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21851;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22075;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n26;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n27;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_22282;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_22325;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_22380;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22447;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n28;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22673;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n29;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n30;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_22891;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22958;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23184;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_23396;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23451;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23518;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23744;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n21;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n19;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23963;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n22;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24029;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n23;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24254;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n24;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n21;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[31:0] result_n45;
    (* src = "src/bits.spade:79,5" *)
    logic[31:0] _e_2400;
    logic l_n25;
    logic r_n22;
    logic result_n46;
    logic r_n23;
    logic l_n26;
    logic r_n24;
    logic l_n27;
    logic r_n25;
    logic l_n28;
    logic r_n26;
    logic result_n47;
    logic r_n27;
    logic l_n29;
    logic result_n48;
    logic l_n30;
    logic r_n28;
    logic result_n49;
    logic result_n50;
    logic result_n51;
    logic result_n52;
    logic result_n53;
    logic r_n29;
    logic result_n54;
    logic result_n55;
    logic result_n56;
    logic result_n57;
    logic result_n58;
    logic result_n59;
    logic result_n60;
    logic r_n30;
    logic result_n61;
    logic result_n62;
    (* src = "src/bits.spade:79,5" *)
    
    \std::conv::impl#14::as_bits[2208]  \as_bits_0 (.self_i(\v ), .output__(_e_2402));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2259]  \split_at_0 (.self_i(_e_2402), .output__(_e_20072));
    assign \l  = _e_20072[31:16];
    assign \r  = _e_20072[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2261]  \split_at_1 (.self_i(\r ), .output__(_e_20104));
    assign l_n1 = _e_20104[15:8];
    assign r_n1 = _e_20104[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_2 (.self_i(r_n1), .output__(_e_20146));
    assign l_n2 = _e_20146[7:4];
    assign r_n2 = _e_20146[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_3 (.self_i(r_n2), .output__(_e_20201));
    assign l_n3 = _e_20201[3:2];
    assign r_n3 = _e_20201[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_4 (.self_i(r_n3), .output__(_e_20268));
    assign \result  = _e_20268[1];
    assign result_n1 = _e_20268[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_0 (.self_i(result_n1), .other_i(\result ), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_5 (.self_i(l_n3), .output__(_e_20494));
    assign l_n4 = _e_20494[1];
    assign result_n3 = _e_20494[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_1 (.self_i(result_n3), .other_i(l_n4), .output__(result_n4));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_2 (.self_i(result_n2), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_6 (.self_i(l_n2), .output__(_e_20713));
    assign l_n5 = _e_20713[3:2];
    assign r_n4 = _e_20713[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_7 (.self_i(r_n4), .output__(_e_20779));
    assign result_n6 = _e_20779[1];
    assign result_n7 = _e_20779[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_3 (.self_i(result_n7), .other_i(result_n6), .output__(result_n8));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_8 (.self_i(l_n5), .output__(_e_21004));
    assign result_n9 = _e_21004[1];
    assign result_n10 = _e_21004[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_4 (.self_i(result_n10), .other_i(result_n9), .output__(result_n11));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_5 (.self_i(result_n8), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_6 (.self_i(result_n5), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_9 (.self_i(l_n1), .output__(_e_21218));
    assign l_n6 = _e_21218[7:4];
    assign r_n5 = _e_21218[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_10 (.self_i(r_n5), .output__(_e_21272));
    assign l_n7 = _e_21272[3:2];
    assign r_n6 = _e_21272[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_11 (.self_i(r_n6), .output__(_e_21339));
    assign result_n14 = _e_21339[1];
    assign result_n15 = _e_21339[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_7 (.self_i(result_n15), .other_i(result_n14), .output__(result_n16));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_12 (.self_i(l_n7), .output__(_e_21565));
    assign l_n8 = _e_21565[1];
    assign result_n17 = _e_21565[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_8 (.self_i(result_n17), .other_i(l_n8), .output__(result_n18));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_9 (.self_i(result_n16), .other_i(result_n18), .output__(result_n19));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_13 (.self_i(l_n6), .output__(_e_21783));
    assign l_n9 = _e_21783[3:2];
    assign r_n7 = _e_21783[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_14 (.self_i(r_n7), .output__(_e_21851));
    assign result_n20 = _e_21851[1];
    assign r_n8 = _e_21851[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_10 (.self_i(r_n8), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_15 (.self_i(l_n9), .output__(_e_22075));
    assign result_n22 = _e_22075[1];
    assign result_n23 = _e_22075[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_11 (.self_i(result_n23), .other_i(result_n22), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_12 (.self_i(result_n21), .other_i(result_n24), .output__(result_n25));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_13 (.self_i(result_n19), .other_i(result_n25), .output__(result_n26));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_14 (.self_i(result_n13), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2261]  \split_at_16 (.self_i(\l ), .output__(_e_22282));
    assign l_n10 = _e_22282[15:8];
    assign r_n9 = _e_22282[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_17 (.self_i(r_n9), .output__(_e_22325));
    assign l_n11 = _e_22325[7:4];
    assign r_n10 = _e_22325[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_18 (.self_i(r_n10), .output__(_e_22380));
    assign l_n12 = _e_22380[3:2];
    assign r_n11 = _e_22380[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_19 (.self_i(r_n11), .output__(_e_22447));
    assign l_n13 = _e_22447[1];
    assign r_n12 = _e_22447[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_15 (.self_i(r_n12), .other_i(l_n13), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_20 (.self_i(l_n12), .output__(_e_22673));
    assign l_n14 = _e_22673[1];
    assign r_n13 = _e_22673[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_16 (.self_i(r_n13), .other_i(l_n14), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_17 (.self_i(result_n28), .other_i(result_n29), .output__(result_n30));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_21 (.self_i(l_n11), .output__(_e_22891));
    assign l_n15 = _e_22891[3:2];
    assign r_n14 = _e_22891[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_22 (.self_i(r_n14), .output__(_e_22958));
    assign l_n16 = _e_22958[1];
    assign result_n31 = _e_22958[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_18 (.self_i(result_n31), .other_i(l_n16), .output__(result_n32));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_23 (.self_i(l_n15), .output__(_e_23184));
    assign l_n17 = _e_23184[1];
    assign r_n15 = _e_23184[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_19 (.self_i(r_n15), .other_i(l_n17), .output__(result_n33));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_20 (.self_i(result_n32), .other_i(result_n33), .output__(result_n34));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_21 (.self_i(result_n30), .other_i(result_n34), .output__(result_n35));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_24 (.self_i(l_n10), .output__(_e_23396));
    assign l_n18 = _e_23396[7:4];
    assign r_n16 = _e_23396[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_25 (.self_i(r_n16), .output__(_e_23451));
    assign l_n19 = _e_23451[3:2];
    assign r_n17 = _e_23451[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_26 (.self_i(r_n17), .output__(_e_23518));
    assign l_n20 = _e_23518[1];
    assign r_n18 = _e_23518[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_22 (.self_i(r_n18), .other_i(l_n20), .output__(result_n36));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_27 (.self_i(l_n19), .output__(_e_23744));
    assign l_n21 = _e_23744[1];
    assign r_n19 = _e_23744[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_23 (.self_i(r_n19), .other_i(l_n21), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_24 (.self_i(result_n36), .other_i(result_n37), .output__(result_n38));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_28 (.self_i(l_n18), .output__(_e_23963));
    assign l_n22 = _e_23963[3:2];
    assign r_n20 = _e_23963[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_29 (.self_i(r_n20), .output__(_e_24029));
    assign l_n23 = _e_24029[1];
    assign result_n39 = _e_24029[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_25 (.self_i(result_n39), .other_i(l_n23), .output__(result_n40));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_30 (.self_i(l_n22), .output__(_e_24254));
    assign l_n24 = _e_24254[1];
    assign r_n21 = _e_24254[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_26 (.self_i(r_n21), .other_i(l_n24), .output__(result_n41));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_27 (.self_i(result_n40), .other_i(result_n41), .output__(result_n42));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_28 (.self_i(result_n38), .other_i(result_n42), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_29 (.self_i(result_n35), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2260]  \concat_30 (.self_i(result_n27), .other_i(result_n44), .output__(result_n45));
    (* src = "src/bits.spade:79,5" *)
    
    \std::conv::impl#9::as_uint[2200]  \as_uint_0 (.self_i(result_n45), .output__(_e_2400));
    assign l_n25 = \result ;
    assign r_n22 = result_n1;
    assign result_n46 = l_n4;
    assign r_n23 = result_n3;
    assign l_n26 = result_n6;
    assign r_n24 = result_n7;
    assign l_n27 = result_n9;
    assign r_n25 = result_n10;
    assign l_n28 = result_n14;
    assign r_n26 = result_n15;
    assign result_n47 = l_n8;
    assign r_n27 = result_n17;
    assign l_n29 = result_n20;
    assign result_n48 = r_n8;
    assign l_n30 = result_n22;
    assign r_n28 = result_n23;
    assign result_n49 = l_n13;
    assign result_n50 = r_n12;
    assign result_n51 = l_n14;
    assign result_n52 = r_n13;
    assign result_n53 = l_n16;
    assign r_n29 = result_n31;
    assign result_n54 = l_n17;
    assign result_n55 = r_n15;
    assign result_n56 = l_n20;
    assign result_n57 = r_n18;
    assign result_n58 = l_n21;
    assign result_n59 = r_n19;
    assign result_n60 = l_n23;
    assign r_n30 = result_n39;
    assign result_n61 = l_n24;
    assign result_n62 = r_n21;
    assign output__ = _e_2400;
endmodule


module \ferisc::bits::reverse16  (
        input[15:0] v_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::bits::reverse16 )
    logic[15:0] \v ;
    assign \v  = v_i;
    (* src = "src/bits.spade:84,5" *)
    logic[15:0] _e_2407;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_24445;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_24475;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24519;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24574;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] \result ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24762;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24945;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25000;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25190;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_25366;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25410;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25465;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25654;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25836;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25891;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_26080;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n20;
    (* src = "src/bits.spade:84,5" *)
    logic[15:0] _e_2405;
    logic result_n21;
    logic result_n22;
    logic l_n12;
    logic result_n23;
    logic l_n13;
    logic result_n24;
    logic result_n25;
    logic result_n26;
    logic result_n27;
    logic r_n12;
    logic result_n28;
    logic result_n29;
    logic l_n14;
    logic r_n13;
    logic result_n30;
    logic r_n14;
    (* src = "src/bits.spade:84,5" *)
    
    \std::conv::impl#14::as_bits[2210]  \as_bits_0 (.self_i(\v ), .output__(_e_2407));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2261]  \split_at_0 (.self_i(_e_2407), .output__(_e_24445));
    assign \l  = _e_24445[15:8];
    assign \r  = _e_24445[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_1 (.self_i(\r ), .output__(_e_24475));
    assign l_n1 = _e_24475[7:4];
    assign r_n1 = _e_24475[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_2 (.self_i(r_n1), .output__(_e_24519));
    assign l_n2 = _e_24519[3:2];
    assign r_n2 = _e_24519[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_3 (.self_i(r_n2), .output__(_e_24574));
    assign l_n3 = _e_24574[1];
    assign r_n3 = _e_24574[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_0 (.self_i(r_n3), .other_i(l_n3), .output__(\result ));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_4 (.self_i(l_n2), .output__(_e_24762));
    assign result_n1 = _e_24762[1];
    assign r_n4 = _e_24762[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_1 (.self_i(r_n4), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_2 (.self_i(\result ), .other_i(result_n2), .output__(result_n3));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_5 (.self_i(l_n1), .output__(_e_24945));
    assign l_n4 = _e_24945[3:2];
    assign r_n5 = _e_24945[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_6 (.self_i(r_n5), .output__(_e_25000));
    assign result_n4 = _e_25000[1];
    assign r_n6 = _e_25000[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_3 (.self_i(r_n6), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_7 (.self_i(l_n4), .output__(_e_25190));
    assign l_n5 = _e_25190[1];
    assign r_n7 = _e_25190[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_4 (.self_i(r_n7), .other_i(l_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_5 (.self_i(result_n5), .other_i(result_n6), .output__(result_n7));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_6 (.self_i(result_n3), .other_i(result_n7), .output__(result_n8));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2277]  \split_at_8 (.self_i(\l ), .output__(_e_25366));
    assign l_n6 = _e_25366[7:4];
    assign r_n8 = _e_25366[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_9 (.self_i(r_n8), .output__(_e_25410));
    assign l_n7 = _e_25410[3:2];
    assign r_n9 = _e_25410[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_10 (.self_i(r_n9), .output__(_e_25465));
    assign l_n8 = _e_25465[1];
    assign result_n9 = _e_25465[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_7 (.self_i(result_n9), .other_i(l_n8), .output__(result_n10));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_11 (.self_i(l_n7), .output__(_e_25654));
    assign l_n9 = _e_25654[1];
    assign r_n10 = _e_25654[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_8 (.self_i(r_n10), .other_i(l_n9), .output__(result_n11));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_9 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2287]  \split_at_12 (.self_i(l_n6), .output__(_e_25836));
    assign l_n10 = _e_25836[3:2];
    assign r_n11 = _e_25836[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_13 (.self_i(r_n11), .output__(_e_25891));
    assign result_n13 = _e_25891[1];
    assign result_n14 = _e_25891[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_10 (.self_i(result_n14), .other_i(result_n13), .output__(result_n15));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2295]  \split_at_14 (.self_i(l_n10), .output__(_e_26080));
    assign l_n11 = _e_26080[1];
    assign result_n16 = _e_26080[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2297]  \concat_11 (.self_i(result_n16), .other_i(l_n11), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2289]  \concat_12 (.self_i(result_n15), .other_i(result_n17), .output__(result_n18));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2279]  \concat_13 (.self_i(result_n12), .other_i(result_n18), .output__(result_n19));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2263]  \concat_14 (.self_i(result_n8), .other_i(result_n19), .output__(result_n20));
    (* src = "src/bits.spade:84,5" *)
    
    \std::conv::impl#9::as_uint[2207]  \as_uint_0 (.self_i(result_n20), .output__(_e_2405));
    assign result_n21 = l_n3;
    assign result_n22 = r_n3;
    assign l_n12 = result_n1;
    assign result_n23 = r_n4;
    assign l_n13 = result_n4;
    assign result_n24 = r_n6;
    assign result_n25 = l_n5;
    assign result_n26 = r_n7;
    assign result_n27 = l_n8;
    assign r_n12 = result_n9;
    assign result_n28 = l_n9;
    assign result_n29 = r_n10;
    assign l_n14 = result_n13;
    assign r_n13 = result_n14;
    assign result_n30 = l_n11;
    assign r_n14 = result_n16;
    assign output__ = _e_2405;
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
    logic[15:0] _e_2414;
    (* src = "src/bits.spade:89,6" *)
    logic[15:0] _e_2412;
    localparam[15:0] _e_2416 = 1;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26241;
    logic[15:0] _e_2411;
    localparam[15:0] _e_2417 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26246;
    assign _e_2414 = {12'b0, \i };
    assign _e_2412 = \v  >> _e_2414;
    assign \lhs  = _e_2412;
    assign \rhs  = _e_2416;
    assign _e_26241 = \lhs  & \rhs ;
    assign _e_2411 = _e_26241;
    assign _e_26246 = _e_2411 == _e_2417;
    assign output__ = _e_26246;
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
    logic[7:0] _e_2423;
    (* src = "src/bits.spade:94,6" *)
    logic[7:0] _e_2421;
    localparam[7:0] _e_2425 = 1;
    logic[7:0] \lhs ;
    logic[7:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_26251;
    logic[7:0] _e_26250;
    localparam[7:0] _e_2426 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2419;
    assign _e_2423 = {5'b0, \i };
    assign _e_2421 = \v  >> _e_2423;
    assign \lhs  = _e_2421;
    assign \rhs  = _e_2425;
    assign _e_26251 = \lhs  & \rhs ;
    assign _e_26250 = _e_26251;
    assign _e_2419 = _e_26250 == _e_2426;
    assign output__ = _e_2419;
endmodule


module \ferisc::bits::onehot8  (
        input[2:0] i_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::bits::onehot8 )
    logic[2:0] \i ;
    assign \i  = i_i;
    localparam[7:0] _e_2429 = 1;
    logic[7:0] _e_2430;
    (* src = "src/bits.spade:99,5" *)
    logic[7:0] _e_2428;
    assign _e_2430 = {5'b0, \i };
    assign _e_2428 = _e_2429 << _e_2430;
    assign output__ = _e_2428;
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
    (* src = "src/bits.spade:104,24" *)
    logic[6:0] \sum ;
    localparam[6:0] _e_2440 = 32;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_26258;
    localparam[5:0] _e_2442 = 32;
    (* src = "src/bits.spade:108,9" *)
    logic[5:0] _e_2444;
    (* src = "src/bits.spade:105,5" *)
    logic[5:0] _e_2437;
    assign \sum  = \a  + \b ;
    assign _e_26258 = \sum  >= _e_2440;
    assign _e_2444 = \sum [5:0];
    assign _e_2437 = _e_26258 ? _e_2442 : _e_2444;
    assign output__ = _e_2437;
endmodule


module \ferisc::core::addr_ctrl  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_ctrl )
    localparam[6:0] _e_2447 = 32;
    assign output__ = _e_2447;
endmodule


module \ferisc::core::addr_fstat  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_fstat )
    localparam[6:0] _e_2449 = 33;
    assign output__ = _e_2449;
endmodule


module \ferisc::core::addr_irq  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_irq )
    localparam[6:0] _e_2451 = 34;
    assign output__ = _e_2451;
endmodule


module \ferisc::core::addr_irq_force  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_irq_force )
    localparam[6:0] _e_2453 = 35;
    assign output__ = _e_2453;
endmodule


module \ferisc::core::addr_padout  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_padout )
    localparam[6:0] _e_2455 = 36;
    assign output__ = _e_2455;
endmodule


module \ferisc::core::addr_padin  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_padin )
    localparam[6:0] _e_2457 = 37;
    assign output__ = _e_2457;
endmodule


module \ferisc::core::addr_id  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_id )
    localparam[6:0] _e_2459 = 38;
    assign output__ = _e_2459;
endmodule


module \ferisc::core::addr_fdebug  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_fdebug )
    localparam[6:0] _e_2461 = 39;
    assign output__ = _e_2461;
endmodule


module \ferisc::core::id_value  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::id_value )
    localparam[31:0] _e_2463 = 32'd1179779083;
    assign output__ = _e_2463;
endmodule


module \ferisc::core::addr_imem_page  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_imem_page )
    localparam[6:0] _e_2465 = 76;
    assign output__ = _e_2465;
endmodule


module \ferisc::core::reset_imem_page  (
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::core::reset_imem_page )
    localparam[7:0] _e_2467 = 240;
    assign output__ = _e_2467;
endmodule


module \ferisc::core::addr_host_cfg  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_host_cfg )
    localparam[6:0] _e_2469 = 77;
    assign output__ = _e_2469;
endmodule


module \ferisc::core::reset_execctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::reset_execctrl )
    localparam[31:0] _e_2471 = 32'd7936;
    assign output__ = _e_2471;
endmodule


module \ferisc::core::reset_shiftctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::reset_shiftctrl )
    localparam[31:0] _e_2473 = 32'd12;
    assign output__ = _e_2473;
endmodule


module \ferisc::core::thresh  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::core::thresh )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_2478 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2476;
    localparam[5:0] _e_2480 = 32;
    logic[5:0] _e_2482;
    (* src = "src/core.spade:29,5" *)
    logic[5:0] _e_2475;
    assign _e_2476 = \field  == _e_2478;
    assign _e_2482 = {1'b0, \field };
    assign _e_2475 = _e_2476 ? _e_2480 : _e_2482;
    assign output__ = _e_2475;
endmodule


module \ferisc::core::field[2255]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2255] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:33,11" *)
    logic[31:0] _e_2486;
    (* src = "src/core.spade:33,5" *)
    logic[1:0] _e_2485;
    assign _e_2486 = \v  >> \lsb ;
    assign _e_2485 = _e_2486[1:0];
    assign output__ = _e_2485;
endmodule


module \ferisc::core::field[2219]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2219] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:33,11" *)
    logic[31:0] _e_2486;
    (* src = "src/core.spade:33,5" *)
    logic[2:0] _e_2485;
    assign _e_2486 = \v  >> \lsb ;
    assign _e_2485 = _e_2486[2:0];
    assign output__ = _e_2485;
endmodule


module \ferisc::core::field[2217]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[3:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2217] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:33,11" *)
    logic[31:0] _e_2486;
    (* src = "src/core.spade:33,5" *)
    logic[3:0] _e_2485;
    assign _e_2486 = \v  >> \lsb ;
    assign _e_2485 = _e_2486[3:0];
    assign output__ = _e_2485;
endmodule


module \ferisc::core::field[2218]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[4:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2218] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:33,11" *)
    logic[31:0] _e_2486;
    (* src = "src/core.spade:33,5" *)
    logic[4:0] _e_2485;
    assign _e_2486 = \v  >> \lsb ;
    assign _e_2485 = _e_2486[4:0];
    assign output__ = _e_2485;
endmodule


module \ferisc::core::field[2216]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2216] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:33,11" *)
    logic[31:0] _e_2486;
    (* src = "src/core.spade:33,5" *)
    logic[7:0] _e_2485;
    assign _e_2486 = \v  >> \lsb ;
    assign _e_2485 = _e_2486[7:0];
    assign output__ = _e_2485;
endmodule


module \ferisc::core::crc_mask  (
        input[31:0] poly_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::crc_mask )
    logic[31:0] \poly ;
    assign \poly  = poly_i;
    localparam[31:0] _e_2494 = 32'd1;
    (* src = "src/core.spade:40,21" *)
    logic[31:0] _e_2492;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26265;
    logic[31:0] \m1 ;
    localparam[31:0] _e_2500 = 32'd2;
    (* src = "src/core.spade:41,19" *)
    logic[31:0] _e_2498;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26273;
    logic[31:0] \m2 ;
    localparam[31:0] _e_2506 = 32'd4;
    (* src = "src/core.spade:42,19" *)
    logic[31:0] _e_2504;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26281;
    logic[31:0] \m4 ;
    localparam[31:0] _e_2512 = 32'd8;
    (* src = "src/core.spade:43,19" *)
    logic[31:0] _e_2510;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26289;
    logic[31:0] \m8 ;
    localparam[31:0] _e_2518 = 32'd16;
    (* src = "src/core.spade:44,10" *)
    logic[31:0] _e_2516;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26297;
    logic[31:0] _e_26296;
    assign _e_2492 = \poly  << _e_2494;
    assign \lhs  = \poly ;
    assign \rhs  = _e_2492;
    assign _e_26265 = \lhs  | \rhs ;
    assign \m1  = _e_26265;
    assign _e_2498 = \m1  << _e_2500;
    assign lhs_n1 = \m1 ;
    assign rhs_n1 = _e_2498;
    assign _e_26273 = lhs_n1 | rhs_n1;
    assign \m2  = _e_26273;
    assign _e_2504 = \m2  << _e_2506;
    assign lhs_n2 = \m2 ;
    assign rhs_n2 = _e_2504;
    assign _e_26281 = lhs_n2 | rhs_n2;
    assign \m4  = _e_26281;
    assign _e_2510 = \m4  << _e_2512;
    assign lhs_n3 = \m4 ;
    assign rhs_n3 = _e_2510;
    assign _e_26289 = lhs_n3 | rhs_n3;
    assign \m8  = _e_26289;
    assign _e_2516 = \m8  << _e_2518;
    assign lhs_n4 = \m8 ;
    assign rhs_n4 = _e_2516;
    assign _e_26297 = lhs_n4 | rhs_n4;
    assign _e_26296 = _e_26297;
    assign output__ = _e_26296;
endmodule


module \ferisc::core::flag  (
        input[31:0] v_i,
        input[31:0] b_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::flag )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \b ;
    assign \b  = b_i;
    (* src = "src/core.spade:48,6" *)
    logic[31:0] _e_2522;
    localparam[31:0] _e_2525 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26305;
    logic[31:0] _e_2521;
    localparam[31:0] _e_2526 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2520;
    assign _e_2522 = \v  >> \b ;
    assign \lhs  = _e_2522;
    assign \rhs  = _e_2525;
    assign _e_26305 = \lhs  & \rhs ;
    assign _e_2521 = _e_26305;
    assign _e_2520 = _e_2521 == _e_2526;
    assign output__ = _e_2520;
endmodule


module \ferisc::core::decode_config  (
        input[31:0] clkdiv_i,
        input[31:0] execctrl_i,
        input[31:0] shiftctrl_i,
        input[31:0] pinctrl_i,
        input[31:0] codectrl_i,
        input[31:0] crcpoly_i,
        output[166:0] output__
    );
    `COCOTB_CODE( ferisc::core::decode_config )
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
    (* src = "src/core.spade:60,17" *)
    logic[15:0] _e_2529;
    localparam[31:0] _e_2533 = 32'd16;
    (* src = "src/core.spade:61,18" *)
    logic[7:0] _e_2531;
    localparam[31:0] _e_2536 = 32'd0;
    (* src = "src/core.spade:62,22" *)
    logic[7:0] _e_2534;
    localparam[31:0] _e_2539 = 32'd8;
    (* src = "src/core.spade:63,19" *)
    logic[7:0] _e_2537;
    localparam[31:0] _e_2542 = 32'd16;
    (* src = "src/core.spade:64,18" *)
    logic[3:0] _e_2540;
    localparam[31:0] _e_2545 = 32'd20;
    (* src = "src/core.spade:65,18" *)
    logic _e_2543;
    localparam[31:0] _e_2548 = 32'd21;
    (* src = "src/core.spade:66,23" *)
    logic _e_2546;
    localparam[31:0] _e_2551 = 32'd0;
    (* src = "src/core.spade:67,19" *)
    logic _e_2549;
    localparam[31:0] _e_2554 = 32'd1;
    (* src = "src/core.spade:68,19" *)
    logic _e_2552;
    localparam[31:0] _e_2557 = 32'd2;
    (* src = "src/core.spade:69,19" *)
    logic _e_2555;
    localparam[31:0] _e_2560 = 32'd3;
    (* src = "src/core.spade:70,20" *)
    logic _e_2558;
    localparam[31:0] _e_2564 = 32'd8;
    (* src = "src/core.spade:71,29" *)
    logic[4:0] _e_2562;
    (* src = "src/core.spade:71,22" *)
    logic[5:0] _e_2561;
    localparam[31:0] _e_2568 = 32'd16;
    (* src = "src/core.spade:72,29" *)
    logic[4:0] _e_2566;
    (* src = "src/core.spade:72,22" *)
    logic[5:0] _e_2565;
    localparam[31:0] _e_2571 = 32'd0;
    (* src = "src/core.spade:73,19" *)
    logic[3:0] _e_2569;
    localparam[31:0] _e_2574 = 32'd4;
    (* src = "src/core.spade:74,20" *)
    logic[4:0] _e_2572;
    localparam[31:0] _e_2577 = 32'd9;
    (* src = "src/core.spade:75,19" *)
    logic[3:0] _e_2575;
    localparam[31:0] _e_2580 = 32'd13;
    (* src = "src/core.spade:76,20" *)
    logic[2:0] _e_2578;
    localparam[31:0] _e_2583 = 32'd16;
    (* src = "src/core.spade:77,20" *)
    logic[3:0] _e_2581;
    localparam[31:0] _e_2586 = 32'd20;
    (* src = "src/core.spade:78,21" *)
    logic[2:0] _e_2584;
    localparam[31:0] _e_2589 = 32'd24;
    (* src = "src/core.spade:79,18" *)
    logic[3:0] _e_2587;
    localparam[31:0] _e_2592 = 32'd0;
    (* src = "src/core.spade:80,18" *)
    logic _e_2590;
    localparam[31:0] _e_2595 = 32'd1;
    (* src = "src/core.spade:81,18" *)
    logic _e_2593;
    localparam[31:0] _e_2598 = 32'd2;
    (* src = "src/core.spade:82,15" *)
    logic _e_2596;
    localparam[31:0] _e_2601 = 32'd3;
    (* src = "src/core.spade:83,21" *)
    logic _e_2599;
    localparam[31:0] _e_2604 = 32'd7;
    (* src = "src/core.spade:84,17" *)
    logic _e_2602;
    localparam[31:0] _e_2607 = 32'd13;
    (* src = "src/core.spade:85,21" *)
    logic _e_2605;
    localparam[31:0] _e_2610 = 32'd4;
    (* src = "src/core.spade:86,20" *)
    logic[2:0] _e_2608;
    localparam[31:0] _e_2613 = 32'd8;
    (* src = "src/core.spade:87,20" *)
    logic[4:0] _e_2611;
    (* src = "src/core.spade:91,19" *)
    logic[31:0] _e_2615;
    (* src = "src/core.spade:59,5" *)
    logic[166:0] _e_2528;
    assign _e_2529 = \clkdiv [15:0];
    (* src = "src/core.spade:61,18" *)
    
    \ferisc::core::field[2216]  \field_0 (.v_i(\clkdiv ), .lsb_i(_e_2533), .output__(_e_2531));
    (* src = "src/core.spade:62,22" *)
    
    \ferisc::core::field[2216]  \field_1 (.v_i(\execctrl ), .lsb_i(_e_2536), .output__(_e_2534));
    (* src = "src/core.spade:63,19" *)
    
    \ferisc::core::field[2216]  \field_2 (.v_i(\execctrl ), .lsb_i(_e_2539), .output__(_e_2537));
    (* src = "src/core.spade:64,18" *)
    
    \ferisc::core::field[2217]  \field_3 (.v_i(\execctrl ), .lsb_i(_e_2542), .output__(_e_2540));
    (* src = "src/core.spade:65,18" *)
    
    \ferisc::core::flag  \flag_0 (.v_i(\execctrl ), .b_i(_e_2545), .output__(_e_2543));
    (* src = "src/core.spade:66,23" *)
    
    \ferisc::core::flag  \flag_1 (.v_i(\execctrl ), .b_i(_e_2548), .output__(_e_2546));
    (* src = "src/core.spade:67,19" *)
    
    \ferisc::core::flag  \flag_2 (.v_i(\shiftctrl ), .b_i(_e_2551), .output__(_e_2549));
    (* src = "src/core.spade:68,19" *)
    
    \ferisc::core::flag  \flag_3 (.v_i(\shiftctrl ), .b_i(_e_2554), .output__(_e_2552));
    (* src = "src/core.spade:69,19" *)
    
    \ferisc::core::flag  \flag_4 (.v_i(\shiftctrl ), .b_i(_e_2557), .output__(_e_2555));
    (* src = "src/core.spade:70,20" *)
    
    \ferisc::core::flag  \flag_5 (.v_i(\shiftctrl ), .b_i(_e_2560), .output__(_e_2558));
    (* src = "src/core.spade:71,29" *)
    
    \ferisc::core::field[2218]  \field_4 (.v_i(\shiftctrl ), .lsb_i(_e_2564), .output__(_e_2562));
    (* src = "src/core.spade:71,22" *)
    
    \ferisc::core::thresh  \thresh_0 (.field_i(_e_2562), .output__(_e_2561));
    (* src = "src/core.spade:72,29" *)
    
    \ferisc::core::field[2218]  \field_5 (.v_i(\shiftctrl ), .lsb_i(_e_2568), .output__(_e_2566));
    (* src = "src/core.spade:72,22" *)
    
    \ferisc::core::thresh  \thresh_1 (.field_i(_e_2566), .output__(_e_2565));
    (* src = "src/core.spade:73,19" *)
    
    \ferisc::core::field[2217]  \field_6 (.v_i(\pinctrl ), .lsb_i(_e_2571), .output__(_e_2569));
    (* src = "src/core.spade:74,20" *)
    
    \ferisc::core::field[2218]  \field_7 (.v_i(\pinctrl ), .lsb_i(_e_2574), .output__(_e_2572));
    (* src = "src/core.spade:75,19" *)
    
    \ferisc::core::field[2217]  \field_8 (.v_i(\pinctrl ), .lsb_i(_e_2577), .output__(_e_2575));
    (* src = "src/core.spade:76,20" *)
    
    \ferisc::core::field[2219]  \field_9 (.v_i(\pinctrl ), .lsb_i(_e_2580), .output__(_e_2578));
    (* src = "src/core.spade:77,20" *)
    
    \ferisc::core::field[2217]  \field_10 (.v_i(\pinctrl ), .lsb_i(_e_2583), .output__(_e_2581));
    (* src = "src/core.spade:78,21" *)
    
    \ferisc::core::field[2219]  \field_11 (.v_i(\pinctrl ), .lsb_i(_e_2586), .output__(_e_2584));
    (* src = "src/core.spade:79,18" *)
    
    \ferisc::core::field[2217]  \field_12 (.v_i(\pinctrl ), .lsb_i(_e_2589), .output__(_e_2587));
    (* src = "src/core.spade:80,18" *)
    
    \ferisc::core::flag  \flag_6 (.v_i(\codectrl ), .b_i(_e_2592), .output__(_e_2590));
    (* src = "src/core.spade:81,18" *)
    
    \ferisc::core::flag  \flag_7 (.v_i(\codectrl ), .b_i(_e_2595), .output__(_e_2593));
    (* src = "src/core.spade:82,15" *)
    
    \ferisc::core::flag  \flag_8 (.v_i(\codectrl ), .b_i(_e_2598), .output__(_e_2596));
    (* src = "src/core.spade:83,21" *)
    
    \ferisc::core::flag  \flag_9 (.v_i(\codectrl ), .b_i(_e_2601), .output__(_e_2599));
    (* src = "src/core.spade:84,17" *)
    
    \ferisc::core::flag  \flag_10 (.v_i(\codectrl ), .b_i(_e_2604), .output__(_e_2602));
    (* src = "src/core.spade:85,21" *)
    
    \ferisc::core::flag  \flag_11 (.v_i(\codectrl ), .b_i(_e_2607), .output__(_e_2605));
    (* src = "src/core.spade:86,20" *)
    
    \ferisc::core::field[2219]  \field_13 (.v_i(\codectrl ), .lsb_i(_e_2610), .output__(_e_2608));
    (* src = "src/core.spade:87,20" *)
    
    \ferisc::core::field[2218]  \field_14 (.v_i(\codectrl ), .lsb_i(_e_2613), .output__(_e_2611));
    (* src = "src/core.spade:91,19" *)
    
    \ferisc::core::crc_mask  \crc_mask_0 (.poly_i(\crcpoly ), .output__(_e_2615));
    assign _e_2528 = {_e_2529, _e_2531, _e_2534, _e_2537, _e_2540, _e_2543, _e_2546, _e_2549, _e_2552, _e_2555, _e_2558, _e_2561, _e_2565, _e_2569, _e_2572, _e_2575, _e_2578, _e_2581, _e_2584, _e_2587, _e_2590, _e_2593, _e_2596, _e_2599, _e_2602, _e_2605, _e_2608, _e_2611, \crcpoly , _e_2615};
    assign output__ = _e_2528;
endmodule


module \ferisc::core::slot[2228]  (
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
        input[6:0] rd_addr_i,
        output[396:0] output__
    );
    `COCOTB_CODE( ferisc::core::slot[2228] )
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
    logic[6:0] \rd_addr ;
    assign \rd_addr  = rd_addr_i;
    logic[6:0] \n7 ;
    localparam[6:0] _e_2622 = 48;
    localparam[6:0] _e_2625 = 2;
    (* src = "src/core.spade:136,37" *)
    logic[6:0] _e_2623;
    (* src = "src/core.spade:136,29" *)
    logic[6:0] \cfg_base ;
    localparam[31:0] _e_2630 = 32'd0;
    (* src = "src/core.spade:138,23" *)
    logic[7:0] _e_2634;
    (* src = "src/core.spade:138,12" *)
    logic _e_2632;
    localparam[31:0] _e_2639 = 32'd16777215;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26315;
    logic[31:0] _e_2637;
    (* src = "src/core.spade:138,9" *)
    logic[31:0] _e_2631;
    (* src = "src/core.spade:137,14" *)
    reg[31:0] \clkdiv ;
    (* src = "src/core.spade:139,44" *)
    logic[31:0] _e_2645;
    localparam[6:0] _e_2652 = 1;
    (* src = "src/core.spade:140,28" *)
    logic[6:0] _e_2650;
    (* src = "src/core.spade:140,23" *)
    logic[7:0] _e_2649;
    (* src = "src/core.spade:140,12" *)
    logic _e_2647;
    localparam[31:0] _e_2656 = 32'd4194303;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26323;
    logic[31:0] _e_26322;
    (* src = "src/core.spade:140,9" *)
    logic[31:0] _e_2646;
    (* src = "src/core.spade:139,14" *)
    reg[31:0] \execctrl ;
    (* src = "src/core.spade:141,45" *)
    logic[31:0] _e_2662;
    localparam[6:0] _e_2669 = 2;
    (* src = "src/core.spade:142,28" *)
    logic[6:0] _e_2667;
    (* src = "src/core.spade:142,23" *)
    logic[7:0] _e_2666;
    (* src = "src/core.spade:142,12" *)
    logic _e_2664;
    localparam[31:0] _e_2673 = 32'd2039679;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26331;
    logic[31:0] _e_26330;
    (* src = "src/core.spade:142,9" *)
    logic[31:0] _e_2663;
    (* src = "src/core.spade:141,14" *)
    reg[31:0] \shiftctrl ;
    localparam[31:0] _e_2679 = 32'd0;
    localparam[6:0] _e_2686 = 3;
    (* src = "src/core.spade:144,28" *)
    logic[6:0] _e_2684;
    (* src = "src/core.spade:144,23" *)
    logic[7:0] _e_2683;
    (* src = "src/core.spade:144,12" *)
    logic _e_2681;
    localparam[31:0] _e_2690 = 32'd260046847;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26339;
    logic[31:0] _e_2688;
    (* src = "src/core.spade:144,9" *)
    logic[31:0] _e_2680;
    (* src = "src/core.spade:143,14" *)
    reg[31:0] \pinctrl ;
    localparam[31:0] _e_2696 = 32'd0;
    localparam[6:0] _e_2702 = 72;
    (* src = "src/core.spade:147,28" *)
    logic[6:0] _e_2701;
    (* src = "src/core.spade:147,23" *)
    logic[7:0] _e_2700;
    (* src = "src/core.spade:147,12" *)
    logic _e_2698;
    localparam[31:0] _e_2707 = 32'd16383;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26347;
    logic[31:0] _e_2705;
    (* src = "src/core.spade:147,9" *)
    logic[31:0] _e_2697;
    (* src = "src/core.spade:146,14" *)
    reg[31:0] \codectrl ;
    localparam[31:0] _e_2713 = 32'd79764919;
    localparam[6:0] _e_2719 = 80;
    (* src = "src/core.spade:151,28" *)
    logic[6:0] _e_2718;
    (* src = "src/core.spade:151,23" *)
    logic[7:0] _e_2717;
    (* src = "src/core.spade:151,12" *)
    logic _e_2715;
    (* src = "src/core.spade:151,9" *)
    logic[31:0] _e_2714;
    (* src = "src/core.spade:150,14" *)
    reg[31:0] \crcpoly ;
    localparam[6:0] _e_2730 = 68;
    (* src = "src/core.spade:155,41" *)
    logic[6:0] _e_2729;
    (* src = "src/core.spade:155,36" *)
    logic[7:0] _e_2728;
    (* src = "src/core.spade:155,25" *)
    logic _e_2726;
    (* src = "src/core.spade:155,60" *)
    logic[15:0] _e_2734;
    (* src = "src/core.spade:155,55" *)
    logic[16:0] _e_2733;
    (* src = "src/core.spade:155,85" *)
    logic[16:0] _e_2737;
    (* src = "src/core.spade:155,22" *)
    logic[16:0] \exec_write ;
    (* src = "src/core.spade:156,56" *)
    logic[16:0] _e_2742;
    (* src = "src/core.spade:158,13" *)
    logic[15:0] \i ;
    logic _e_6788;
    localparam[0:0] _e_6789 = 1;
    logic _e_6790;
    (* src = "src/core.spade:158,24" *)
    logic[16:0] _e_2747;
    logic _e_6792;
    (* src = "src/core.spade:159,24" *)
    logic _e_2752;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26354;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26355;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26353;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26352;
    (* src = "src/core.spade:159,56" *)
    logic[16:0] _e_2756;
    (* src = "src/core.spade:159,21" *)
    logic[16:0] _e_2750;
    (* src = "src/core.spade:157,9" *)
    logic[16:0] _e_2743;
    (* src = "src/core.spade:156,14" *)
    reg[16:0] \exec_pending ;
    localparam[31:0] _e_2761 = 32'd4;
    (* src = "src/core.spade:165,19" *)
    logic \tx_link ;
    localparam[31:0] _e_2765 = 32'd5;
    (* src = "src/core.spade:166,27" *)
    logic[1:0] \tx_src ;
    (* src = "src/core.spade:168,24" *)
    logic[32:0] _e_2773;
    (* src = "src/core.spade:168,47" *)
    logic[32:0] _e_2776;
    (* src = "src/core.spade:168,9" *)
    logic[32:0] _e_2770;
    localparam[6:0] _e_2782 = 40;
    (* src = "src/core.spade:169,31" *)
    logic[6:0] _e_2781;
    (* src = "src/core.spade:169,26" *)
    logic[7:0] _e_2780;
    (* src = "src/core.spade:169,15" *)
    logic _e_2778;
    (* src = "src/core.spade:170,9" *)
    logic[32:0] _e_2785;
    (* src = "src/core.spade:172,9" *)
    logic[32:0] _e_2788;
    (* src = "src/core.spade:169,12" *)
    logic[32:0] _e_2777;
    (* src = "src/core.spade:167,19" *)
    logic[32:0] \tx_push ;
    (* src = "src/core.spade:174,73" *)
    logic _e_2796;
    (* src = "src/core.spade:174,14" *)
    logic[33:0] \tx ;
    (* src = "src/core.spade:175,64" *)
    logic[32:0] _e_2804;
    (* src = "src/core.spade:175,14" *)
    logic[33:0] \rx ;
    (* src = "src/core.spade:177,15" *)
    logic[166:0] \cfg ;
    (* src = "src/core.spade:186,18" *)
    logic[31:0] _e_2828;
    (* src = "src/core.spade:187,19" *)
    logic _e_2830;
    (* src = "src/core.spade:188,18" *)
    logic _e_2832;
    (* src = "src/core.spade:178,41" *)
    logic[93:0] _e_2820;
    (* src = "src/core.spade:178,18" *)
    logic[133:0] \sm_out ;
    localparam[6:0] _e_2836 = 48;
    localparam[6:0] _e_2839 = 2;
    (* src = "src/core.spade:191,40" *)
    logic[6:0] _e_2837;
    (* src = "src/core.spade:191,32" *)
    logic[6:0] \cfg_base_rd ;
    localparam[6:0] _e_2845 = 44;
    (* src = "src/core.spade:192,28" *)
    logic[6:0] _e_2844;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26362;
    (* src = "src/core.spade:193,9" *)
    logic[31:0] _e_2848;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2851;
    localparam[6:0] _e_2861 = 1;
    (* src = "src/core.spade:196,26" *)
    logic[6:0] _e_2859;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26366;
    localparam[6:0] _e_2869 = 2;
    (* src = "src/core.spade:198,26" *)
    logic[6:0] _e_2867;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26368;
    localparam[6:0] _e_2877 = 3;
    (* src = "src/core.spade:200,26" *)
    logic[6:0] _e_2875;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2873;
    localparam[6:0] _e_2884 = 64;
    (* src = "src/core.spade:202,26" *)
    logic[6:0] _e_2883;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26372;
    (* src = "src/core.spade:203,14" *)
    logic[7:0] _e_2888;
    logic[31:0] _e_2887;
    localparam[6:0] _e_2894 = 72;
    (* src = "src/core.spade:204,26" *)
    logic[6:0] _e_2893;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26374;
    localparam[6:0] _e_2902 = 80;
    (* src = "src/core.spade:206,26" *)
    logic[6:0] _e_2901;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2899;
    localparam[31:0] _e_2907 = 32'd0;
    (* src = "src/core.spade:206,12" *)
    logic[31:0] _e_2898;
    (* src = "src/core.spade:204,12" *)
    logic[31:0] _e_2890;
    (* src = "src/core.spade:202,12" *)
    logic[31:0] _e_2880;
    (* src = "src/core.spade:200,12" *)
    logic[31:0] _e_2872;
    (* src = "src/core.spade:198,12" *)
    logic[31:0] _e_2864;
    (* src = "src/core.spade:196,12" *)
    logic[31:0] _e_2856;
    (* src = "src/core.spade:194,12" *)
    logic[31:0] _e_2850;
    (* src = "src/core.spade:192,14" *)
    logic[31:0] \rd ;
    (* src = "src/core.spade:212,5" *)
    logic[396:0] _e_2909;
    assign \n7  = {5'b0, \n };
    assign _e_2623 = \n7  << _e_2625;
    (* src = "src/core.spade:136,29" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_0 (.self_i(_e_2622), .rhs_i(_e_2623), .output__(\cfg_base ));
    assign _e_2634 = {1'd1, \cfg_base };
    (* src = "src/core.spade:138,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_2634), .output__(_e_2632));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_2639;
    assign _e_26315 = \lhs  & \rhs ;
    assign _e_2637 = _e_26315;
    assign _e_2631 = _e_2632 ? _e_2637 : \clkdiv ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \clkdiv  <= _e_2630;
        end
        else begin
            \clkdiv  <= _e_2631;
        end
    end
    (* src = "src/core.spade:139,44" *)
    
    \ferisc::core::reset_execctrl  \reset_execctrl_0 (.output__(_e_2645));
    (* src = "src/core.spade:140,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_1 (.self_i(\cfg_base ), .rhs_i(_e_2652), .output__(_e_2650));
    assign _e_2649 = {1'd1, _e_2650};
    (* src = "src/core.spade:140,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_2649), .output__(_e_2647));
    assign lhs_n1 = \wr_data ;
    assign rhs_n1 = _e_2656;
    assign _e_26323 = lhs_n1 & rhs_n1;
    assign _e_26322 = _e_26323;
    assign _e_2646 = _e_2647 ? _e_26322 : \execctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \execctrl  <= _e_2645;
        end
        else begin
            \execctrl  <= _e_2646;
        end
    end
    (* src = "src/core.spade:141,45" *)
    
    \ferisc::core::reset_shiftctrl  \reset_shiftctrl_0 (.output__(_e_2662));
    (* src = "src/core.spade:142,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_2 (.self_i(\cfg_base ), .rhs_i(_e_2669), .output__(_e_2667));
    assign _e_2666 = {1'd1, _e_2667};
    (* src = "src/core.spade:142,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_2666), .output__(_e_2664));
    assign lhs_n2 = \wr_data ;
    assign rhs_n2 = _e_2673;
    assign _e_26331 = lhs_n2 & rhs_n2;
    assign _e_26330 = _e_26331;
    assign _e_2663 = _e_2664 ? _e_26330 : \shiftctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \shiftctrl  <= _e_2662;
        end
        else begin
            \shiftctrl  <= _e_2663;
        end
    end
    (* src = "src/core.spade:144,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_3 (.self_i(\cfg_base ), .rhs_i(_e_2686), .output__(_e_2684));
    assign _e_2683 = {1'd1, _e_2684};
    (* src = "src/core.spade:144,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_3 (.self_i(\wr_addr ), .rhs_i(_e_2683), .output__(_e_2681));
    assign lhs_n3 = \wr_data ;
    assign rhs_n3 = _e_2690;
    assign _e_26339 = lhs_n3 & rhs_n3;
    assign _e_2688 = _e_26339;
    assign _e_2680 = _e_2681 ? _e_2688 : \pinctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pinctrl  <= _e_2679;
        end
        else begin
            \pinctrl  <= _e_2680;
        end
    end
    (* src = "src/core.spade:147,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_4 (.self_i(_e_2702), .rhs_i(\n7 ), .output__(_e_2701));
    assign _e_2700 = {1'd1, _e_2701};
    (* src = "src/core.spade:147,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_4 (.self_i(\wr_addr ), .rhs_i(_e_2700), .output__(_e_2698));
    assign lhs_n4 = \wr_data ;
    assign rhs_n4 = _e_2707;
    assign _e_26347 = lhs_n4 & rhs_n4;
    assign _e_2705 = _e_26347;
    assign _e_2697 = _e_2698 ? _e_2705 : \codectrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \codectrl  <= _e_2696;
        end
        else begin
            \codectrl  <= _e_2697;
        end
    end
    (* src = "src/core.spade:151,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_5 (.self_i(_e_2719), .rhs_i(\n7 ), .output__(_e_2718));
    assign _e_2717 = {1'd1, _e_2718};
    (* src = "src/core.spade:151,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_5 (.self_i(\wr_addr ), .rhs_i(_e_2717), .output__(_e_2715));
    assign _e_2714 = _e_2715 ? \wr_data  : \crcpoly ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crcpoly  <= _e_2713;
        end
        else begin
            \crcpoly  <= _e_2714;
        end
    end
    (* src = "src/core.spade:155,41" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_6 (.self_i(_e_2730), .rhs_i(\n7 ), .output__(_e_2729));
    assign _e_2728 = {1'd1, _e_2729};
    (* src = "src/core.spade:155,25" *)
    
    \std::option::impl#42::eq[2223]  \eq_6 (.self_i(\wr_addr ), .rhs_i(_e_2728), .output__(_e_2726));
    assign _e_2734 = \wr_data [15:0];
    assign _e_2733 = {1'd1, _e_2734};
    assign _e_2737 = {1'd0, 16'bX};
    assign \exec_write  = _e_2726 ? _e_2733 : _e_2737;
    assign _e_2742 = {1'd0, 16'bX};
    assign \i  = \exec_write [15:0];
    assign _e_6788 = \exec_write [16] == 1'd1;
    assign _e_6790 = _e_6788 && _e_6789;
    assign _e_2747 = {1'd1, \i };
    assign _e_6792 = \exec_write [16] == 1'd0;
    assign _e_2752 = \sm_out [3];
    assign _e_26354 = {_e_2752};
    assign _e_26355 = {\restart };
    assign _e_26353 = _e_26354 | _e_26355;
    assign _e_26352 = _e_26353;
    assign _e_2756 = {1'd0, 16'bX};
    assign _e_2750 = _e_26352 ? _e_2756 : \exec_pending ;
    always_comb begin
        priority casez ({_e_6790, _e_6792})
            2'b1?: _e_2743 = _e_2747;
            2'b01: _e_2743 = _e_2750;
            2'b?: _e_2743 = 17'dx;
        endcase
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \exec_pending  <= _e_2742;
        end
        else begin
            \exec_pending  <= _e_2743;
        end
    end
    (* src = "src/core.spade:165,19" *)
    
    \ferisc::core::flag  \flag_0 (.v_i(\shiftctrl ), .b_i(_e_2761), .output__(\tx_link ));
    (* src = "src/core.spade:166,27" *)
    
    \ferisc::core::field[2255]  \field_0 (.v_i(\shiftctrl ), .lsb_i(_e_2765), .output__(\tx_src ));
    assign _e_2773 = {1'd1, \wr_data };
    assign _e_2776 = {1'd0, 32'bX};
    assign _e_2770 = \link_take  ? _e_2773 : _e_2776;
    (* src = "src/core.spade:169,31" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_7 (.self_i(_e_2782), .rhs_i(\n7 ), .output__(_e_2781));
    assign _e_2780 = {1'd1, _e_2781};
    (* src = "src/core.spade:169,15" *)
    
    \std::option::impl#42::eq[2223]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_2780), .output__(_e_2778));
    assign _e_2785 = {1'd1, \wr_data };
    assign _e_2788 = {1'd0, 32'bX};
    assign _e_2777 = _e_2778 ? _e_2785 : _e_2788;
    assign \tx_push  = \tx_link  ? _e_2770 : _e_2777;
    assign _e_2796 = \sm_out [53];
    (* src = "src/core.spade:174,14" *)
    
    \ferisc::fifo::fifo_held[2256]  \fifo_held_0 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(\tx_push ), .pop_i(_e_2796), .output__(\tx ));
    assign _e_2804 = \sm_out [52:20];
    (* src = "src/core.spade:175,14" *)
    
    \ferisc::fifo::fifo_held[2256]  \fifo_held_1 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(_e_2804), .pop_i(\rx_pop ), .output__(\rx ));
    (* src = "src/core.spade:177,15" *)
    
    \ferisc::core::decode_config  \decode_config_0 (.clkdiv_i(\clkdiv ), .execctrl_i(\execctrl ), .shiftctrl_i(\shiftctrl ), .pinctrl_i(\pinctrl ), .codectrl_i(\codectrl ), .crcpoly_i(\crcpoly ), .output__(\cfg ));
    assign _e_2828 = \tx [33:2];
    assign _e_2830 = \tx [1];
    assign _e_2832 = \rx [0];
    assign _e_2820 = {\enable , \restart , \fetched , \hold , \exec_pending , \in_vec , \irq , _e_2828, _e_2830, _e_2832};
    (* src = "src/core.spade:178,18" *)
    
    \ferisc::sm::sm  \sm_0 (.clk_i(\clk ), .rst_i(\rst ), .cfg_i(\cfg ), .i_i(_e_2820), .output__(\sm_out ));
    assign _e_2837 = \n7  << _e_2839;
    (* src = "src/core.spade:191,32" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_8 (.self_i(_e_2836), .rhs_i(_e_2837), .output__(\cfg_base_rd ));
    (* src = "src/core.spade:192,28" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_9 (.self_i(_e_2845), .rhs_i(\n7 ), .output__(_e_2844));
    assign _e_26362 = \rd_addr  == _e_2844;
    (* src = "src/core.spade:193,9" *)
    
    \ferisc::core::rx_word  \rx_word_0 (.f_i(\rx ), .output__(_e_2848));
    assign _e_2851 = \rd_addr  == \cfg_base_rd ;
    (* src = "src/core.spade:196,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_10 (.self_i(\cfg_base_rd ), .rhs_i(_e_2861), .output__(_e_2859));
    assign _e_26366 = \rd_addr  == _e_2859;
    (* src = "src/core.spade:198,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_11 (.self_i(\cfg_base_rd ), .rhs_i(_e_2869), .output__(_e_2867));
    assign _e_26368 = \rd_addr  == _e_2867;
    (* src = "src/core.spade:200,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_12 (.self_i(\cfg_base_rd ), .rhs_i(_e_2877), .output__(_e_2875));
    assign _e_2873 = \rd_addr  == _e_2875;
    (* src = "src/core.spade:202,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_13 (.self_i(_e_2884), .rhs_i(\n7 ), .output__(_e_2883));
    assign _e_26372 = \rd_addr  == _e_2883;
    assign _e_2888 = \sm_out [133:126];
    assign _e_2887 = {24'b0, _e_2888};
    (* src = "src/core.spade:204,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_14 (.self_i(_e_2894), .rhs_i(\n7 ), .output__(_e_2893));
    assign _e_26374 = \rd_addr  == _e_2893;
    (* src = "src/core.spade:206,26" *)
    
    \core::ops::impl#79::wrapping_add[2197]  \wrapping_add_15 (.self_i(_e_2902), .rhs_i(\n7 ), .output__(_e_2901));
    assign _e_2899 = \rd_addr  == _e_2901;
    assign _e_2898 = _e_2899 ? \crcpoly  : _e_2907;
    assign _e_2890 = _e_26374 ? \codectrl  : _e_2898;
    assign _e_2880 = _e_26372 ? _e_2887 : _e_2890;
    assign _e_2872 = _e_2873 ? \pinctrl  : _e_2880;
    assign _e_2864 = _e_26368 ? \shiftctrl  : _e_2872;
    assign _e_2856 = _e_26366 ? \execctrl  : _e_2864;
    assign _e_2850 = _e_2851 ? \clkdiv  : _e_2856;
    assign \rd  = _e_26362 ? _e_2848 : _e_2850;
    assign _e_2909 = {\sm_out , \tx , \rx , \clkdiv , \execctrl , \shiftctrl , \pinctrl , \codectrl , \rd , \tx_link , \tx_src };
    assign output__ = _e_2909;
endmodule


module \ferisc::core::merge  (
        input[15:0] v_i,
        input[15:0] mask_i,
        input[15:0] val_i,
        output[15:0] output__
    );
    `COCOTB_CODE( ferisc::core::merge )
    logic[15:0] \v ;
    assign \v  = v_i;
    logic[15:0] \mask ;
    assign \mask  = mask_i;
    logic[15:0] \val ;
    assign \val  = val_i;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_26380;
    logic[15:0] _e_26379;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26387;
    logic[15:0] _e_2923;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26395;
    logic[15:0] _e_2927;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26403;
    logic[15:0] _e_2922;
    assign \bits  = \mask ;
    assign _e_26380 = ~\bits ;
    assign _e_26379 = _e_26380;
    assign \lhs  = \v ;
    assign \rhs  = _e_26379;
    assign _e_26387 = \lhs  & \rhs ;
    assign _e_2923 = _e_26387;
    assign lhs_n1 = \val ;
    assign rhs_n1 = \mask ;
    assign _e_26395 = lhs_n1 & rhs_n1;
    assign _e_2927 = _e_26395;
    assign lhs_n2 = _e_2923;
    assign rhs_n2 = _e_2927;
    assign _e_26403 = lhs_n2 | rhs_n2;
    assign _e_2922 = _e_26403;
    assign output__ = _e_2922;
endmodule


module \ferisc::core::combine  (
        input[15:0] lo_mask_i,
        input[15:0] lo_val_i,
        input[15:0] hi_mask_i,
        input[15:0] hi_val_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::combine )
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
    logic[15:0] _e_26411;
    logic[15:0] _e_2932;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26419;
    logic[15:0] _e_26418;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_26426;
    logic[15:0] _e_2940;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26433;
    logic[15:0] _e_26432;
    logic[15:0] lhs_n3;
    logic[15:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26441;
    logic[15:0] _e_2942;
    logic[15:0] lhs_n4;
    logic[15:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26449;
    logic[15:0] _e_2935;
    (* src = "src/core.spade:231,5" *)
    logic[31:0] _e_2931;
    assign \lhs  = \lo_mask ;
    assign \rhs  = \hi_mask ;
    assign _e_26411 = \lhs  | \rhs ;
    assign _e_2932 = _e_26411;
    assign lhs_n1 = \lo_val ;
    assign rhs_n1 = \lo_mask ;
    assign _e_26419 = lhs_n1 & rhs_n1;
    assign _e_26418 = _e_26419;
    assign \bits  = \hi_mask ;
    assign _e_26426 = ~\bits ;
    assign _e_2940 = _e_26426;
    assign lhs_n2 = _e_26418;
    assign rhs_n2 = _e_2940;
    assign _e_26433 = lhs_n2 & rhs_n2;
    assign _e_26432 = _e_26433;
    assign lhs_n3 = \hi_val ;
    assign rhs_n3 = \hi_mask ;
    assign _e_26441 = lhs_n3 & rhs_n3;
    assign _e_2942 = _e_26441;
    assign lhs_n4 = _e_26432;
    assign rhs_n4 = _e_2942;
    assign _e_26449 = lhs_n4 | rhs_n4;
    assign _e_2935 = _e_26449;
    assign _e_2931 = {_e_2932, _e_2935};
    assign output__ = _e_2931;
endmodule


module \ferisc::core::bit_at  (
        input v_i,
        input[31:0] s_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::bit_at )
    logic \v ;
    assign \v  = v_i;
    logic[31:0] \s ;
    assign \s  = s_i;
    localparam[31:0] _e_2950 = 32'd1;
    (* src = "src/core.spade:235,12" *)
    logic[31:0] _e_2949;
    localparam[31:0] _e_2953 = 32'd0;
    (* src = "src/core.spade:235,5" *)
    logic[31:0] _e_2946;
    assign _e_2949 = _e_2950 << \s ;
    assign _e_2946 = \v  ? _e_2949 : _e_2953;
    assign output__ = _e_2946;
endmodule


module \ferisc::core::rx_word  (
        input[33:0] f_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::rx_word )
    logic[33:0] \f ;
    assign \f  = f_i;
    (* src = "src/core.spade:239,8" *)
    logic _e_2956;
    localparam[31:0] _e_2959 = 32'd0;
    (* src = "src/core.spade:239,32" *)
    logic[31:0] _e_2961;
    (* src = "src/core.spade:239,5" *)
    logic[31:0] _e_2955;
    assign _e_2956 = \f [1];
    assign _e_2961 = \f [33:2];
    assign _e_2955 = _e_2956 ? _e_2959 : _e_2961;
    assign output__ = _e_2955;
endmodule


module \ferisc::core::link_from  (
        input[396:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link_from )
    logic[396:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core.spade:244,5" *)
    logic _e_2965;
    (* src = "src/core.spade:244,18" *)
    logic[1:0] _e_2968;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2967;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26458;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26459;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26457;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26456;
    assign _e_2965 = \s [2];
    assign _e_2968 = \s [1:0];
    assign _e_2967 = _e_2968 == \m ;
    assign _e_26458 = {_e_2965};
    assign _e_26459 = {_e_2967};
    assign _e_26457 = _e_26458 & _e_26459;
    assign _e_26456 = _e_26457;
    assign output__ = _e_26456;
endmodule


module \ferisc::core::link_room  (
        input[396:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link_room )
    logic[396:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core.spade:249,6" *)
    logic _e_2974;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26468;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26467;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26466;
    (* src = "src/core.spade:249,26" *)
    logic[33:0] _e_2979;
    (* src = "src/core.spade:249,26" *)
    logic _e_2978;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26476;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26475;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2977;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26484;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26485;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26483;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26482;
    (* src = "src/core.spade:249,6" *)
    
    \ferisc::core::link_from  \link_from_0 (.s_i(\s ), .m_i(\m ), .output__(_e_2974));
    assign _e_26468 = {_e_2974};
    assign _e_26467 = ~_e_26468;
    assign _e_26466 = _e_26467;
    assign _e_2979 = \s [262:229];
    assign _e_2978 = _e_2979[0];
    assign _e_26476 = {_e_2978};
    assign _e_26475 = ~_e_26476;
    assign _e_2977 = _e_26475;
    assign _e_26484 = {_e_26466};
    assign _e_26485 = {_e_2977};
    assign _e_26483 = _e_26484 | _e_26485;
    assign _e_26482 = _e_26483;
    assign output__ = _e_26482;
endmodule


module \ferisc::core::rx_link  (
        input[1:0] m_i,
        input turn_i,
        input[33:0] rx_i,
        input[396:0] s0_i,
        input[396:0] s1_i,
        input[396:0] s2_i,
        input[396:0] s3_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::core::rx_link )
    logic[1:0] \m ;
    assign \m  = m_i;
    logic \turn ;
    assign \turn  = turn_i;
    logic[33:0] \rx ;
    assign \rx  = rx_i;
    logic[396:0] \s0 ;
    assign \s0  = s0_i;
    logic[396:0] \s1 ;
    assign \s1  = s1_i;
    logic[396:0] \s2 ;
    assign \s2  = s2_i;
    logic[396:0] \s3 ;
    assign \s3  = s3_i;
    (* src = "src/core.spade:265,18" *)
    logic _e_2985;
    (* src = "src/core.spade:265,38" *)
    logic _e_2988;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26494;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26495;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26493;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26492;
    (* src = "src/core.spade:265,58" *)
    logic _e_2991;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26504;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26505;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26503;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26502;
    (* src = "src/core.spade:265,78" *)
    logic _e_2994;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26514;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26515;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26513;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \linked ;
    (* src = "src/core.spade:266,16" *)
    logic _e_3001;
    (* src = "src/core.spade:266,36" *)
    logic _e_3004;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26524;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26525;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26523;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3000;
    (* src = "src/core.spade:266,56" *)
    logic _e_3007;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26534;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26535;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26533;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2999;
    (* src = "src/core.spade:266,76" *)
    logic _e_3010;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26544;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26545;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26543;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \room ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26554;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26555;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26553;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26552;
    (* src = "src/core.spade:267,46" *)
    logic _e_3022;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26564;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26563;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26562;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26572;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26573;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26571;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3017;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26582;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26583;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26581;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3016;
    (* src = "src/core.spade:267,5" *)
    logic[1:0] _e_3014;
    (* src = "src/core.spade:265,18" *)
    
    \ferisc::core::link_from  \link_from_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_2985));
    (* src = "src/core.spade:265,38" *)
    
    \ferisc::core::link_from  \link_from_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_2988));
    assign _e_26494 = {_e_2985};
    assign _e_26495 = {_e_2988};
    assign _e_26493 = _e_26494 | _e_26495;
    assign _e_26492 = _e_26493;
    (* src = "src/core.spade:265,58" *)
    
    \ferisc::core::link_from  \link_from_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_2991));
    assign _e_26504 = {_e_26492};
    assign _e_26505 = {_e_2991};
    assign _e_26503 = _e_26504 | _e_26505;
    assign _e_26502 = _e_26503;
    (* src = "src/core.spade:265,78" *)
    
    \ferisc::core::link_from  \link_from_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_2994));
    assign _e_26514 = {_e_26502};
    assign _e_26515 = {_e_2994};
    assign _e_26513 = _e_26514 | _e_26515;
    assign \linked  = _e_26513;
    (* src = "src/core.spade:266,16" *)
    
    \ferisc::core::link_room  \link_room_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_3001));
    (* src = "src/core.spade:266,36" *)
    
    \ferisc::core::link_room  \link_room_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_3004));
    assign _e_26524 = {_e_3001};
    assign _e_26525 = {_e_3004};
    assign _e_26523 = _e_26524 & _e_26525;
    assign _e_3000 = _e_26523;
    (* src = "src/core.spade:266,56" *)
    
    \ferisc::core::link_room  \link_room_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_3007));
    assign _e_26534 = {_e_3000};
    assign _e_26535 = {_e_3007};
    assign _e_26533 = _e_26534 & _e_26535;
    assign _e_2999 = _e_26533;
    (* src = "src/core.spade:266,76" *)
    
    \ferisc::core::link_room  \link_room_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_3010));
    assign _e_26544 = {_e_2999};
    assign _e_26545 = {_e_3010};
    assign _e_26543 = _e_26544 & _e_26545;
    assign \room  = _e_26543;
    assign _e_26554 = {\turn };
    assign _e_26555 = {\linked };
    assign _e_26553 = _e_26554 & _e_26555;
    assign _e_26552 = _e_26553;
    assign _e_3022 = \rx [1];
    assign _e_26564 = {_e_3022};
    assign _e_26563 = ~_e_26564;
    assign _e_26562 = _e_26563;
    assign _e_26572 = {_e_26552};
    assign _e_26573 = {_e_26562};
    assign _e_26571 = _e_26572 & _e_26573;
    assign _e_3017 = _e_26571;
    assign _e_26582 = {_e_3017};
    assign _e_26583 = {\room };
    assign _e_26581 = _e_26582 & _e_26583;
    assign _e_3016 = _e_26581;
    assign _e_3014 = {\linked , _e_3016};
    assign output__ = _e_3014;
endmodule


module \ferisc::core::tx_link_take  (
        input[396:0] s_i,
        input[1:0] l0_i,
        input[1:0] l1_i,
        input[1:0] l2_i,
        input[1:0] l3_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::tx_link_take )
    logic[396:0] \s ;
    assign \s  = s_i;
    logic[1:0] \l0 ;
    assign \l0  = l0_i;
    logic[1:0] \l1 ;
    assign \l1  = l1_i;
    logic[1:0] \l2 ;
    assign \l2  = l2_i;
    logic[1:0] \l3 ;
    assign \l3  = l3_i;
    (* src = "src/core.spade:273,5" *)
    logic _e_3027;
    (* src = "src/core.spade:273,24" *)
    logic[1:0] \_ ;
    localparam[1:0] _e_6534 = 0;
    logic _e_6533;
    (* src = "src/core.spade:273,40" *)
    logic _e_3033;
    localparam[1:0] _e_6536 = 1;
    logic _e_6535;
    (* src = "src/core.spade:273,54" *)
    logic _e_3036;
    localparam[1:0] _e_6538 = 2;
    logic _e_6537;
    (* src = "src/core.spade:273,68" *)
    logic _e_3039;
    localparam[0:0] _e_6539 = 1;
    (* src = "src/core.spade:273,82" *)
    logic _e_3042;
    (* src = "src/core.spade:273,18" *)
    logic _e_3029;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26592;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26593;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26591;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3026;
    assign _e_3027 = \s [2];
    assign \_  = \s [1:0];
    assign _e_6533 = \_  == _e_6534;
    assign _e_3033 = \l0 [0];
    assign _e_6535 = \_  == _e_6536;
    assign _e_3036 = \l1 [0];
    assign _e_6537 = \_  == _e_6538;
    assign _e_3039 = \l2 [0];
    assign _e_3042 = \l3 [0];
    always_comb begin
        priority casez ({_e_6533, _e_6535, _e_6537, _e_6539})
            4'b1???: _e_3029 = _e_3033;
            4'b01??: _e_3029 = _e_3036;
            4'b001?: _e_3029 = _e_3039;
            4'b0001: _e_3029 = _e_3042;
            4'b?: _e_3029 = 1'dx;
        endcase
    end
    assign _e_26592 = {_e_3027};
    assign _e_26593 = {_e_3029};
    assign _e_26591 = _e_26592 & _e_26593;
    assign _e_3026 = _e_26591;
    assign output__ = _e_3026;
endmodule


module \ferisc::core::rx_pop  (
        input[1:0] l_i,
        input host_pop_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::rx_pop )
    logic[1:0] \l ;
    assign \l  = l_i;
    logic \host_pop ;
    assign \host_pop  = host_pop_i;
    (* src = "src/core.spade:279,8" *)
    logic _e_3046;
    (* src = "src/core.spade:279,19" *)
    logic _e_3049;
    (* src = "src/core.spade:279,5" *)
    logic _e_3045;
    assign _e_3046 = \l [1];
    assign _e_3049 = \l [0];
    assign _e_3045 = _e_3046 ? _e_3049 : \host_pop ;
    assign output__ = _e_3045;
endmodule


module \ferisc::core::bit4  (
        input[3:0] v_i,
        input[31:0] i_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::bit4 )
    logic[3:0] \v ;
    assign \v  = v_i;
    logic[31:0] \i ;
    assign \i  = i_i;
    logic[31:0] _e_3057;
    (* src = "src/core.spade:283,6" *)
    logic[31:0] _e_3056;
    localparam[31:0] _e_3060 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26603;
    logic[31:0] _e_26602;
    localparam[31:0] _e_3061 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26608;
    assign _e_3057 = {28'b0, \v };
    assign _e_3056 = _e_3057 >> \i ;
    assign \lhs  = _e_3056;
    assign \rhs  = _e_3060;
    assign _e_26603 = \lhs  & \rhs ;
    assign _e_26602 = _e_26603;
    assign _e_26608 = _e_26602 == _e_3061;
    assign output__ = _e_26608;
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
    (* src = "src/core.spade:297,17" *)
    logic[39:0] \write ;
    (* src = "src/core.spade:298,33" *)
    logic[38:0] _e_3070;
    (* src = "src/core.spade:298,38" *)
    logic[6:0] \a ;
    (* src = "src/core.spade:298,38" *)
    logic[31:0] \_ ;
    logic _e_6541;
    localparam[0:0] _e_6543 = 1;
    localparam[0:0] _e_6544 = 1;
    logic _e_6545;
    logic _e_6546;
    (* src = "src/core.spade:298,49" *)
    logic[7:0] _e_3072;
    logic _e_6548;
    (* src = "src/core.spade:298,66" *)
    logic[7:0] _e_3075;
    (* src = "src/core.spade:298,19" *)
    logic[7:0] \wr_addr ;
    (* src = "src/core.spade:299,33" *)
    logic[38:0] _e_3081;
    (* src = "src/core.spade:299,38" *)
    logic[6:0] __n1;
    (* src = "src/core.spade:299,38" *)
    logic[31:0] \d ;
    logic _e_6550;
    localparam[0:0] _e_6552 = 1;
    localparam[0:0] _e_6553 = 1;
    logic _e_6554;
    logic _e_6555;
    logic _e_6557;
    localparam[31:0] _e_3085 = 32'd0;
    (* src = "src/core.spade:299,19" *)
    logic[31:0] \wr_data ;
    localparam[31:0] _e_3090 = 32'd0;
    (* src = "src/core.spade:308,28" *)
    logic[6:0] _e_3095;
    (* src = "src/core.spade:308,23" *)
    logic[7:0] _e_3094;
    (* src = "src/core.spade:308,12" *)
    logic _e_3092;
    localparam[31:0] _e_3099 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26613;
    logic[31:0] _e_3097;
    (* src = "src/core.spade:308,9" *)
    logic[31:0] _e_3091;
    (* src = "src/core.spade:307,14" *)
    reg[31:0] \host_cfg ;
    localparam[31:0] _e_3104 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \quad ;
    (* src = "src/core.spade:311,44" *)
    logic[7:0] _e_3109;
    (* src = "src/core.spade:312,28" *)
    logic[6:0] _e_3114;
    (* src = "src/core.spade:312,23" *)
    logic[7:0] _e_3113;
    (* src = "src/core.spade:312,12" *)
    logic _e_3111;
    (* src = "src/core.spade:312,48" *)
    logic[7:0] _e_3116;
    (* src = "src/core.spade:312,9" *)
    logic[7:0] _e_3110;
    (* src = "src/core.spade:311,14" *)
    reg[7:0] \imem_page ;
    (* src = "src/core.spade:313,25" *)
    logic[2:0] \page ;
    localparam[7:0] _e_3126 = 4;
    (* src = "src/core.spade:314,36" *)
    logic[7:0] _e_3124;
    (* src = "src/core.spade:314,30" *)
    logic[3:0] \imem_mask ;
    localparam[31:0] _e_3131 = 32'd0;
    (* src = "src/core.spade:315,29" *)
    logic _e_3129;
    localparam[1:0] _e_3133 = 0;
    localparam[31:0] _e_3137 = 32'd1;
    (* src = "src/core.spade:316,17" *)
    logic _e_3135;
    localparam[1:0] _e_3139 = 1;
    localparam[31:0] _e_3143 = 32'd2;
    (* src = "src/core.spade:317,17" *)
    logic _e_3141;
    localparam[1:0] _e_3145 = 2;
    localparam[31:0] _e_3149 = 32'd3;
    (* src = "src/core.spade:318,17" *)
    logic _e_3147;
    localparam[1:0] _e_3151 = 3;
    localparam[1:0] _e_3153 = 0;
    (* src = "src/core.spade:318,14" *)
    logic[1:0] _e_3146;
    (* src = "src/core.spade:317,14" *)
    logic[1:0] _e_3140;
    (* src = "src/core.spade:316,14" *)
    logic[1:0] _e_3134;
    (* src = "src/core.spade:315,26" *)
    logic[1:0] \rd_sm ;
    (* src = "src/core.spade:320,35" *)
    logic[6:0] a_n1;
    logic _e_6559;
    localparam[0:0] _e_6560 = 1;
    logic _e_6561;
    localparam[6:0] _e_3161 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_26620;
    logic _e_6563;
    localparam[0:0] _e_3163 = 0;
    (* src = "src/core.spade:320,19" *)
    logic \imem_wr ;
    (* src = "src/core.spade:321,30" *)
    logic[7:0] _e_3169;
    (* src = "src/core.spade:321,46" *)
    logic[6:0] a_n2;
    logic _e_6565;
    localparam[0:0] _e_6566 = 1;
    logic _e_6567;
    localparam[6:0] _e_3173 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_26622;
    (* src = "src/core.spade:321,71" *)
    logic[7:0] _e_3175;
    (* src = "src/core.spade:321,88" *)
    logic[7:0] _e_3178;
    (* src = "src/core.spade:321,57" *)
    logic[7:0] _e_3170;
    logic _e_6569;
    (* src = "src/core.spade:321,104" *)
    logic[7:0] _e_3180;
    (* src = "src/core.spade:321,24" *)
    logic[7:0] \imem_rd_addr ;
    (* src = "src/core.spade:323,9" *)
    logic[6:0] a_n3;
    logic _e_6571;
    localparam[0:0] _e_6572 = 1;
    logic _e_6573;
    (* src = "src/core.spade:323,32" *)
    logic[4:0] _e_3188;
    (* src = "src/core.spade:323,20" *)
    logic[7:0] _e_3186;
    logic _e_6575;
    localparam[6:0] _e_3196 = 0;
    (* src = "src/core.spade:324,55" *)
    logic[6:0] _e_3194;
    (* src = "src/core.spade:324,29" *)
    logic[4:0] _e_3193;
    (* src = "src/core.spade:324,17" *)
    logic[7:0] _e_3191;
    (* src = "src/core.spade:322,35" *)
    logic[7:0] \host_imem_addr ;
    (* src = "src/core.spade:326,31" *)
    logic[15:0] \host_data ;
    localparam[31:0] _e_3206 = 32'd0;
    (* src = "src/core.spade:327,28" *)
    logic _e_3204;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26626;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26627;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26625;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26624;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n2;
    logic _e_26639;
    localparam[0:0] _e_26640 = 1;
    logic _e_26641;
    localparam[0:0] _e_26636 = 1;
    logic _e_26642;
    localparam[0:0] _e_26638 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26634;
    localparam[1:0] _e_3212 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3210;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26652;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26653;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26651;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26650;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26662;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26663;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26661;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use0 ;
    localparam[31:0] _e_3219 = 32'd1;
    (* src = "src/core.spade:328,28" *)
    logic _e_3217;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26672;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26673;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26671;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3215;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n3;
    logic _e_26685;
    localparam[0:0] _e_26686 = 1;
    logic _e_26687;
    localparam[0:0] _e_26682 = 1;
    logic _e_26688;
    localparam[0:0] _e_26684 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26680;
    localparam[1:0] _e_3225 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26694;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26698;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26699;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26697;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3220;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26708;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26709;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26707;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use1 ;
    localparam[31:0] _e_3232 = 32'd2;
    (* src = "src/core.spade:329,28" *)
    logic _e_3230;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26718;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26719;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26717;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3228;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n4;
    logic _e_26731;
    localparam[0:0] _e_26732 = 1;
    logic _e_26733;
    localparam[0:0] _e_26728 = 1;
    logic _e_26734;
    localparam[0:0] _e_26730 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26726;
    localparam[1:0] _e_3238 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26740;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26744;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26745;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26743;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3233;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26754;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26755;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26753;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use2 ;
    localparam[31:0] _e_3245 = 32'd3;
    (* src = "src/core.spade:330,28" *)
    logic _e_3243;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26764;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26765;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26763;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26762;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n5;
    logic _e_26777;
    localparam[0:0] _e_26778 = 1;
    logic _e_26779;
    localparam[0:0] _e_26774 = 1;
    logic _e_26780;
    localparam[0:0] _e_26776 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3247;
    localparam[1:0] _e_3251 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26786;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26790;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26791;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26789;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26788;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26800;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26801;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26799;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use3 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26810;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26811;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26809;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26808;
    (* src = "src/core.spade:331,80" *)
    logic[133:0] _e_3264;
    (* src = "src/core.spade:331,80" *)
    logic[7:0] _e_3263;
    (* src = "src/core.spade:331,46" *)
    logic[7:0] _e_3258;
    (* src = "src/core.spade:331,14" *)
    logic[15:0] \q0 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26820;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26821;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26819;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3270;
    (* src = "src/core.spade:332,80" *)
    logic[133:0] _e_3279;
    (* src = "src/core.spade:332,80" *)
    logic[7:0] _e_3278;
    (* src = "src/core.spade:332,46" *)
    logic[7:0] _e_3273;
    (* src = "src/core.spade:332,14" *)
    logic[15:0] \q1 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26830;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26831;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26829;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3285;
    (* src = "src/core.spade:333,80" *)
    logic[133:0] _e_3294;
    (* src = "src/core.spade:333,80" *)
    logic[7:0] _e_3293;
    (* src = "src/core.spade:333,46" *)
    logic[7:0] _e_3288;
    (* src = "src/core.spade:333,14" *)
    logic[15:0] \q2 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26840;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26841;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26839;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26838;
    (* src = "src/core.spade:334,80" *)
    logic[133:0] _e_3309;
    (* src = "src/core.spade:334,80" *)
    logic[7:0] _e_3308;
    (* src = "src/core.spade:334,46" *)
    logic[7:0] _e_3303;
    (* src = "src/core.spade:334,14" *)
    logic[15:0] \q3 ;
    localparam[0:0] _e_3316 = 1;
    (* src = "src/core.spade:337,14" *)
    reg \hold0 ;
    localparam[0:0] _e_3321 = 1;
    (* src = "src/core.spade:338,14" *)
    reg \hold1 ;
    localparam[0:0] _e_3326 = 1;
    (* src = "src/core.spade:339,14" *)
    reg \hold2 ;
    localparam[0:0] _e_3331 = 1;
    (* src = "src/core.spade:340,14" *)
    reg \hold3 ;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n6;
    logic _e_26853;
    localparam[0:0] _e_26854 = 1;
    logic _e_26855;
    localparam[0:0] _e_26850 = 1;
    logic _e_26856;
    localparam[0:0] _e_26852 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26848;
    (* src = "src/core.spade:341,32" *)
    logic[1:0] _e_3335;
    (* src = "src/core.spade:341,14" *)
    reg[1:0] \rd_sel ;
    localparam[1:0] _e_6577 = 0;
    logic _e_6576;
    localparam[1:0] _e_6579 = 1;
    logic _e_6578;
    localparam[1:0] _e_6581 = 2;
    logic _e_6580;
    localparam[0:0] _e_6582 = 1;
    (* src = "src/core.spade:342,34" *)
    logic[15:0] \imem_rd_data ;
    (* src = "src/core.spade:344,38" *)
    logic[6:0] _e_3356;
    (* src = "src/core.spade:344,33" *)
    logic[7:0] _e_3355;
    (* src = "src/core.spade:344,22" *)
    logic \ctrl_write ;
    localparam[31:0] _e_3364 = 32'd4;
    (* src = "src/core.spade:345,50" *)
    logic[31:0] _e_3362;
    (* src = "src/core.spade:345,44" *)
    logic[3:0] _e_3361;
    localparam[3:0] _e_3366 = 0;
    (* src = "src/core.spade:345,28" *)
    logic[3:0] \restart ;
    localparam[3:0] _e_3371 = 0;
    (* src = "src/core.spade:347,25" *)
    logic[3:0] _e_3375;
    (* src = "src/core.spade:347,9" *)
    logic[3:0] _e_3372;
    (* src = "src/core.spade:346,14" *)
    reg[3:0] \enable ;
    (* src = "src/core.spade:351,34" *)
    logic[7:0] _e_3382;
    (* src = "src/core.spade:351,48" *)
    logic[7:0] _e_3384;
    (* src = "src/core.spade:351,18" *)
    logic[7:0] \popped ;
    localparam[1:0] _e_3390 = 0;
    localparam[1:0] _e_3394 = 1;
    (* src = "src/core.spade:364,57" *)
    logic[2:0] _e_3392;
    (* src = "src/core.spade:364,51" *)
    logic[1:0] _e_3391;
    (* src = "src/core.spade:364,14" *)
    reg[1:0] \link_turn ;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[38:0] __n7;
    logic _e_26867;
    localparam[0:0] _e_26868 = 1;
    logic _e_26869;
    localparam[0:0] _e_26864 = 1;
    logic _e_26870;
    localparam[0:0] _e_26866 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3396;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26878;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26877;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \link_free ;
    localparam[1:0] _e_3400 = 0;
    localparam[1:0] _e_3405 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3403;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26888;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26889;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26887;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3401;
    (* src = "src/core.spade:366,58" *)
    logic[33:0] _e_3406;
    (* src = "src/core.spade:366,14" *)
    logic[1:0] \l0 ;
    localparam[1:0] _e_3414 = 1;
    localparam[1:0] _e_3419 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26896;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26900;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26901;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26899;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3415;
    (* src = "src/core.spade:367,58" *)
    logic[33:0] _e_3420;
    (* src = "src/core.spade:367,14" *)
    logic[1:0] \l1 ;
    localparam[1:0] _e_3428 = 2;
    localparam[1:0] _e_3433 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26908;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26912;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26913;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26911;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26910;
    (* src = "src/core.spade:368,58" *)
    logic[33:0] _e_3434;
    (* src = "src/core.spade:368,14" *)
    logic[1:0] \l2 ;
    localparam[1:0] _e_3442 = 3;
    localparam[1:0] _e_3447 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3445;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26924;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26925;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26923;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3443;
    (* src = "src/core.spade:369,58" *)
    logic[33:0] _e_3448;
    (* src = "src/core.spade:369,14" *)
    logic[1:0] \l3 ;
    localparam[1:0] _e_6584 = 0;
    logic _e_6583;
    (* src = "src/core.spade:370,44" *)
    logic[33:0] _e_3459;
    (* src = "src/core.spade:370,44" *)
    logic[31:0] _e_3458;
    localparam[1:0] _e_6586 = 1;
    logic _e_6585;
    (* src = "src/core.spade:370,61" *)
    logic[33:0] _e_3463;
    (* src = "src/core.spade:370,61" *)
    logic[31:0] _e_3462;
    localparam[1:0] _e_6588 = 2;
    logic _e_6587;
    (* src = "src/core.spade:370,78" *)
    logic[33:0] _e_3467;
    (* src = "src/core.spade:370,78" *)
    logic[31:0] _e_3466;
    localparam[0:0] _e_6589 = 1;
    (* src = "src/core.spade:370,95" *)
    logic[33:0] _e_3471;
    (* src = "src/core.spade:370,95" *)
    logic[31:0] _e_3470;
    (* src = "src/core.spade:370,21" *)
    logic[31:0] \link_word ;
    (* src = "src/core.spade:371,29" *)
    logic[38:0] _e_3478;
    (* src = "src/core.spade:371,34" *)
    logic[6:0] __n8;
    (* src = "src/core.spade:371,34" *)
    logic[31:0] d_n1;
    logic _e_6591;
    localparam[0:0] _e_6593 = 1;
    localparam[0:0] _e_6594 = 1;
    logic _e_6595;
    logic _e_6596;
    logic _e_6598;
    (* src = "src/core.spade:371,15" *)
    logic[31:0] \bus ;
    localparam[3:0] _e_3486 = 8;
    localparam[1:0] _e_3488 = 0;
    localparam[6:0] _e_3496 = 44;
    (* src = "src/core.spade:372,87" *)
    logic[7:0] _e_3495;
    (* src = "src/core.spade:372,77" *)
    logic _e_3493;
    (* src = "src/core.spade:372,66" *)
    logic _e_3491;
    (* src = "src/core.spade:373,9" *)
    logic _e_3497;
    localparam[31:0] _e_3505 = 32'd0;
    (* src = "src/core.spade:374,9" *)
    logic _e_3503;
    localparam[31:0] _e_3508 = 32'd0;
    (* src = "src/core.spade:374,29" *)
    logic _e_3506;
    (* src = "src/core.spade:374,74" *)
    logic[6:0] _e_3513;
    (* src = "src/core.spade:372,14" *)
    logic[396:0] \s0 ;
    localparam[3:0] _e_3518 = 8;
    localparam[1:0] _e_3520 = 1;
    localparam[6:0] _e_3528 = 45;
    (* src = "src/core.spade:375,87" *)
    logic[7:0] _e_3527;
    (* src = "src/core.spade:375,77" *)
    logic _e_3525;
    (* src = "src/core.spade:375,66" *)
    logic _e_3523;
    (* src = "src/core.spade:376,9" *)
    logic _e_3529;
    localparam[31:0] _e_3537 = 32'd1;
    (* src = "src/core.spade:377,9" *)
    logic _e_3535;
    localparam[31:0] _e_3540 = 32'd1;
    (* src = "src/core.spade:377,29" *)
    logic _e_3538;
    (* src = "src/core.spade:377,74" *)
    logic[6:0] _e_3545;
    (* src = "src/core.spade:375,14" *)
    logic[396:0] \s1 ;
    localparam[3:0] _e_3550 = 8;
    localparam[1:0] _e_3552 = 2;
    localparam[6:0] _e_3560 = 46;
    (* src = "src/core.spade:378,87" *)
    logic[7:0] _e_3559;
    (* src = "src/core.spade:378,77" *)
    logic _e_3557;
    (* src = "src/core.spade:378,66" *)
    logic _e_3555;
    (* src = "src/core.spade:379,9" *)
    logic _e_3561;
    localparam[31:0] _e_3569 = 32'd2;
    (* src = "src/core.spade:380,9" *)
    logic _e_3567;
    localparam[31:0] _e_3572 = 32'd2;
    (* src = "src/core.spade:380,29" *)
    logic _e_3570;
    (* src = "src/core.spade:380,74" *)
    logic[6:0] _e_3577;
    (* src = "src/core.spade:378,14" *)
    logic[396:0] \s2 ;
    localparam[3:0] _e_3582 = 8;
    localparam[1:0] _e_3584 = 3;
    localparam[6:0] _e_3592 = 47;
    (* src = "src/core.spade:381,87" *)
    logic[7:0] _e_3591;
    (* src = "src/core.spade:381,77" *)
    logic _e_3589;
    (* src = "src/core.spade:381,66" *)
    logic _e_3587;
    (* src = "src/core.spade:382,9" *)
    logic _e_3593;
    localparam[31:0] _e_3601 = 32'd3;
    (* src = "src/core.spade:383,9" *)
    logic _e_3599;
    localparam[31:0] _e_3604 = 32'd3;
    (* src = "src/core.spade:383,29" *)
    logic _e_3602;
    (* src = "src/core.spade:383,74" *)
    logic[6:0] _e_3609;
    (* src = "src/core.spade:381,14" *)
    logic[396:0] \s3 ;
    (* src = "src/core.spade:386,48" *)
    logic[6:0] _e_3616;
    (* src = "src/core.spade:386,43" *)
    logic[7:0] _e_3615;
    (* src = "src/core.spade:386,32" *)
    logic _e_3613;
    (* src = "src/core.spade:386,62" *)
    logic[7:0] _e_3618;
    localparam[7:0] _e_3621 = 0;
    (* src = "src/core.spade:386,29" *)
    logic[7:0] \host_clr ;
    (* src = "src/core.spade:387,48" *)
    logic[6:0] _e_3627;
    (* src = "src/core.spade:387,43" *)
    logic[7:0] _e_3626;
    (* src = "src/core.spade:387,32" *)
    logic _e_3624;
    (* src = "src/core.spade:387,68" *)
    logic[7:0] _e_3629;
    localparam[7:0] _e_3632 = 0;
    (* src = "src/core.spade:387,29" *)
    logic[7:0] \host_set ;
    (* src = "src/core.spade:390,16" *)
    logic[133:0] _e_3640;
    (* src = "src/core.spade:390,16" *)
    logic _e_3639;
    localparam[31:0] _e_3642 = 32'd4;
    (* src = "src/core.spade:390,9" *)
    logic[31:0] _e_3638;
    (* src = "src/core.spade:390,48" *)
    logic[133:0] _e_3645;
    (* src = "src/core.spade:390,48" *)
    logic _e_3644;
    localparam[31:0] _e_3647 = 32'd5;
    (* src = "src/core.spade:390,41" *)
    logic[31:0] _e_3643;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26935;
    logic[31:0] _e_3637;
    (* src = "src/core.spade:391,18" *)
    logic[133:0] _e_3650;
    (* src = "src/core.spade:391,18" *)
    logic _e_3649;
    localparam[31:0] _e_3652 = 32'd6;
    (* src = "src/core.spade:391,11" *)
    logic[31:0] _e_3648;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26943;
    logic[31:0] _e_3636;
    (* src = "src/core.spade:391,50" *)
    logic[133:0] _e_3655;
    (* src = "src/core.spade:391,50" *)
    logic _e_3654;
    localparam[31:0] _e_3657 = 32'd7;
    (* src = "src/core.spade:391,43" *)
    logic[31:0] _e_3653;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26951;
    logic[31:0] _e_26950;
    (* src = "src/core.spade:389,30" *)
    logic[7:0] \stuff_set ;
    (* src = "src/core.spade:393,19" *)
    logic[133:0] _e_3665;
    (* src = "src/core.spade:393,19" *)
    logic[7:0] _e_3664;
    (* src = "src/core.spade:393,35" *)
    logic[133:0] _e_3668;
    (* src = "src/core.spade:393,35" *)
    logic[7:0] _e_3667;
    logic[7:0] lhs_n4;
    logic[7:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26959;
    logic[7:0] _e_26958;
    (* src = "src/core.spade:393,51" *)
    logic[133:0] _e_3671;
    (* src = "src/core.spade:393,51" *)
    logic[7:0] _e_3670;
    logic[7:0] lhs_n5;
    logic[7:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26967;
    logic[7:0] _e_3662;
    (* src = "src/core.spade:393,67" *)
    logic[133:0] _e_3674;
    (* src = "src/core.spade:393,67" *)
    logic[7:0] _e_3673;
    logic[7:0] lhs_n6;
    logic[7:0] rhs_n6;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26975;
    logic[7:0] _e_3661;
    logic[7:0] lhs_n7;
    logic[7:0] rhs_n7;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26983;
    logic[7:0] _e_3660;
    logic[7:0] lhs_n8;
    logic[7:0] rhs_n8;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26991;
    logic[7:0] \irq_set ;
    (* src = "src/core.spade:394,19" *)
    logic[133:0] _e_3684;
    (* src = "src/core.spade:394,19" *)
    logic[7:0] _e_3683;
    (* src = "src/core.spade:394,35" *)
    logic[133:0] _e_3687;
    (* src = "src/core.spade:394,35" *)
    logic[7:0] _e_3686;
    logic[7:0] lhs_n9;
    logic[7:0] rhs_n9;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_26999;
    logic[7:0] _e_26998;
    (* src = "src/core.spade:394,51" *)
    logic[133:0] _e_3690;
    (* src = "src/core.spade:394,51" *)
    logic[7:0] _e_3689;
    logic[7:0] lhs_n10;
    logic[7:0] rhs_n10;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27007;
    logic[7:0] _e_3681;
    (* src = "src/core.spade:394,67" *)
    logic[133:0] _e_3693;
    (* src = "src/core.spade:394,67" *)
    logic[7:0] _e_3692;
    logic[7:0] lhs_n11;
    logic[7:0] rhs_n11;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27015;
    logic[7:0] _e_3680;
    logic[7:0] lhs_n12;
    logic[7:0] rhs_n12;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27023;
    logic[7:0] \irq_clr ;
    localparam[7:0] _e_3700 = 0;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[7:0] _e_27030;
    logic[7:0] _e_3704;
    logic[7:0] lhs_n13;
    logic[7:0] rhs_n13;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_27037;
    logic[7:0] _e_3702;
    logic[7:0] lhs_n14;
    logic[7:0] rhs_n14;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27045;
    logic[7:0] _e_27044;
    (* src = "src/core.spade:395,14" *)
    reg[7:0] \irq ;
    (* src = "src/core.spade:400,32" *)
    logic[133:0] _e_3709;
    (* src = "src/core.spade:400,32" *)
    logic[15:0] _e_3708;
    (* src = "src/core.spade:400,48" *)
    logic[133:0] _e_3712;
    (* src = "src/core.spade:400,48" *)
    logic[15:0] _e_3711;
    (* src = "src/core.spade:400,63" *)
    logic[133:0] _e_3715;
    (* src = "src/core.spade:400,63" *)
    logic[15:0] _e_3714;
    (* src = "src/core.spade:400,79" *)
    logic[133:0] _e_3718;
    (* src = "src/core.spade:400,79" *)
    logic[15:0] _e_3717;
    (* src = "src/core.spade:400,24" *)
    logic[31:0] _e_3707;
    (* src = "src/core.spade:400,9" *)
    logic[15:0] \o01m ;
    (* src = "src/core.spade:400,9" *)
    logic[15:0] \o01v ;
    (* src = "src/core.spade:401,32" *)
    logic[133:0] _e_3725;
    (* src = "src/core.spade:401,32" *)
    logic[15:0] _e_3724;
    (* src = "src/core.spade:401,48" *)
    logic[133:0] _e_3728;
    (* src = "src/core.spade:401,48" *)
    logic[15:0] _e_3727;
    (* src = "src/core.spade:401,63" *)
    logic[133:0] _e_3731;
    (* src = "src/core.spade:401,63" *)
    logic[15:0] _e_3730;
    (* src = "src/core.spade:401,79" *)
    logic[133:0] _e_3734;
    (* src = "src/core.spade:401,79" *)
    logic[15:0] _e_3733;
    (* src = "src/core.spade:401,24" *)
    logic[31:0] _e_3738;
    (* src = "src/core.spade:401,9" *)
    logic[15:0] \o23m ;
    (* src = "src/core.spade:401,9" *)
    logic[15:0] \o23v ;
    (* src = "src/core.spade:402,26" *)
    logic[31:0] _e_3739;
    (* src = "src/core.spade:402,9" *)
    logic[15:0] \out_m ;
    (* src = "src/core.spade:402,9" *)
    logic[15:0] \out_v ;
    (* src = "src/core.spade:403,32" *)
    logic[133:0] _e_3749;
    (* src = "src/core.spade:403,32" *)
    logic[15:0] _e_3748;
    (* src = "src/core.spade:403,48" *)
    logic[133:0] _e_3752;
    (* src = "src/core.spade:403,48" *)
    logic[15:0] _e_3751;
    (* src = "src/core.spade:403,63" *)
    logic[133:0] _e_3755;
    (* src = "src/core.spade:403,63" *)
    logic[15:0] _e_3754;
    (* src = "src/core.spade:403,79" *)
    logic[133:0] _e_3758;
    (* src = "src/core.spade:403,79" *)
    logic[15:0] _e_3757;
    (* src = "src/core.spade:403,24" *)
    logic[31:0] _e_3762;
    (* src = "src/core.spade:403,9" *)
    logic[15:0] \d01m ;
    (* src = "src/core.spade:403,9" *)
    logic[15:0] \d01v ;
    (* src = "src/core.spade:404,32" *)
    logic[133:0] _e_3765;
    (* src = "src/core.spade:404,32" *)
    logic[15:0] _e_3764;
    (* src = "src/core.spade:404,48" *)
    logic[133:0] _e_3768;
    (* src = "src/core.spade:404,48" *)
    logic[15:0] _e_3767;
    (* src = "src/core.spade:404,63" *)
    logic[133:0] _e_3771;
    (* src = "src/core.spade:404,63" *)
    logic[15:0] _e_3770;
    (* src = "src/core.spade:404,79" *)
    logic[133:0] _e_3774;
    (* src = "src/core.spade:404,79" *)
    logic[15:0] _e_3773;
    (* src = "src/core.spade:404,24" *)
    logic[31:0] _e_3778;
    (* src = "src/core.spade:404,9" *)
    logic[15:0] \d23m ;
    (* src = "src/core.spade:404,9" *)
    logic[15:0] \d23v ;
    (* src = "src/core.spade:405,26" *)
    logic[31:0] _e_3779;
    (* src = "src/core.spade:405,9" *)
    logic[15:0] \dir_m ;
    (* src = "src/core.spade:405,9" *)
    logic[15:0] \dir_v ;
    localparam[15:0] _e_3790 = 0;
    (* src = "src/core.spade:406,51" *)
    logic[15:0] _e_3791;
    (* src = "src/core.spade:406,14" *)
    reg[15:0] \pad_out ;
    localparam[15:0] _e_3798 = 0;
    (* src = "src/core.spade:407,51" *)
    logic[15:0] _e_3799;
    (* src = "src/core.spade:407,14" *)
    reg[15:0] \pad_dir ;
    (* src = "src/core.spade:410,13" *)
    logic[6:0] a_n4;
    localparam[6:0] _e_3812 = 44;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3810;
    (* src = "src/core.spade:411,39" *)
    logic[33:0] _e_3814;
    (* src = "src/core.spade:411,39" *)
    logic _e_3813;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27054;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27055;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27053;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3809;
    localparam[6:0] _e_3819 = 45;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27062;
    (* src = "src/core.spade:411,69" *)
    logic[33:0] _e_3821;
    (* src = "src/core.spade:411,69" *)
    logic _e_3820;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27066;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27067;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27065;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27064;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27076;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27077;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27075;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3808;
    localparam[6:0] _e_3826 = 46;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3824;
    (* src = "src/core.spade:412,26" *)
    logic[33:0] _e_3828;
    (* src = "src/core.spade:412,26" *)
    logic _e_3827;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27088;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27089;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27087;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3823;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27098;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27099;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27097;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3807;
    localparam[6:0] _e_3833 = 47;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3831;
    (* src = "src/core.spade:412,56" *)
    logic[33:0] _e_3835;
    (* src = "src/core.spade:412,56" *)
    logic _e_3834;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27110;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27111;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27109;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3830;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27120;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27121;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27119;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \rx_empty_at_a ;
    localparam[0:0] _e_3841 = 0;
    (* src = "src/core.spade:413,54" *)
    logic _e_3843;
    (* src = "src/core.spade:413,51" *)
    logic _e_3842;
    (* src = "src/core.spade:413,14" *)
    reg \read_empty ;
    (* src = "src/core.spade:416,51" *)
    logic[7:0] _e_3850;
    (* src = "src/core.spade:417,9" *)
    logic[6:0] \r ;
    logic _e_6600;
    localparam[0:0] _e_6601 = 1;
    logic _e_6602;
    (* src = "src/core.spade:417,20" *)
    logic[7:0] _e_3854;
    logic _e_6604;
    localparam[0:0] _e_3859 = 0;
    localparam[6:0] _e_3860 = 0;
    (* src = "src/core.spade:418,17" *)
    logic[7:0] _e_3858;
    (* src = "src/core.spade:416,45" *)
    logic[7:0] _e_3849;
    (* src = "src/core.spade:416,9" *)
    logic \under ;
    (* src = "src/core.spade:416,9" *)
    logic[6:0] \read_at ;
    localparam[6:0] _e_3884 = 44;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27128;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27132;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27133;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27131;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3880;
    localparam[31:0] _e_3885 = 32'd0;
    (* src = "src/core.spade:421,9" *)
    logic[31:0] _e_3879;
    localparam[6:0] _e_3891 = 45;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27140;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27144;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27145;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27143;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27142;
    localparam[31:0] _e_3892 = 32'd1;
    (* src = "src/core.spade:421,50" *)
    logic[31:0] _e_3886;
    logic[31:0] lhs_n15;
    logic[31:0] rhs_n15;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27155;
    logic[31:0] _e_3878;
    localparam[6:0] _e_3898 = 46;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3896;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27164;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27165;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27163;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27162;
    localparam[31:0] _e_3899 = 32'd2;
    (* src = "src/core.spade:422,11" *)
    logic[31:0] _e_3893;
    logic[31:0] lhs_n16;
    logic[31:0] rhs_n16;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27175;
    logic[31:0] _e_27174;
    localparam[6:0] _e_3905 = 47;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3903;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27184;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27185;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27183;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27182;
    localparam[31:0] _e_3906 = 32'd3;
    (* src = "src/core.spade:422,52" *)
    logic[31:0] _e_3900;
    logic[31:0] lhs_n17;
    logic[31:0] rhs_n17;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27195;
    logic[31:0] _e_27194;
    (* src = "src/core.spade:423,18" *)
    logic[133:0] _e_3909;
    (* src = "src/core.spade:423,18" *)
    logic _e_3908;
    localparam[31:0] _e_3911 = 32'd8;
    (* src = "src/core.spade:423,11" *)
    logic[31:0] _e_3907;
    logic[31:0] lhs_n18;
    logic[31:0] rhs_n18;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27203;
    logic[31:0] _e_27202;
    (* src = "src/core.spade:423,49" *)
    logic[133:0] _e_3914;
    (* src = "src/core.spade:423,49" *)
    logic _e_3913;
    localparam[31:0] _e_3916 = 32'd9;
    (* src = "src/core.spade:423,42" *)
    logic[31:0] _e_3912;
    logic[31:0] lhs_n19;
    logic[31:0] rhs_n19;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27211;
    logic[31:0] _e_27210;
    (* src = "src/core.spade:423,80" *)
    logic[133:0] _e_3919;
    (* src = "src/core.spade:423,80" *)
    logic _e_3918;
    localparam[31:0] _e_3921 = 32'd10;
    (* src = "src/core.spade:423,73" *)
    logic[31:0] _e_3917;
    logic[31:0] lhs_n20;
    logic[31:0] rhs_n20;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27219;
    logic[31:0] _e_3873;
    (* src = "src/core.spade:423,112" *)
    logic[133:0] _e_3924;
    (* src = "src/core.spade:423,112" *)
    logic _e_3923;
    localparam[31:0] _e_3926 = 32'd11;
    (* src = "src/core.spade:423,105" *)
    logic[31:0] _e_3922;
    logic[31:0] lhs_n21;
    logic[31:0] rhs_n21;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27227;
    logic[31:0] _e_3872;
    localparam[6:0] _e_3932 = 40;
    (* src = "src/core.spade:424,29" *)
    logic[7:0] _e_3931;
    (* src = "src/core.spade:424,18" *)
    logic _e_3929;
    (* src = "src/core.spade:424,43" *)
    logic[33:0] _e_3934;
    (* src = "src/core.spade:424,43" *)
    logic _e_3933;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27234;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27235;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27233;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27232;
    localparam[31:0] _e_3936 = 32'd16;
    (* src = "src/core.spade:424,11" *)
    logic[31:0] _e_3927;
    logic[31:0] lhs_n22;
    logic[31:0] rhs_n22;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27245;
    logic[31:0] _e_27244;
    localparam[6:0] _e_3942 = 41;
    (* src = "src/core.spade:424,82" *)
    logic[7:0] _e_3941;
    (* src = "src/core.spade:424,71" *)
    logic _e_3939;
    (* src = "src/core.spade:424,96" *)
    logic[33:0] _e_3944;
    (* src = "src/core.spade:424,96" *)
    logic _e_3943;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27252;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27253;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27251;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3938;
    localparam[31:0] _e_3946 = 32'd17;
    (* src = "src/core.spade:424,64" *)
    logic[31:0] _e_3937;
    logic[31:0] lhs_n23;
    logic[31:0] rhs_n23;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27263;
    logic[31:0] _e_3870;
    localparam[6:0] _e_3952 = 42;
    (* src = "src/core.spade:425,29" *)
    logic[7:0] _e_3951;
    (* src = "src/core.spade:425,18" *)
    logic _e_3949;
    (* src = "src/core.spade:425,43" *)
    logic[33:0] _e_3954;
    (* src = "src/core.spade:425,43" *)
    logic _e_3953;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27270;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27271;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27269;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27268;
    localparam[31:0] _e_3956 = 32'd18;
    (* src = "src/core.spade:425,11" *)
    logic[31:0] _e_3947;
    logic[31:0] lhs_n24;
    logic[31:0] rhs_n24;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27281;
    logic[31:0] _e_27280;
    localparam[6:0] _e_3962 = 43;
    (* src = "src/core.spade:425,82" *)
    logic[7:0] _e_3961;
    (* src = "src/core.spade:425,71" *)
    logic _e_3959;
    (* src = "src/core.spade:425,96" *)
    logic[33:0] _e_3964;
    (* src = "src/core.spade:425,96" *)
    logic _e_3963;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27288;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27289;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27287;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27286;
    localparam[31:0] _e_3966 = 32'd19;
    (* src = "src/core.spade:425,64" *)
    logic[31:0] _e_3957;
    logic[31:0] lhs_n25;
    logic[31:0] rhs_n25;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27299;
    logic[31:0] _e_3868;
    (* src = "src/core.spade:426,18" *)
    logic[133:0] _e_3969;
    (* src = "src/core.spade:426,18" *)
    logic _e_3968;
    localparam[31:0] _e_3971 = 32'd24;
    (* src = "src/core.spade:426,11" *)
    logic[31:0] _e_3967;
    logic[31:0] lhs_n26;
    logic[31:0] rhs_n26;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27307;
    logic[31:0] _e_3867;
    (* src = "src/core.spade:426,50" *)
    logic[133:0] _e_3974;
    (* src = "src/core.spade:426,50" *)
    logic _e_3973;
    localparam[31:0] _e_3976 = 32'd25;
    (* src = "src/core.spade:426,43" *)
    logic[31:0] _e_3972;
    logic[31:0] lhs_n27;
    logic[31:0] rhs_n27;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27315;
    logic[31:0] _e_27314;
    (* src = "src/core.spade:426,82" *)
    logic[133:0] _e_3979;
    (* src = "src/core.spade:426,82" *)
    logic _e_3978;
    localparam[31:0] _e_3981 = 32'd26;
    (* src = "src/core.spade:426,75" *)
    logic[31:0] _e_3977;
    logic[31:0] lhs_n28;
    logic[31:0] rhs_n28;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27323;
    logic[31:0] _e_27322;
    (* src = "src/core.spade:426,114" *)
    logic[133:0] _e_3984;
    (* src = "src/core.spade:426,114" *)
    logic _e_3983;
    localparam[31:0] _e_3986 = 32'd27;
    (* src = "src/core.spade:426,107" *)
    logic[31:0] _e_3982;
    logic[31:0] lhs_n29;
    logic[31:0] rhs_n29;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27331;
    logic[31:0] \fdebug_set ;
    (* src = "src/core.spade:427,41" *)
    logic[6:0] _e_3992;
    (* src = "src/core.spade:427,36" *)
    logic[7:0] _e_3991;
    (* src = "src/core.spade:427,25" *)
    logic _e_3989;
    localparam[31:0] _e_3996 = 32'd0;
    (* src = "src/core.spade:427,22" *)
    logic[31:0] \fdebug_clr ;
    localparam[31:0] _e_4001 = 32'd0;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_27338;
    logic[31:0] _e_27337;
    logic[31:0] lhs_n30;
    logic[31:0] rhs_n30;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27345;
    logic[31:0] _e_4003;
    logic[31:0] lhs_n31;
    logic[31:0] rhs_n31;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27353;
    logic[31:0] _e_4002;
    (* src = "src/core.spade:428,14" *)
    reg[31:0] \fdebug ;
    (* src = "src/core.spade:430,16" *)
    logic[33:0] _e_4025;
    (* src = "src/core.spade:430,16" *)
    logic _e_4024;
    localparam[31:0] _e_4027 = 32'd0;
    (* src = "src/core.spade:430,9" *)
    logic[31:0] _e_4023;
    (* src = "src/core.spade:430,43" *)
    logic[33:0] _e_4030;
    (* src = "src/core.spade:430,43" *)
    logic _e_4029;
    localparam[31:0] _e_4032 = 32'd1;
    (* src = "src/core.spade:430,36" *)
    logic[31:0] _e_4028;
    logic[31:0] lhs_n32;
    logic[31:0] rhs_n32;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27361;
    logic[31:0] _e_4022;
    (* src = "src/core.spade:430,70" *)
    logic[33:0] _e_4035;
    (* src = "src/core.spade:430,70" *)
    logic _e_4034;
    localparam[31:0] _e_4037 = 32'd2;
    (* src = "src/core.spade:430,63" *)
    logic[31:0] _e_4033;
    logic[31:0] lhs_n33;
    logic[31:0] rhs_n33;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27369;
    logic[31:0] _e_4021;
    (* src = "src/core.spade:430,97" *)
    logic[33:0] _e_4040;
    (* src = "src/core.spade:430,97" *)
    logic _e_4039;
    localparam[31:0] _e_4042 = 32'd3;
    (* src = "src/core.spade:430,90" *)
    logic[31:0] _e_4038;
    logic[31:0] lhs_n34;
    logic[31:0] rhs_n34;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27377;
    logic[31:0] _e_4020;
    (* src = "src/core.spade:431,18" *)
    logic[33:0] _e_4045;
    (* src = "src/core.spade:431,18" *)
    logic _e_4044;
    localparam[31:0] _e_4047 = 32'd8;
    (* src = "src/core.spade:431,11" *)
    logic[31:0] _e_4043;
    logic[31:0] lhs_n35;
    logic[31:0] rhs_n35;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27385;
    logic[31:0] _e_27384;
    (* src = "src/core.spade:431,46" *)
    logic[33:0] _e_4050;
    (* src = "src/core.spade:431,46" *)
    logic _e_4049;
    localparam[31:0] _e_4052 = 32'd9;
    (* src = "src/core.spade:431,39" *)
    logic[31:0] _e_4048;
    logic[31:0] lhs_n36;
    logic[31:0] rhs_n36;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27393;
    logic[31:0] _e_4018;
    (* src = "src/core.spade:431,74" *)
    logic[33:0] _e_4055;
    (* src = "src/core.spade:431,74" *)
    logic _e_4054;
    localparam[31:0] _e_4057 = 32'd10;
    (* src = "src/core.spade:431,67" *)
    logic[31:0] _e_4053;
    logic[31:0] lhs_n37;
    logic[31:0] rhs_n37;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27401;
    logic[31:0] _e_27400;
    (* src = "src/core.spade:431,103" *)
    logic[33:0] _e_4060;
    (* src = "src/core.spade:431,103" *)
    logic _e_4059;
    localparam[31:0] _e_4062 = 32'd11;
    (* src = "src/core.spade:431,96" *)
    logic[31:0] _e_4058;
    logic[31:0] lhs_n38;
    logic[31:0] rhs_n38;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27409;
    logic[31:0] _e_27408;
    (* src = "src/core.spade:432,18" *)
    logic[33:0] _e_4065;
    (* src = "src/core.spade:432,18" *)
    logic _e_4064;
    localparam[31:0] _e_4067 = 32'd16;
    (* src = "src/core.spade:432,11" *)
    logic[31:0] _e_4063;
    logic[31:0] lhs_n39;
    logic[31:0] rhs_n39;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27417;
    logic[31:0] _e_27416;
    (* src = "src/core.spade:432,46" *)
    logic[33:0] _e_4070;
    (* src = "src/core.spade:432,46" *)
    logic _e_4069;
    localparam[31:0] _e_4072 = 32'd17;
    (* src = "src/core.spade:432,39" *)
    logic[31:0] _e_4068;
    logic[31:0] lhs_n40;
    logic[31:0] rhs_n40;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27425;
    logic[31:0] _e_4014;
    (* src = "src/core.spade:432,74" *)
    logic[33:0] _e_4075;
    (* src = "src/core.spade:432,74" *)
    logic _e_4074;
    localparam[31:0] _e_4077 = 32'd18;
    (* src = "src/core.spade:432,67" *)
    logic[31:0] _e_4073;
    logic[31:0] lhs_n41;
    logic[31:0] rhs_n41;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27433;
    logic[31:0] _e_4013;
    (* src = "src/core.spade:432,102" *)
    logic[33:0] _e_4080;
    (* src = "src/core.spade:432,102" *)
    logic _e_4079;
    localparam[31:0] _e_4082 = 32'd19;
    (* src = "src/core.spade:432,95" *)
    logic[31:0] _e_4078;
    logic[31:0] lhs_n42;
    logic[31:0] rhs_n42;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27441;
    logic[31:0] _e_4012;
    (* src = "src/core.spade:433,18" *)
    logic[33:0] _e_4085;
    (* src = "src/core.spade:433,18" *)
    logic _e_4084;
    localparam[31:0] _e_4087 = 32'd24;
    (* src = "src/core.spade:433,11" *)
    logic[31:0] _e_4083;
    logic[31:0] lhs_n43;
    logic[31:0] rhs_n43;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27449;
    logic[31:0] _e_4011;
    (* src = "src/core.spade:433,47" *)
    logic[33:0] _e_4090;
    (* src = "src/core.spade:433,47" *)
    logic _e_4089;
    localparam[31:0] _e_4092 = 32'd25;
    (* src = "src/core.spade:433,40" *)
    logic[31:0] _e_4088;
    logic[31:0] lhs_n44;
    logic[31:0] rhs_n44;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27457;
    logic[31:0] _e_27456;
    (* src = "src/core.spade:433,76" *)
    logic[33:0] _e_4095;
    (* src = "src/core.spade:433,76" *)
    logic _e_4094;
    localparam[31:0] _e_4097 = 32'd26;
    (* src = "src/core.spade:433,69" *)
    logic[31:0] _e_4093;
    logic[31:0] lhs_n45;
    logic[31:0] rhs_n45;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27465;
    logic[31:0] _e_4009;
    (* src = "src/core.spade:433,105" *)
    logic[33:0] _e_4100;
    (* src = "src/core.spade:433,105" *)
    logic _e_4099;
    localparam[31:0] _e_4102 = 32'd27;
    (* src = "src/core.spade:433,98" *)
    logic[31:0] _e_4098;
    logic[31:0] lhs_n46;
    logic[31:0] rhs_n46;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27473;
    logic[31:0] \fstat ;
    localparam[6:0] _e_4107 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_27478;
    logic[31:0] _e_4109;
    (* src = "src/core.spade:436,20" *)
    logic[6:0] _e_4114;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27480;
    logic[31:0] _e_4116;
    (* src = "src/core.spade:438,20" *)
    logic[6:0] _e_4121;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4119;
    (* src = "src/core.spade:440,20" *)
    logic[6:0] _e_4127;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4125;
    logic[31:0] _e_4129;
    (* src = "src/core.spade:442,20" *)
    logic[6:0] _e_4134;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4132;
    (* src = "src/core.spade:443,14" *)
    logic[31:0] _e_4137;
    logic[31:0] _e_4136;
    (* src = "src/core.spade:444,20" *)
    logic[6:0] _e_4143;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4141;
    logic[31:0] _e_4145;
    (* src = "src/core.spade:446,20" *)
    logic[6:0] _e_4150;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27490;
    (* src = "src/core.spade:447,9" *)
    logic[31:0] _e_4152;
    (* src = "src/core.spade:448,20" *)
    logic[6:0] _e_4156;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4154;
    (* src = "src/core.spade:450,20" *)
    logic[6:0] _e_4162;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4160;
    logic[31:0] _e_4164;
    (* src = "src/core.spade:452,20" *)
    logic[6:0] _e_4169;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4167;
    (* src = "src/core.spade:456,9" *)
    logic[31:0] _e_4176;
    (* src = "src/core.spade:456,17" *)
    logic[31:0] _e_4178;
    logic[31:0] lhs_n47;
    logic[31:0] rhs_n47;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27501;
    logic[31:0] _e_4175;
    (* src = "src/core.spade:456,25" *)
    logic[31:0] _e_4180;
    logic[31:0] lhs_n48;
    logic[31:0] rhs_n48;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27509;
    logic[31:0] _e_4174;
    (* src = "src/core.spade:456,33" *)
    logic[31:0] _e_4182;
    logic[31:0] lhs_n49;
    logic[31:0] rhs_n49;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27517;
    logic[31:0] _e_4173;
    (* src = "src/core.spade:452,12" *)
    logic[31:0] _e_4166;
    (* src = "src/core.spade:450,12" *)
    logic[31:0] _e_4159;
    (* src = "src/core.spade:448,12" *)
    logic[31:0] _e_4153;
    (* src = "src/core.spade:446,12" *)
    logic[31:0] _e_4147;
    (* src = "src/core.spade:444,12" *)
    logic[31:0] _e_4140;
    (* src = "src/core.spade:442,12" *)
    logic[31:0] _e_4131;
    (* src = "src/core.spade:440,12" *)
    logic[31:0] _e_4124;
    (* src = "src/core.spade:438,12" *)
    logic[31:0] _e_4118;
    (* src = "src/core.spade:436,12" *)
    logic[31:0] _e_4111;
    (* src = "src/core.spade:434,19" *)
    logic[31:0] \rd_data ;
    (* src = "src/core.spade:459,16" *)
    logic[67:0] \host ;
    (* src = "src/core.spade:461,45" *)
    logic[3:0] _e_4197;
    (* src = "src/core.spade:461,5" *)
    logic[36:0] _e_4194;
    logic[1:0] __n9;
    logic[1:0] __n10;
    assign \write  = \host [60:21];
    assign _e_3070 = \write [38:0];
    assign \a  = _e_3070[38:32];
    assign \_  = _e_3070[31:0];
    assign _e_6541 = \write [39] == 1'd1;
    assign _e_6545 = _e_6543 && _e_6544;
    assign _e_6546 = _e_6541 && _e_6545;
    assign _e_3072 = {1'd1, \a };
    assign _e_6548 = \write [39] == 1'd0;
    assign _e_3075 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_6546, _e_6548})
            2'b1?: \wr_addr  = _e_3072;
            2'b01: \wr_addr  = _e_3075;
            2'b?: \wr_addr  = 8'dx;
        endcase
    end
    assign _e_3081 = \write [38:0];
    assign __n1 = _e_3081[38:32];
    assign \d  = _e_3081[31:0];
    assign _e_6550 = \write [39] == 1'd1;
    assign _e_6554 = _e_6552 && _e_6553;
    assign _e_6555 = _e_6550 && _e_6554;
    assign _e_6557 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_6555, _e_6557})
            2'b1?: \wr_data  = \d ;
            2'b01: \wr_data  = _e_3085;
            2'b?: \wr_data  = 32'dx;
        endcase
    end
    (* src = "src/core.spade:308,28" *)
    
    \ferisc::core::addr_host_cfg  \addr_host_cfg_0 (.output__(_e_3095));
    assign _e_3094 = {1'd1, _e_3095};
    (* src = "src/core.spade:308,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_3094), .output__(_e_3092));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_3099;
    assign _e_26613 = \lhs  & \rhs ;
    assign _e_3097 = _e_26613;
    assign _e_3091 = _e_3092 ? _e_3097 : \host_cfg ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \host_cfg  <= _e_3090;
        end
        else begin
            \host_cfg  <= _e_3091;
        end
    end
    assign \quad  = \host_cfg  == _e_3104;
    (* src = "src/core.spade:311,44" *)
    
    \ferisc::core::reset_imem_page  \reset_imem_page_0 (.output__(_e_3109));
    (* src = "src/core.spade:312,28" *)
    
    \ferisc::core::addr_imem_page  \addr_imem_page_0 (.output__(_e_3114));
    assign _e_3113 = {1'd1, _e_3114};
    (* src = "src/core.spade:312,12" *)
    
    \std::option::impl#42::eq[2223]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_3113), .output__(_e_3111));
    assign _e_3116 = \wr_data [7:0];
    assign _e_3110 = _e_3111 ? _e_3116 : \imem_page ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \imem_page  <= _e_3109;
        end
        else begin
            \imem_page  <= _e_3110;
        end
    end
    assign \page  = \imem_page [2:0];
    assign _e_3124 = \imem_page  >> _e_3126;
    assign \imem_mask  = _e_3124[3:0];
    (* src = "src/core.spade:315,29" *)
    
    \ferisc::core::bit4  \bit4_0 (.v_i(\imem_mask ), .i_i(_e_3131), .output__(_e_3129));
    (* src = "src/core.spade:316,17" *)
    
    \ferisc::core::bit4  \bit4_1 (.v_i(\imem_mask ), .i_i(_e_3137), .output__(_e_3135));
    (* src = "src/core.spade:317,17" *)
    
    \ferisc::core::bit4  \bit4_2 (.v_i(\imem_mask ), .i_i(_e_3143), .output__(_e_3141));
    (* src = "src/core.spade:318,17" *)
    
    \ferisc::core::bit4  \bit4_3 (.v_i(\imem_mask ), .i_i(_e_3149), .output__(_e_3147));
    assign _e_3146 = _e_3147 ? _e_3151 : _e_3153;
    assign _e_3140 = _e_3141 ? _e_3145 : _e_3146;
    assign _e_3134 = _e_3135 ? _e_3139 : _e_3140;
    assign \rd_sm  = _e_3129 ? _e_3133 : _e_3134;
    assign a_n1 = \wr_addr [6:0];
    assign _e_6559 = \wr_addr [7] == 1'd1;
    assign _e_6561 = _e_6559 && _e_6560;
    assign _e_26620 = a_n1 < _e_3161;
    assign _e_6563 = \wr_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_6561, _e_6563})
            2'b1?: \imem_wr  = _e_26620;
            2'b01: \imem_wr  = _e_3163;
            2'b?: \imem_wr  = 1'dx;
        endcase
    end
    assign _e_3169 = \host [20:13];
    assign a_n2 = _e_3169[6:0];
    assign _e_6565 = _e_3169[7] == 1'd1;
    assign _e_6567 = _e_6565 && _e_6566;
    assign _e_26622 = a_n2 < _e_3173;
    assign _e_3175 = {1'd1, a_n2};
    assign _e_3178 = {1'd0, 7'bX};
    assign _e_3170 = _e_26622 ? _e_3175 : _e_3178;
    assign _e_6569 = _e_3169[7] == 1'd0;
    assign _e_3180 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_6567, _e_6569})
            2'b1?: \imem_rd_addr  = _e_3170;
            2'b01: \imem_rd_addr  = _e_3180;
            2'b?: \imem_rd_addr  = 8'dx;
        endcase
    end
    assign a_n3 = \imem_rd_addr [6:0];
    assign _e_6571 = \imem_rd_addr [7] == 1'd1;
    assign _e_6573 = _e_6571 && _e_6572;
    assign _e_3188 = a_n3[4:0];
    (* src = "src/core.spade:323,20" *)
    
    \std::num::impl#32::concat[2224]  \concat_0 (.self_i(\page ), .other_i(_e_3188), .output__(_e_3186));
    assign _e_6575 = \imem_rd_addr [7] == 1'd0;
    (* src = "src/core.spade:324,55" *)
    
    \std::option::impl#40::unwrap_or[2225]  \unwrap_or_0 (.self_i(\wr_addr ), .default_i(_e_3196), .output__(_e_3194));
    assign _e_3193 = _e_3194[4:0];
    (* src = "src/core.spade:324,17" *)
    
    \std::num::impl#32::concat[2224]  \concat_1 (.self_i(\page ), .other_i(_e_3193), .output__(_e_3191));
    always_comb begin
        priority casez ({_e_6573, _e_6575})
            2'b1?: \host_imem_addr  = _e_3186;
            2'b01: \host_imem_addr  = _e_3191;
            2'b?: \host_imem_addr  = 8'dx;
        endcase
    end
    assign \host_data  = \wr_data [15:0];
    (* src = "src/core.spade:327,28" *)
    
    \ferisc::core::bit4  \bit4_4 (.v_i(\imem_mask ), .i_i(_e_3206), .output__(_e_3204));
    assign _e_26626 = {\imem_wr };
    assign _e_26627 = {_e_3204};
    assign _e_26625 = _e_26626 & _e_26627;
    assign _e_26624 = _e_26625;
    assign __n2 = \imem_rd_addr [6:0];
    assign _e_26639 = \imem_rd_addr [7] == 1'd1;
    assign _e_26641 = _e_26639 && _e_26640;
    assign _e_26642 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26641, _e_26642})
            2'b1?: _e_26634 = _e_26636;
            2'b01: _e_26634 = _e_26638;
            2'b?: _e_26634 = 1'dx;
        endcase
    end
    assign _e_3210 = \rd_sm  == _e_3212;
    assign _e_26652 = {_e_26634};
    assign _e_26653 = {_e_3210};
    assign _e_26651 = _e_26652 & _e_26653;
    assign _e_26650 = _e_26651;
    assign _e_26662 = {_e_26624};
    assign _e_26663 = {_e_26650};
    assign _e_26661 = _e_26662 | _e_26663;
    assign \use0  = _e_26661;
    (* src = "src/core.spade:328,28" *)
    
    \ferisc::core::bit4  \bit4_5 (.v_i(\imem_mask ), .i_i(_e_3219), .output__(_e_3217));
    assign _e_26672 = {\imem_wr };
    assign _e_26673 = {_e_3217};
    assign _e_26671 = _e_26672 & _e_26673;
    assign _e_3215 = _e_26671;
    assign __n3 = \imem_rd_addr [6:0];
    assign _e_26685 = \imem_rd_addr [7] == 1'd1;
    assign _e_26687 = _e_26685 && _e_26686;
    assign _e_26688 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26687, _e_26688})
            2'b1?: _e_26680 = _e_26682;
            2'b01: _e_26680 = _e_26684;
            2'b?: _e_26680 = 1'dx;
        endcase
    end
    assign _e_26694 = \rd_sm  == _e_3225;
    assign _e_26698 = {_e_26680};
    assign _e_26699 = {_e_26694};
    assign _e_26697 = _e_26698 & _e_26699;
    assign _e_3220 = _e_26697;
    assign _e_26708 = {_e_3215};
    assign _e_26709 = {_e_3220};
    assign _e_26707 = _e_26708 | _e_26709;
    assign \use1  = _e_26707;
    (* src = "src/core.spade:329,28" *)
    
    \ferisc::core::bit4  \bit4_6 (.v_i(\imem_mask ), .i_i(_e_3232), .output__(_e_3230));
    assign _e_26718 = {\imem_wr };
    assign _e_26719 = {_e_3230};
    assign _e_26717 = _e_26718 & _e_26719;
    assign _e_3228 = _e_26717;
    assign __n4 = \imem_rd_addr [6:0];
    assign _e_26731 = \imem_rd_addr [7] == 1'd1;
    assign _e_26733 = _e_26731 && _e_26732;
    assign _e_26734 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26733, _e_26734})
            2'b1?: _e_26726 = _e_26728;
            2'b01: _e_26726 = _e_26730;
            2'b?: _e_26726 = 1'dx;
        endcase
    end
    assign _e_26740 = \rd_sm  == _e_3238;
    assign _e_26744 = {_e_26726};
    assign _e_26745 = {_e_26740};
    assign _e_26743 = _e_26744 & _e_26745;
    assign _e_3233 = _e_26743;
    assign _e_26754 = {_e_3228};
    assign _e_26755 = {_e_3233};
    assign _e_26753 = _e_26754 | _e_26755;
    assign \use2  = _e_26753;
    (* src = "src/core.spade:330,28" *)
    
    \ferisc::core::bit4  \bit4_7 (.v_i(\imem_mask ), .i_i(_e_3245), .output__(_e_3243));
    assign _e_26764 = {\imem_wr };
    assign _e_26765 = {_e_3243};
    assign _e_26763 = _e_26764 & _e_26765;
    assign _e_26762 = _e_26763;
    assign __n5 = \imem_rd_addr [6:0];
    assign _e_26777 = \imem_rd_addr [7] == 1'd1;
    assign _e_26779 = _e_26777 && _e_26778;
    assign _e_26780 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26779, _e_26780})
            2'b1?: _e_3247 = _e_26774;
            2'b01: _e_3247 = _e_26776;
            2'b?: _e_3247 = 1'dx;
        endcase
    end
    assign _e_26786 = \rd_sm  == _e_3251;
    assign _e_26790 = {_e_3247};
    assign _e_26791 = {_e_26786};
    assign _e_26789 = _e_26790 & _e_26791;
    assign _e_26788 = _e_26789;
    assign _e_26800 = {_e_26762};
    assign _e_26801 = {_e_26788};
    assign _e_26799 = _e_26800 | _e_26801;
    assign \use3  = _e_26799;
    assign _e_26810 = {\imem_wr };
    assign _e_26811 = {\use0 };
    assign _e_26809 = _e_26810 & _e_26811;
    assign _e_26808 = _e_26809;
    assign _e_3264 = \s0 [396:263];
    assign _e_3263 = _e_3264[125:118];
    assign _e_3258 = \use0  ? \host_imem_addr  : _e_3263;
    (* src = "src/core.spade:331,14" *)
    
    \ferisc::ram::imem  \imem_0 (.clk_i(\clk ), .we_i(_e_26808), .addr_i(_e_3258), .data_i(\host_data ), .output__(\q0 ));
    assign _e_26820 = {\imem_wr };
    assign _e_26821 = {\use1 };
    assign _e_26819 = _e_26820 & _e_26821;
    assign _e_3270 = _e_26819;
    assign _e_3279 = \s1 [396:263];
    assign _e_3278 = _e_3279[125:118];
    assign _e_3273 = \use1  ? \host_imem_addr  : _e_3278;
    (* src = "src/core.spade:332,14" *)
    
    \ferisc::ram::imem  \imem_1 (.clk_i(\clk ), .we_i(_e_3270), .addr_i(_e_3273), .data_i(\host_data ), .output__(\q1 ));
    assign _e_26830 = {\imem_wr };
    assign _e_26831 = {\use2 };
    assign _e_26829 = _e_26830 & _e_26831;
    assign _e_3285 = _e_26829;
    assign _e_3294 = \s2 [396:263];
    assign _e_3293 = _e_3294[125:118];
    assign _e_3288 = \use2  ? \host_imem_addr  : _e_3293;
    (* src = "src/core.spade:333,14" *)
    
    \ferisc::ram::imem  \imem_2 (.clk_i(\clk ), .we_i(_e_3285), .addr_i(_e_3288), .data_i(\host_data ), .output__(\q2 ));
    assign _e_26840 = {\imem_wr };
    assign _e_26841 = {\use3 };
    assign _e_26839 = _e_26840 & _e_26841;
    assign _e_26838 = _e_26839;
    assign _e_3309 = \s3 [396:263];
    assign _e_3308 = _e_3309[125:118];
    assign _e_3303 = \use3  ? \host_imem_addr  : _e_3308;
    (* src = "src/core.spade:334,14" *)
    
    \ferisc::ram::imem  \imem_3 (.clk_i(\clk ), .we_i(_e_26838), .addr_i(_e_3303), .data_i(\host_data ), .output__(\q3 ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold0  <= _e_3316;
        end
        else begin
            \hold0  <= \use0 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold1  <= _e_3321;
        end
        else begin
            \hold1  <= \use1 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold2  <= _e_3326;
        end
        else begin
            \hold2  <= \use2 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold3  <= _e_3331;
        end
        else begin
            \hold3  <= \use3 ;
        end
    end
    assign __n6 = \imem_rd_addr [6:0];
    assign _e_26853 = \imem_rd_addr [7] == 1'd1;
    assign _e_26855 = _e_26853 && _e_26854;
    assign _e_26856 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26855, _e_26856})
            2'b1?: _e_26848 = _e_26850;
            2'b01: _e_26848 = _e_26852;
            2'b?: _e_26848 = 1'dx;
        endcase
    end
    assign _e_3335 = _e_26848 ? \rd_sm  : \rd_sel ;
    always @(posedge \clk ) begin
        \rd_sel  <= _e_3335;
    end
    assign _e_6576 = \rd_sel  == _e_6577;
    assign _e_6578 = \rd_sel  == _e_6579;
    assign _e_6580 = \rd_sel  == _e_6581;
    always_comb begin
        priority casez ({_e_6576, _e_6578, _e_6580, _e_6582})
            4'b1???: \imem_rd_data  = \q0 ;
            4'b01??: \imem_rd_data  = \q1 ;
            4'b001?: \imem_rd_data  = \q2 ;
            4'b0001: \imem_rd_data  = \q3 ;
            4'b?: \imem_rd_data  = 16'dx;
        endcase
    end
    (* src = "src/core.spade:344,38" *)
    
    \ferisc::core::addr_ctrl  \addr_ctrl_0 (.output__(_e_3356));
    assign _e_3355 = {1'd1, _e_3356};
    (* src = "src/core.spade:344,22" *)
    
    \std::option::impl#42::eq[2223]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_3355), .output__(\ctrl_write ));
    assign _e_3362 = \wr_data  >> _e_3364;
    assign _e_3361 = _e_3362[3:0];
    assign \restart  = \ctrl_write  ? _e_3361 : _e_3366;
    assign _e_3375 = \wr_data [3:0];
    assign _e_3372 = \ctrl_write  ? _e_3375 : \enable ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \enable  <= _e_3371;
        end
        else begin
            \enable  <= _e_3372;
        end
    end
    assign _e_3382 = {1'd0, 7'bX};
    assign _e_3384 = \host [11:4];
    assign \popped  = \read_empty  ? _e_3382 : _e_3384;
    assign _e_3392 = \link_turn  + _e_3394;
    assign _e_3391 = _e_3392[1:0];
    always @(posedge \clk ) begin
        if (\rst ) begin
            \link_turn  <= _e_3390;
        end
        else begin
            \link_turn  <= _e_3391;
        end
    end
    assign __n7 = \write [38:0];
    assign _e_26867 = \write [39] == 1'd1;
    assign _e_26869 = _e_26867 && _e_26868;
    assign _e_26870 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_26869, _e_26870})
            2'b1?: _e_3396 = _e_26864;
            2'b01: _e_3396 = _e_26866;
            2'b?: _e_3396 = 1'dx;
        endcase
    end
    assign _e_26878 = {_e_3396};
    assign _e_26877 = ~_e_26878;
    assign \link_free  = _e_26877;
    assign _e_3403 = \link_turn  == _e_3405;
    assign _e_26888 = {\link_free };
    assign _e_26889 = {_e_3403};
    assign _e_26887 = _e_26888 & _e_26889;
    assign _e_3401 = _e_26887;
    assign _e_3406 = \s0 [228:195];
    (* src = "src/core.spade:366,14" *)
    
    \ferisc::core::rx_link  \rx_link_0 (.m_i(_e_3400), .turn_i(_e_3401), .rx_i(_e_3406), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l0 ));
    assign _e_26896 = \link_turn  == _e_3419;
    assign _e_26900 = {\link_free };
    assign _e_26901 = {_e_26896};
    assign _e_26899 = _e_26900 & _e_26901;
    assign _e_3415 = _e_26899;
    assign _e_3420 = \s1 [228:195];
    (* src = "src/core.spade:367,14" *)
    
    \ferisc::core::rx_link  \rx_link_1 (.m_i(_e_3414), .turn_i(_e_3415), .rx_i(_e_3420), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l1 ));
    assign _e_26908 = \link_turn  == _e_3433;
    assign _e_26912 = {\link_free };
    assign _e_26913 = {_e_26908};
    assign _e_26911 = _e_26912 & _e_26913;
    assign _e_26910 = _e_26911;
    assign _e_3434 = \s2 [228:195];
    (* src = "src/core.spade:368,14" *)
    
    \ferisc::core::rx_link  \rx_link_2 (.m_i(_e_3428), .turn_i(_e_26910), .rx_i(_e_3434), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l2 ));
    assign _e_3445 = \link_turn  == _e_3447;
    assign _e_26924 = {\link_free };
    assign _e_26925 = {_e_3445};
    assign _e_26923 = _e_26924 & _e_26925;
    assign _e_3443 = _e_26923;
    assign _e_3448 = \s3 [228:195];
    (* src = "src/core.spade:369,14" *)
    
    \ferisc::core::rx_link  \rx_link_3 (.m_i(_e_3442), .turn_i(_e_3443), .rx_i(_e_3448), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l3 ));
    assign _e_6583 = \link_turn  == _e_6584;
    assign _e_3459 = \s0 [228:195];
    assign _e_3458 = _e_3459[33:2];
    assign _e_6585 = \link_turn  == _e_6586;
    assign _e_3463 = \s1 [228:195];
    assign _e_3462 = _e_3463[33:2];
    assign _e_6587 = \link_turn  == _e_6588;
    assign _e_3467 = \s2 [228:195];
    assign _e_3466 = _e_3467[33:2];
    assign _e_3471 = \s3 [228:195];
    assign _e_3470 = _e_3471[33:2];
    always_comb begin
        priority casez ({_e_6583, _e_6585, _e_6587, _e_6589})
            4'b1???: \link_word  = _e_3458;
            4'b01??: \link_word  = _e_3462;
            4'b001?: \link_word  = _e_3466;
            4'b0001: \link_word  = _e_3470;
            4'b?: \link_word  = 32'dx;
        endcase
    end
    assign _e_3478 = \write [38:0];
    assign __n8 = _e_3478[38:32];
    assign d_n1 = _e_3478[31:0];
    assign _e_6591 = \write [39] == 1'd1;
    assign _e_6595 = _e_6593 && _e_6594;
    assign _e_6596 = _e_6591 && _e_6595;
    assign _e_6598 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_6596, _e_6598})
            2'b1?: \bus  = d_n1;
            2'b01: \bus  = \link_word ;
            2'b?: \bus  = 32'dx;
        endcase
    end
    assign _e_3495 = {1'd1, _e_3496};
    (* src = "src/core.spade:372,77" *)
    
    \std::option::impl#42::eq[2223]  \eq_3 (.self_i(\popped ), .rhs_i(_e_3495), .output__(_e_3493));
    (* src = "src/core.spade:372,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_0 (.l_i(\l0 ), .host_pop_i(_e_3493), .output__(_e_3491));
    (* src = "src/core.spade:373,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_0 (.s_i(\s0 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3497));
    (* src = "src/core.spade:374,9" *)
    
    \ferisc::core::bit4  \bit4_8 (.v_i(\enable ), .i_i(_e_3505), .output__(_e_3503));
    (* src = "src/core.spade:374,29" *)
    
    \ferisc::core::bit4  \bit4_9 (.v_i(\restart ), .i_i(_e_3508), .output__(_e_3506));
    assign _e_3513 = \host [67:61];
    (* src = "src/core.spade:372,14" *)
    
    \ferisc::core::slot[2228]  \slot_0 (.clk_i(\clk ), .depth_i(_e_3486), .rst_i(\rst ), .n_i(_e_3488), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3491), .link_take_i(_e_3497), .enable_i(_e_3503), .restart_i(_e_3506), .fetched_i(\q0 ), .hold_i(\hold0 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .rd_addr_i(_e_3513), .output__(\s0 ));
    assign _e_3527 = {1'd1, _e_3528};
    (* src = "src/core.spade:375,77" *)
    
    \std::option::impl#42::eq[2223]  \eq_4 (.self_i(\popped ), .rhs_i(_e_3527), .output__(_e_3525));
    (* src = "src/core.spade:375,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_1 (.l_i(\l1 ), .host_pop_i(_e_3525), .output__(_e_3523));
    (* src = "src/core.spade:376,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_1 (.s_i(\s1 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3529));
    (* src = "src/core.spade:377,9" *)
    
    \ferisc::core::bit4  \bit4_10 (.v_i(\enable ), .i_i(_e_3537), .output__(_e_3535));
    (* src = "src/core.spade:377,29" *)
    
    \ferisc::core::bit4  \bit4_11 (.v_i(\restart ), .i_i(_e_3540), .output__(_e_3538));
    assign _e_3545 = \host [67:61];
    (* src = "src/core.spade:375,14" *)
    
    \ferisc::core::slot[2228]  \slot_1 (.clk_i(\clk ), .depth_i(_e_3518), .rst_i(\rst ), .n_i(_e_3520), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3523), .link_take_i(_e_3529), .enable_i(_e_3535), .restart_i(_e_3538), .fetched_i(\q1 ), .hold_i(\hold1 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .rd_addr_i(_e_3545), .output__(\s1 ));
    assign _e_3559 = {1'd1, _e_3560};
    (* src = "src/core.spade:378,77" *)
    
    \std::option::impl#42::eq[2223]  \eq_5 (.self_i(\popped ), .rhs_i(_e_3559), .output__(_e_3557));
    (* src = "src/core.spade:378,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_2 (.l_i(\l2 ), .host_pop_i(_e_3557), .output__(_e_3555));
    (* src = "src/core.spade:379,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_2 (.s_i(\s2 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3561));
    (* src = "src/core.spade:380,9" *)
    
    \ferisc::core::bit4  \bit4_12 (.v_i(\enable ), .i_i(_e_3569), .output__(_e_3567));
    (* src = "src/core.spade:380,29" *)
    
    \ferisc::core::bit4  \bit4_13 (.v_i(\restart ), .i_i(_e_3572), .output__(_e_3570));
    assign _e_3577 = \host [67:61];
    (* src = "src/core.spade:378,14" *)
    
    \ferisc::core::slot[2228]  \slot_2 (.clk_i(\clk ), .depth_i(_e_3550), .rst_i(\rst ), .n_i(_e_3552), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3555), .link_take_i(_e_3561), .enable_i(_e_3567), .restart_i(_e_3570), .fetched_i(\q2 ), .hold_i(\hold2 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .rd_addr_i(_e_3577), .output__(\s2 ));
    assign _e_3591 = {1'd1, _e_3592};
    (* src = "src/core.spade:381,77" *)
    
    \std::option::impl#42::eq[2223]  \eq_6 (.self_i(\popped ), .rhs_i(_e_3591), .output__(_e_3589));
    (* src = "src/core.spade:381,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_3 (.l_i(\l3 ), .host_pop_i(_e_3589), .output__(_e_3587));
    (* src = "src/core.spade:382,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_3 (.s_i(\s3 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3593));
    (* src = "src/core.spade:383,9" *)
    
    \ferisc::core::bit4  \bit4_14 (.v_i(\enable ), .i_i(_e_3601), .output__(_e_3599));
    (* src = "src/core.spade:383,29" *)
    
    \ferisc::core::bit4  \bit4_15 (.v_i(\restart ), .i_i(_e_3604), .output__(_e_3602));
    assign _e_3609 = \host [67:61];
    (* src = "src/core.spade:381,14" *)
    
    \ferisc::core::slot[2228]  \slot_3 (.clk_i(\clk ), .depth_i(_e_3582), .rst_i(\rst ), .n_i(_e_3584), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3587), .link_take_i(_e_3593), .enable_i(_e_3599), .restart_i(_e_3602), .fetched_i(\q3 ), .hold_i(\hold3 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .rd_addr_i(_e_3609), .output__(\s3 ));
    (* src = "src/core.spade:386,48" *)
    
    \ferisc::core::addr_irq  \addr_irq_0 (.output__(_e_3616));
    assign _e_3615 = {1'd1, _e_3616};
    (* src = "src/core.spade:386,32" *)
    
    \std::option::impl#42::eq[2223]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_3615), .output__(_e_3613));
    assign _e_3618 = \wr_data [7:0];
    assign \host_clr  = _e_3613 ? _e_3618 : _e_3621;
    (* src = "src/core.spade:387,48" *)
    
    \ferisc::core::addr_irq_force  \addr_irq_force_0 (.output__(_e_3627));
    assign _e_3626 = {1'd1, _e_3627};
    (* src = "src/core.spade:387,32" *)
    
    \std::option::impl#42::eq[2223]  \eq_8 (.self_i(\wr_addr ), .rhs_i(_e_3626), .output__(_e_3624));
    assign _e_3629 = \wr_data [7:0];
    assign \host_set  = _e_3624 ? _e_3629 : _e_3632;
    assign _e_3640 = \s0 [396:263];
    assign _e_3639 = _e_3640[2];
    (* src = "src/core.spade:390,9" *)
    
    \ferisc::core::bit_at  \bit_at_0 (.v_i(_e_3639), .s_i(_e_3642), .output__(_e_3638));
    assign _e_3645 = \s1 [396:263];
    assign _e_3644 = _e_3645[2];
    (* src = "src/core.spade:390,41" *)
    
    \ferisc::core::bit_at  \bit_at_1 (.v_i(_e_3644), .s_i(_e_3647), .output__(_e_3643));
    assign lhs_n1 = _e_3638;
    assign rhs_n1 = _e_3643;
    assign _e_26935 = lhs_n1 | rhs_n1;
    assign _e_3637 = _e_26935;
    assign _e_3650 = \s2 [396:263];
    assign _e_3649 = _e_3650[2];
    (* src = "src/core.spade:391,11" *)
    
    \ferisc::core::bit_at  \bit_at_2 (.v_i(_e_3649), .s_i(_e_3652), .output__(_e_3648));
    assign lhs_n2 = _e_3637;
    assign rhs_n2 = _e_3648;
    assign _e_26943 = lhs_n2 | rhs_n2;
    assign _e_3636 = _e_26943;
    assign _e_3655 = \s3 [396:263];
    assign _e_3654 = _e_3655[2];
    (* src = "src/core.spade:391,43" *)
    
    \ferisc::core::bit_at  \bit_at_3 (.v_i(_e_3654), .s_i(_e_3657), .output__(_e_3653));
    assign lhs_n3 = _e_3636;
    assign rhs_n3 = _e_3653;
    assign _e_26951 = lhs_n3 | rhs_n3;
    assign _e_26950 = _e_26951;
    assign \stuff_set  = _e_26950[7:0];
    assign _e_3665 = \s0 [396:263];
    assign _e_3664 = _e_3665[19:12];
    assign _e_3668 = \s1 [396:263];
    assign _e_3667 = _e_3668[19:12];
    assign lhs_n4 = _e_3664;
    assign rhs_n4 = _e_3667;
    assign _e_26959 = lhs_n4 | rhs_n4;
    assign _e_26958 = _e_26959;
    assign _e_3671 = \s2 [396:263];
    assign _e_3670 = _e_3671[19:12];
    assign lhs_n5 = _e_26958;
    assign rhs_n5 = _e_3670;
    assign _e_26967 = lhs_n5 | rhs_n5;
    assign _e_3662 = _e_26967;
    assign _e_3674 = \s3 [396:263];
    assign _e_3673 = _e_3674[19:12];
    assign lhs_n6 = _e_3662;
    assign rhs_n6 = _e_3673;
    assign _e_26975 = lhs_n6 | rhs_n6;
    assign _e_3661 = _e_26975;
    assign lhs_n7 = _e_3661;
    assign rhs_n7 = \host_set ;
    assign _e_26983 = lhs_n7 | rhs_n7;
    assign _e_3660 = _e_26983;
    assign lhs_n8 = _e_3660;
    assign rhs_n8 = \stuff_set ;
    assign _e_26991 = lhs_n8 | rhs_n8;
    assign \irq_set  = _e_26991;
    assign _e_3684 = \s0 [396:263];
    assign _e_3683 = _e_3684[11:4];
    assign _e_3687 = \s1 [396:263];
    assign _e_3686 = _e_3687[11:4];
    assign lhs_n9 = _e_3683;
    assign rhs_n9 = _e_3686;
    assign _e_26999 = lhs_n9 | rhs_n9;
    assign _e_26998 = _e_26999;
    assign _e_3690 = \s2 [396:263];
    assign _e_3689 = _e_3690[11:4];
    assign lhs_n10 = _e_26998;
    assign rhs_n10 = _e_3689;
    assign _e_27007 = lhs_n10 | rhs_n10;
    assign _e_3681 = _e_27007;
    assign _e_3693 = \s3 [396:263];
    assign _e_3692 = _e_3693[11:4];
    assign lhs_n11 = _e_3681;
    assign rhs_n11 = _e_3692;
    assign _e_27015 = lhs_n11 | rhs_n11;
    assign _e_3680 = _e_27015;
    assign lhs_n12 = _e_3680;
    assign rhs_n12 = \host_clr ;
    assign _e_27023 = lhs_n12 | rhs_n12;
    assign \irq_clr  = _e_27023;
    assign \bits  = \irq_clr ;
    assign _e_27030 = ~\bits ;
    assign _e_3704 = _e_27030;
    assign lhs_n13 = \irq ;
    assign rhs_n13 = _e_3704;
    assign _e_27037 = lhs_n13 & rhs_n13;
    assign _e_3702 = _e_27037;
    assign lhs_n14 = _e_3702;
    assign rhs_n14 = \irq_set ;
    assign _e_27045 = lhs_n14 | rhs_n14;
    assign _e_27044 = _e_27045;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \irq  <= _e_3700;
        end
        else begin
            \irq  <= _e_27044;
        end
    end
    assign _e_3709 = \s0 [396:263];
    assign _e_3708 = _e_3709[117:102];
    assign _e_3712 = \s0 [396:263];
    assign _e_3711 = _e_3712[101:86];
    assign _e_3715 = \s1 [396:263];
    assign _e_3714 = _e_3715[117:102];
    assign _e_3718 = \s1 [396:263];
    assign _e_3717 = _e_3718[101:86];
    (* src = "src/core.spade:400,24" *)
    
    \ferisc::core::combine  \combine_0 (.lo_mask_i(_e_3708), .lo_val_i(_e_3711), .hi_mask_i(_e_3714), .hi_val_i(_e_3717), .output__(_e_3707));
    assign \o01m  = _e_3707[31:16];
    assign \o01v  = _e_3707[15:0];
    assign _e_3725 = \s2 [396:263];
    assign _e_3724 = _e_3725[117:102];
    assign _e_3728 = \s2 [396:263];
    assign _e_3727 = _e_3728[101:86];
    assign _e_3731 = \s3 [396:263];
    assign _e_3730 = _e_3731[117:102];
    assign _e_3734 = \s3 [396:263];
    assign _e_3733 = _e_3734[101:86];
    (* src = "src/core.spade:401,24" *)
    
    \ferisc::core::combine  \combine_1 (.lo_mask_i(_e_3724), .lo_val_i(_e_3727), .hi_mask_i(_e_3730), .hi_val_i(_e_3733), .output__(_e_3738));
    assign \o23m  = _e_3738[31:16];
    assign \o23v  = _e_3738[15:0];
    (* src = "src/core.spade:402,26" *)
    
    \ferisc::core::combine  \combine_2 (.lo_mask_i(\o01m ), .lo_val_i(\o01v ), .hi_mask_i(\o23m ), .hi_val_i(\o23v ), .output__(_e_3739));
    assign \out_m  = _e_3739[31:16];
    assign \out_v  = _e_3739[15:0];
    assign _e_3749 = \s0 [396:263];
    assign _e_3748 = _e_3749[85:70];
    assign _e_3752 = \s0 [396:263];
    assign _e_3751 = _e_3752[69:54];
    assign _e_3755 = \s1 [396:263];
    assign _e_3754 = _e_3755[85:70];
    assign _e_3758 = \s1 [396:263];
    assign _e_3757 = _e_3758[69:54];
    (* src = "src/core.spade:403,24" *)
    
    \ferisc::core::combine  \combine_3 (.lo_mask_i(_e_3748), .lo_val_i(_e_3751), .hi_mask_i(_e_3754), .hi_val_i(_e_3757), .output__(_e_3762));
    assign \d01m  = _e_3762[31:16];
    assign \d01v  = _e_3762[15:0];
    assign _e_3765 = \s2 [396:263];
    assign _e_3764 = _e_3765[85:70];
    assign _e_3768 = \s2 [396:263];
    assign _e_3767 = _e_3768[69:54];
    assign _e_3771 = \s3 [396:263];
    assign _e_3770 = _e_3771[85:70];
    assign _e_3774 = \s3 [396:263];
    assign _e_3773 = _e_3774[69:54];
    (* src = "src/core.spade:404,24" *)
    
    \ferisc::core::combine  \combine_4 (.lo_mask_i(_e_3764), .lo_val_i(_e_3767), .hi_mask_i(_e_3770), .hi_val_i(_e_3773), .output__(_e_3778));
    assign \d23m  = _e_3778[31:16];
    assign \d23v  = _e_3778[15:0];
    (* src = "src/core.spade:405,26" *)
    
    \ferisc::core::combine  \combine_5 (.lo_mask_i(\d01m ), .lo_val_i(\d01v ), .hi_mask_i(\d23m ), .hi_val_i(\d23v ), .output__(_e_3779));
    assign \dir_m  = _e_3779[31:16];
    assign \dir_v  = _e_3779[15:0];
    (* src = "src/core.spade:406,51" *)
    
    \ferisc::core::merge  \merge_0 (.v_i(\pad_out ), .mask_i(\out_m ), .val_i(\out_v ), .output__(_e_3791));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_out  <= _e_3790;
        end
        else begin
            \pad_out  <= _e_3791;
        end
    end
    (* src = "src/core.spade:407,51" *)
    
    \ferisc::core::merge  \merge_1 (.v_i(\pad_dir ), .mask_i(\dir_m ), .val_i(\dir_v ), .output__(_e_3799));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_dir  <= _e_3798;
        end
        else begin
            \pad_dir  <= _e_3799;
        end
    end
    assign a_n4 = \host [67:61];
    assign _e_3810 = a_n4 == _e_3812;
    assign _e_3814 = \s0 [228:195];
    assign _e_3813 = _e_3814[1];
    assign _e_27054 = {_e_3810};
    assign _e_27055 = {_e_3813};
    assign _e_27053 = _e_27054 & _e_27055;
    assign _e_3809 = _e_27053;
    assign _e_27062 = a_n4 == _e_3819;
    assign _e_3821 = \s1 [228:195];
    assign _e_3820 = _e_3821[1];
    assign _e_27066 = {_e_27062};
    assign _e_27067 = {_e_3820};
    assign _e_27065 = _e_27066 & _e_27067;
    assign _e_27064 = _e_27065;
    assign _e_27076 = {_e_3809};
    assign _e_27077 = {_e_27064};
    assign _e_27075 = _e_27076 | _e_27077;
    assign _e_3808 = _e_27075;
    assign _e_3824 = a_n4 == _e_3826;
    assign _e_3828 = \s2 [228:195];
    assign _e_3827 = _e_3828[1];
    assign _e_27088 = {_e_3824};
    assign _e_27089 = {_e_3827};
    assign _e_27087 = _e_27088 & _e_27089;
    assign _e_3823 = _e_27087;
    assign _e_27098 = {_e_3808};
    assign _e_27099 = {_e_3823};
    assign _e_27097 = _e_27098 | _e_27099;
    assign _e_3807 = _e_27097;
    assign _e_3831 = a_n4 == _e_3833;
    assign _e_3835 = \s3 [228:195];
    assign _e_3834 = _e_3835[1];
    assign _e_27110 = {_e_3831};
    assign _e_27111 = {_e_3834};
    assign _e_27109 = _e_27110 & _e_27111;
    assign _e_3830 = _e_27109;
    assign _e_27120 = {_e_3807};
    assign _e_27121 = {_e_3830};
    assign _e_27119 = _e_27120 | _e_27121;
    assign \rx_empty_at_a  = _e_27119;
    assign _e_3843 = \host [12];
    assign _e_3842 = _e_3843 ? \rx_empty_at_a  : \read_empty ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \read_empty  <= _e_3841;
        end
        else begin
            \read_empty  <= _e_3842;
        end
    end
    assign _e_3850 = \host [11:4];
    assign \r  = _e_3850[6:0];
    assign _e_6600 = _e_3850[7] == 1'd1;
    assign _e_6602 = _e_6600 && _e_6601;
    assign _e_3854 = {\read_empty , \r };
    assign _e_6604 = _e_3850[7] == 1'd0;
    assign _e_3858 = {_e_3859, _e_3860};
    always_comb begin
        priority casez ({_e_6602, _e_6604})
            2'b1?: _e_3849 = _e_3854;
            2'b01: _e_3849 = _e_3858;
            2'b?: _e_3849 = 8'dx;
        endcase
    end
    assign \under  = _e_3849[7];
    assign \read_at  = _e_3849[6:0];
    assign _e_27128 = \read_at  == _e_3884;
    assign _e_27132 = {\under };
    assign _e_27133 = {_e_27128};
    assign _e_27131 = _e_27132 & _e_27133;
    assign _e_3880 = _e_27131;
    (* src = "src/core.spade:421,9" *)
    
    \ferisc::core::bit_at  \bit_at_4 (.v_i(_e_3880), .s_i(_e_3885), .output__(_e_3879));
    assign _e_27140 = \read_at  == _e_3891;
    assign _e_27144 = {\under };
    assign _e_27145 = {_e_27140};
    assign _e_27143 = _e_27144 & _e_27145;
    assign _e_27142 = _e_27143;
    (* src = "src/core.spade:421,50" *)
    
    \ferisc::core::bit_at  \bit_at_5 (.v_i(_e_27142), .s_i(_e_3892), .output__(_e_3886));
    assign lhs_n15 = _e_3879;
    assign rhs_n15 = _e_3886;
    assign _e_27155 = lhs_n15 | rhs_n15;
    assign _e_3878 = _e_27155;
    assign _e_3896 = \read_at  == _e_3898;
    assign _e_27164 = {\under };
    assign _e_27165 = {_e_3896};
    assign _e_27163 = _e_27164 & _e_27165;
    assign _e_27162 = _e_27163;
    (* src = "src/core.spade:422,11" *)
    
    \ferisc::core::bit_at  \bit_at_6 (.v_i(_e_27162), .s_i(_e_3899), .output__(_e_3893));
    assign lhs_n16 = _e_3878;
    assign rhs_n16 = _e_3893;
    assign _e_27175 = lhs_n16 | rhs_n16;
    assign _e_27174 = _e_27175;
    assign _e_3903 = \read_at  == _e_3905;
    assign _e_27184 = {\under };
    assign _e_27185 = {_e_3903};
    assign _e_27183 = _e_27184 & _e_27185;
    assign _e_27182 = _e_27183;
    (* src = "src/core.spade:422,52" *)
    
    \ferisc::core::bit_at  \bit_at_7 (.v_i(_e_27182), .s_i(_e_3906), .output__(_e_3900));
    assign lhs_n17 = _e_27174;
    assign rhs_n17 = _e_3900;
    assign _e_27195 = lhs_n17 | rhs_n17;
    assign _e_27194 = _e_27195;
    assign _e_3909 = \s0 [396:263];
    assign _e_3908 = _e_3909[1];
    (* src = "src/core.spade:423,11" *)
    
    \ferisc::core::bit_at  \bit_at_8 (.v_i(_e_3908), .s_i(_e_3911), .output__(_e_3907));
    assign lhs_n18 = _e_27194;
    assign rhs_n18 = _e_3907;
    assign _e_27203 = lhs_n18 | rhs_n18;
    assign _e_27202 = _e_27203;
    assign _e_3914 = \s1 [396:263];
    assign _e_3913 = _e_3914[1];
    (* src = "src/core.spade:423,42" *)
    
    \ferisc::core::bit_at  \bit_at_9 (.v_i(_e_3913), .s_i(_e_3916), .output__(_e_3912));
    assign lhs_n19 = _e_27202;
    assign rhs_n19 = _e_3912;
    assign _e_27211 = lhs_n19 | rhs_n19;
    assign _e_27210 = _e_27211;
    assign _e_3919 = \s2 [396:263];
    assign _e_3918 = _e_3919[1];
    (* src = "src/core.spade:423,73" *)
    
    \ferisc::core::bit_at  \bit_at_10 (.v_i(_e_3918), .s_i(_e_3921), .output__(_e_3917));
    assign lhs_n20 = _e_27210;
    assign rhs_n20 = _e_3917;
    assign _e_27219 = lhs_n20 | rhs_n20;
    assign _e_3873 = _e_27219;
    assign _e_3924 = \s3 [396:263];
    assign _e_3923 = _e_3924[1];
    (* src = "src/core.spade:423,105" *)
    
    \ferisc::core::bit_at  \bit_at_11 (.v_i(_e_3923), .s_i(_e_3926), .output__(_e_3922));
    assign lhs_n21 = _e_3873;
    assign rhs_n21 = _e_3922;
    assign _e_27227 = lhs_n21 | rhs_n21;
    assign _e_3872 = _e_27227;
    assign _e_3931 = {1'd1, _e_3932};
    (* src = "src/core.spade:424,18" *)
    
    \std::option::impl#42::eq[2223]  \eq_9 (.self_i(\wr_addr ), .rhs_i(_e_3931), .output__(_e_3929));
    assign _e_3934 = \s0 [262:229];
    assign _e_3933 = _e_3934[0];
    assign _e_27234 = {_e_3929};
    assign _e_27235 = {_e_3933};
    assign _e_27233 = _e_27234 & _e_27235;
    assign _e_27232 = _e_27233;
    (* src = "src/core.spade:424,11" *)
    
    \ferisc::core::bit_at  \bit_at_12 (.v_i(_e_27232), .s_i(_e_3936), .output__(_e_3927));
    assign lhs_n22 = _e_3872;
    assign rhs_n22 = _e_3927;
    assign _e_27245 = lhs_n22 | rhs_n22;
    assign _e_27244 = _e_27245;
    assign _e_3941 = {1'd1, _e_3942};
    (* src = "src/core.spade:424,71" *)
    
    \std::option::impl#42::eq[2223]  \eq_10 (.self_i(\wr_addr ), .rhs_i(_e_3941), .output__(_e_3939));
    assign _e_3944 = \s1 [262:229];
    assign _e_3943 = _e_3944[0];
    assign _e_27252 = {_e_3939};
    assign _e_27253 = {_e_3943};
    assign _e_27251 = _e_27252 & _e_27253;
    assign _e_3938 = _e_27251;
    (* src = "src/core.spade:424,64" *)
    
    \ferisc::core::bit_at  \bit_at_13 (.v_i(_e_3938), .s_i(_e_3946), .output__(_e_3937));
    assign lhs_n23 = _e_27244;
    assign rhs_n23 = _e_3937;
    assign _e_27263 = lhs_n23 | rhs_n23;
    assign _e_3870 = _e_27263;
    assign _e_3951 = {1'd1, _e_3952};
    (* src = "src/core.spade:425,18" *)
    
    \std::option::impl#42::eq[2223]  \eq_11 (.self_i(\wr_addr ), .rhs_i(_e_3951), .output__(_e_3949));
    assign _e_3954 = \s2 [262:229];
    assign _e_3953 = _e_3954[0];
    assign _e_27270 = {_e_3949};
    assign _e_27271 = {_e_3953};
    assign _e_27269 = _e_27270 & _e_27271;
    assign _e_27268 = _e_27269;
    (* src = "src/core.spade:425,11" *)
    
    \ferisc::core::bit_at  \bit_at_14 (.v_i(_e_27268), .s_i(_e_3956), .output__(_e_3947));
    assign lhs_n24 = _e_3870;
    assign rhs_n24 = _e_3947;
    assign _e_27281 = lhs_n24 | rhs_n24;
    assign _e_27280 = _e_27281;
    assign _e_3961 = {1'd1, _e_3962};
    (* src = "src/core.spade:425,71" *)
    
    \std::option::impl#42::eq[2223]  \eq_12 (.self_i(\wr_addr ), .rhs_i(_e_3961), .output__(_e_3959));
    assign _e_3964 = \s3 [262:229];
    assign _e_3963 = _e_3964[0];
    assign _e_27288 = {_e_3959};
    assign _e_27289 = {_e_3963};
    assign _e_27287 = _e_27288 & _e_27289;
    assign _e_27286 = _e_27287;
    (* src = "src/core.spade:425,64" *)
    
    \ferisc::core::bit_at  \bit_at_15 (.v_i(_e_27286), .s_i(_e_3966), .output__(_e_3957));
    assign lhs_n25 = _e_27280;
    assign rhs_n25 = _e_3957;
    assign _e_27299 = lhs_n25 | rhs_n25;
    assign _e_3868 = _e_27299;
    assign _e_3969 = \s0 [396:263];
    assign _e_3968 = _e_3969[0];
    (* src = "src/core.spade:426,11" *)
    
    \ferisc::core::bit_at  \bit_at_16 (.v_i(_e_3968), .s_i(_e_3971), .output__(_e_3967));
    assign lhs_n26 = _e_3868;
    assign rhs_n26 = _e_3967;
    assign _e_27307 = lhs_n26 | rhs_n26;
    assign _e_3867 = _e_27307;
    assign _e_3974 = \s1 [396:263];
    assign _e_3973 = _e_3974[0];
    (* src = "src/core.spade:426,43" *)
    
    \ferisc::core::bit_at  \bit_at_17 (.v_i(_e_3973), .s_i(_e_3976), .output__(_e_3972));
    assign lhs_n27 = _e_3867;
    assign rhs_n27 = _e_3972;
    assign _e_27315 = lhs_n27 | rhs_n27;
    assign _e_27314 = _e_27315;
    assign _e_3979 = \s2 [396:263];
    assign _e_3978 = _e_3979[0];
    (* src = "src/core.spade:426,75" *)
    
    \ferisc::core::bit_at  \bit_at_18 (.v_i(_e_3978), .s_i(_e_3981), .output__(_e_3977));
    assign lhs_n28 = _e_27314;
    assign rhs_n28 = _e_3977;
    assign _e_27323 = lhs_n28 | rhs_n28;
    assign _e_27322 = _e_27323;
    assign _e_3984 = \s3 [396:263];
    assign _e_3983 = _e_3984[0];
    (* src = "src/core.spade:426,107" *)
    
    \ferisc::core::bit_at  \bit_at_19 (.v_i(_e_3983), .s_i(_e_3986), .output__(_e_3982));
    assign lhs_n29 = _e_27322;
    assign rhs_n29 = _e_3982;
    assign _e_27331 = lhs_n29 | rhs_n29;
    assign \fdebug_set  = _e_27331;
    (* src = "src/core.spade:427,41" *)
    
    \ferisc::core::addr_fdebug  \addr_fdebug_0 (.output__(_e_3992));
    assign _e_3991 = {1'd1, _e_3992};
    (* src = "src/core.spade:427,25" *)
    
    \std::option::impl#42::eq[2223]  \eq_13 (.self_i(\wr_addr ), .rhs_i(_e_3991), .output__(_e_3989));
    assign \fdebug_clr  = _e_3989 ? \wr_data  : _e_3996;
    assign bits_n1 = \fdebug_clr ;
    assign _e_27338 = ~bits_n1;
    assign _e_27337 = _e_27338;
    assign lhs_n30 = \fdebug ;
    assign rhs_n30 = _e_27337;
    assign _e_27345 = lhs_n30 & rhs_n30;
    assign _e_4003 = _e_27345;
    assign lhs_n31 = _e_4003;
    assign rhs_n31 = \fdebug_set ;
    assign _e_27353 = lhs_n31 | rhs_n31;
    assign _e_4002 = _e_27353;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \fdebug  <= _e_4001;
        end
        else begin
            \fdebug  <= _e_4002;
        end
    end
    assign _e_4025 = \s0 [228:195];
    assign _e_4024 = _e_4025[0];
    (* src = "src/core.spade:430,9" *)
    
    \ferisc::core::bit_at  \bit_at_20 (.v_i(_e_4024), .s_i(_e_4027), .output__(_e_4023));
    assign _e_4030 = \s1 [228:195];
    assign _e_4029 = _e_4030[0];
    (* src = "src/core.spade:430,36" *)
    
    \ferisc::core::bit_at  \bit_at_21 (.v_i(_e_4029), .s_i(_e_4032), .output__(_e_4028));
    assign lhs_n32 = _e_4023;
    assign rhs_n32 = _e_4028;
    assign _e_27361 = lhs_n32 | rhs_n32;
    assign _e_4022 = _e_27361;
    assign _e_4035 = \s2 [228:195];
    assign _e_4034 = _e_4035[0];
    (* src = "src/core.spade:430,63" *)
    
    \ferisc::core::bit_at  \bit_at_22 (.v_i(_e_4034), .s_i(_e_4037), .output__(_e_4033));
    assign lhs_n33 = _e_4022;
    assign rhs_n33 = _e_4033;
    assign _e_27369 = lhs_n33 | rhs_n33;
    assign _e_4021 = _e_27369;
    assign _e_4040 = \s3 [228:195];
    assign _e_4039 = _e_4040[0];
    (* src = "src/core.spade:430,90" *)
    
    \ferisc::core::bit_at  \bit_at_23 (.v_i(_e_4039), .s_i(_e_4042), .output__(_e_4038));
    assign lhs_n34 = _e_4021;
    assign rhs_n34 = _e_4038;
    assign _e_27377 = lhs_n34 | rhs_n34;
    assign _e_4020 = _e_27377;
    assign _e_4045 = \s0 [228:195];
    assign _e_4044 = _e_4045[1];
    (* src = "src/core.spade:431,11" *)
    
    \ferisc::core::bit_at  \bit_at_24 (.v_i(_e_4044), .s_i(_e_4047), .output__(_e_4043));
    assign lhs_n35 = _e_4020;
    assign rhs_n35 = _e_4043;
    assign _e_27385 = lhs_n35 | rhs_n35;
    assign _e_27384 = _e_27385;
    assign _e_4050 = \s1 [228:195];
    assign _e_4049 = _e_4050[1];
    (* src = "src/core.spade:431,39" *)
    
    \ferisc::core::bit_at  \bit_at_25 (.v_i(_e_4049), .s_i(_e_4052), .output__(_e_4048));
    assign lhs_n36 = _e_27384;
    assign rhs_n36 = _e_4048;
    assign _e_27393 = lhs_n36 | rhs_n36;
    assign _e_4018 = _e_27393;
    assign _e_4055 = \s2 [228:195];
    assign _e_4054 = _e_4055[1];
    (* src = "src/core.spade:431,67" *)
    
    \ferisc::core::bit_at  \bit_at_26 (.v_i(_e_4054), .s_i(_e_4057), .output__(_e_4053));
    assign lhs_n37 = _e_4018;
    assign rhs_n37 = _e_4053;
    assign _e_27401 = lhs_n37 | rhs_n37;
    assign _e_27400 = _e_27401;
    assign _e_4060 = \s3 [228:195];
    assign _e_4059 = _e_4060[1];
    (* src = "src/core.spade:431,96" *)
    
    \ferisc::core::bit_at  \bit_at_27 (.v_i(_e_4059), .s_i(_e_4062), .output__(_e_4058));
    assign lhs_n38 = _e_27400;
    assign rhs_n38 = _e_4058;
    assign _e_27409 = lhs_n38 | rhs_n38;
    assign _e_27408 = _e_27409;
    assign _e_4065 = \s0 [262:229];
    assign _e_4064 = _e_4065[0];
    (* src = "src/core.spade:432,11" *)
    
    \ferisc::core::bit_at  \bit_at_28 (.v_i(_e_4064), .s_i(_e_4067), .output__(_e_4063));
    assign lhs_n39 = _e_27408;
    assign rhs_n39 = _e_4063;
    assign _e_27417 = lhs_n39 | rhs_n39;
    assign _e_27416 = _e_27417;
    assign _e_4070 = \s1 [262:229];
    assign _e_4069 = _e_4070[0];
    (* src = "src/core.spade:432,39" *)
    
    \ferisc::core::bit_at  \bit_at_29 (.v_i(_e_4069), .s_i(_e_4072), .output__(_e_4068));
    assign lhs_n40 = _e_27416;
    assign rhs_n40 = _e_4068;
    assign _e_27425 = lhs_n40 | rhs_n40;
    assign _e_4014 = _e_27425;
    assign _e_4075 = \s2 [262:229];
    assign _e_4074 = _e_4075[0];
    (* src = "src/core.spade:432,67" *)
    
    \ferisc::core::bit_at  \bit_at_30 (.v_i(_e_4074), .s_i(_e_4077), .output__(_e_4073));
    assign lhs_n41 = _e_4014;
    assign rhs_n41 = _e_4073;
    assign _e_27433 = lhs_n41 | rhs_n41;
    assign _e_4013 = _e_27433;
    assign _e_4080 = \s3 [262:229];
    assign _e_4079 = _e_4080[0];
    (* src = "src/core.spade:432,95" *)
    
    \ferisc::core::bit_at  \bit_at_31 (.v_i(_e_4079), .s_i(_e_4082), .output__(_e_4078));
    assign lhs_n42 = _e_4013;
    assign rhs_n42 = _e_4078;
    assign _e_27441 = lhs_n42 | rhs_n42;
    assign _e_4012 = _e_27441;
    assign _e_4085 = \s0 [262:229];
    assign _e_4084 = _e_4085[1];
    (* src = "src/core.spade:433,11" *)
    
    \ferisc::core::bit_at  \bit_at_32 (.v_i(_e_4084), .s_i(_e_4087), .output__(_e_4083));
    assign lhs_n43 = _e_4012;
    assign rhs_n43 = _e_4083;
    assign _e_27449 = lhs_n43 | rhs_n43;
    assign _e_4011 = _e_27449;
    assign _e_4090 = \s1 [262:229];
    assign _e_4089 = _e_4090[1];
    (* src = "src/core.spade:433,40" *)
    
    \ferisc::core::bit_at  \bit_at_33 (.v_i(_e_4089), .s_i(_e_4092), .output__(_e_4088));
    assign lhs_n44 = _e_4011;
    assign rhs_n44 = _e_4088;
    assign _e_27457 = lhs_n44 | rhs_n44;
    assign _e_27456 = _e_27457;
    assign _e_4095 = \s2 [262:229];
    assign _e_4094 = _e_4095[1];
    (* src = "src/core.spade:433,69" *)
    
    \ferisc::core::bit_at  \bit_at_34 (.v_i(_e_4094), .s_i(_e_4097), .output__(_e_4093));
    assign lhs_n45 = _e_27456;
    assign rhs_n45 = _e_4093;
    assign _e_27465 = lhs_n45 | rhs_n45;
    assign _e_4009 = _e_27465;
    assign _e_4100 = \s3 [262:229];
    assign _e_4099 = _e_4100[1];
    (* src = "src/core.spade:433,98" *)
    
    \ferisc::core::bit_at  \bit_at_35 (.v_i(_e_4099), .s_i(_e_4102), .output__(_e_4098));
    assign lhs_n46 = _e_4009;
    assign rhs_n46 = _e_4098;
    assign _e_27473 = lhs_n46 | rhs_n46;
    assign \fstat  = _e_27473;
    assign _e_27478 = a_n4 < _e_4107;
    assign _e_4109 = {16'b0, \imem_rd_data };
    (* src = "src/core.spade:436,20" *)
    
    \ferisc::core::addr_ctrl  \addr_ctrl_1 (.output__(_e_4114));
    assign _e_27480 = a_n4 == _e_4114;
    assign _e_4116 = {28'b0, \enable };
    (* src = "src/core.spade:438,20" *)
    
    \ferisc::core::addr_fstat  \addr_fstat_0 (.output__(_e_4121));
    assign _e_4119 = a_n4 == _e_4121;
    (* src = "src/core.spade:440,20" *)
    
    \ferisc::core::addr_irq  \addr_irq_1 (.output__(_e_4127));
    assign _e_4125 = a_n4 == _e_4127;
    assign _e_4129 = {24'b0, \irq };
    (* src = "src/core.spade:442,20" *)
    
    \ferisc::core::addr_padout  \addr_padout_0 (.output__(_e_4134));
    assign _e_4132 = a_n4 == _e_4134;
    (* src = "src/core.spade:443,14" *)
    
    \std::num::impl#32::concat[2202]  \concat_2 (.self_i(\pad_dir ), .other_i(\pad_out ), .output__(_e_4137));
    assign _e_4136 = _e_4137;
    (* src = "src/core.spade:444,20" *)
    
    \ferisc::core::addr_padin  \addr_padin_0 (.output__(_e_4143));
    assign _e_4141 = a_n4 == _e_4143;
    assign _e_4145 = {16'b0, \in_vec };
    (* src = "src/core.spade:446,20" *)
    
    \ferisc::core::addr_id  \addr_id_0 (.output__(_e_4150));
    assign _e_27490 = a_n4 == _e_4150;
    (* src = "src/core.spade:447,9" *)
    
    \ferisc::core::id_value  \id_value_0 (.output__(_e_4152));
    (* src = "src/core.spade:448,20" *)
    
    \ferisc::core::addr_fdebug  \addr_fdebug_1 (.output__(_e_4156));
    assign _e_4154 = a_n4 == _e_4156;
    (* src = "src/core.spade:450,20" *)
    
    \ferisc::core::addr_imem_page  \addr_imem_page_1 (.output__(_e_4162));
    assign _e_4160 = a_n4 == _e_4162;
    assign _e_4164 = {24'b0, \imem_page };
    (* src = "src/core.spade:452,20" *)
    
    \ferisc::core::addr_host_cfg  \addr_host_cfg_1 (.output__(_e_4169));
    assign _e_4167 = a_n4 == _e_4169;
    assign _e_4176 = \s0 [34:3];
    assign _e_4178 = \s1 [34:3];
    assign lhs_n47 = _e_4176;
    assign rhs_n47 = _e_4178;
    assign _e_27501 = lhs_n47 | rhs_n47;
    assign _e_4175 = _e_27501;
    assign _e_4180 = \s2 [34:3];
    assign lhs_n48 = _e_4175;
    assign rhs_n48 = _e_4180;
    assign _e_27509 = lhs_n48 | rhs_n48;
    assign _e_4174 = _e_27509;
    assign _e_4182 = \s3 [34:3];
    assign lhs_n49 = _e_4174;
    assign rhs_n49 = _e_4182;
    assign _e_27517 = lhs_n49 | rhs_n49;
    assign _e_4173 = _e_27517;
    assign _e_4166 = _e_4167 ? \host_cfg  : _e_4173;
    assign _e_4159 = _e_4160 ? _e_4164 : _e_4166;
    assign _e_4153 = _e_4154 ? \fdebug  : _e_4159;
    assign _e_4147 = _e_27490 ? _e_4152 : _e_4153;
    assign _e_4140 = _e_4141 ? _e_4145 : _e_4147;
    assign _e_4131 = _e_4132 ? _e_4136 : _e_4140;
    assign _e_4124 = _e_4125 ? _e_4129 : _e_4131;
    assign _e_4118 = _e_4119 ? \fstat  : _e_4124;
    assign _e_4111 = _e_27480 ? _e_4116 : _e_4118;
    assign \rd_data  = _e_27478 ? _e_4109 : _e_4111;
    (* src = "src/core.spade:459,16" *)
    
    \ferisc::host::host_spi  \host_spi_0 (.clk_i(\clk ), .rst_i(\rst ), .sck_i(\host_sck ), .csn_i(\host_csn ), .din_i(\host_din ), .quad_i(\quad ), .rd_data_i(\rd_data ), .output__(\host ));
    assign _e_4197 = \host [3:0];
    assign _e_4194 = {\pad_out , \pad_dir , _e_4197, \quad };
    assign __n9 = \link_turn ;
    assign __n10 = \rd_sel ;
    assign output__ = _e_4194;
endmodule


module \ferisc::ram::latch_ram[2267]  (
        input clk_i,
        input we_i,
        input[2:0] addr_i,
        input odd_next_i,
        input[31:0] data_i,
        output[255:0] output__
    );
    `COCOTB_CODE( ferisc::ram::latch_ram[2267] )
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
    logic[255:0] _e_27524;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27525_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27523;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27523_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] \q_mut ;
    (* src = "src/ram.spade:30,10" *)
    logic[255:0] _e_4211;
    
    assign _e_27524 = _e_27525_mut;
    assign _e_27523 = {_e_27524};
    assign {_e_27525_mut} = _e_27523_mut;
    assign _e_27523_mut[255:0] = \q_mut ;
    (* src = "src/ram.spade:29,13" *)
    
    ferisc_latch_ram#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_latch_ram_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .odd_next(\odd_next ), .data(\data ), .q(\q_mut ));
    assign _e_4211 = \q_mut ;
    assign output__ = _e_4211;
endmodule


module \ferisc::ram::read_port[2268]  (
        input[255:0] words_i,
        input[2:0] addr_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::ram::read_port[2268] )
    logic[255:0] \words ;
    assign \words  = words_i;
    logic[2:0] \addr ;
    assign \addr  = addr_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27530;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27531_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27529;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27529_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] \q_mut ;
    (* src = "src/ram.spade:49,10" *)
    logic[31:0] _e_4221;
    
    assign _e_27530 = _e_27531_mut;
    assign _e_27529 = {_e_27530};
    assign {_e_27531_mut} = _e_27529_mut;
    assign _e_27529_mut[31:0] = \q_mut ;
    (* src = "src/ram.spade:48,13" *)
    
    ferisc_read_port#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_read_port_0 (.words(\words ), .addr(\addr ), .q(\q_mut ));
    assign _e_4221 = \q_mut ;
    assign output__ = _e_4221;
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
    logic[15:0] _e_27536;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27537_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27535;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27535_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] \q_mut ;
    (* src = "src/ram.spade:61,10" *)
    logic[15:0] _e_4233;
    
    assign _e_27536 = _e_27537_mut;
    assign _e_27535 = {_e_27536};
    assign {_e_27537_mut} = _e_27535_mut;
    assign _e_27535_mut[15:0] = \q_mut ;
    (* src = "src/ram.spade:60,13" *)
    
    ferisc_imem \ferisc_imem_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .data(\data ), .q(\q_mut ));
    assign _e_4233 = \q_mut ;
    assign output__ = _e_4233;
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
    (* src = "src/fpga.spade:17,34" *)
    logic _e_6605;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_6606_mut;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_4236;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_4236_mut;
    (* src = "src/fpga.spade:17,9" *)
    logic \clk_200 ;
    (* src = "src/fpga.spade:17,9" *)
    logic \clk_200_out_mut ;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6607;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6608_mut;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_4243;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_4243_mut;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked ;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked_out_mut ;
    localparam[0:0] _e_4250 = 0;
    (* src = "src/fpga.spade:22,18" *)
    reg \locked_meta ;
    localparam[0:0] _e_4254 = 0;
    (* src = "src/fpga.spade:23,18" *)
    reg \locked_sync ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27542;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27541;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \rst ;
    localparam[15:0] _e_4262 = 0;
    localparam[3:0] _e_4268 = 1;
    localparam[3:0] _e_4270 = 0;
    (* src = "src/fpga.spade:26,69" *)
    logic[3:0] _e_4265;
    (* src = "src/fpga.spade:26,16" *)
    logic[36:0] \pads ;
    (* src = "src/fpga.spade:27,20" *)
    logic[3:0] _e_4275;
    localparam[3:0] _e_4277 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_27551;
    logic[3:0] _e_27550;
    localparam[3:0] _e_4278 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27556;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_4282;
    localparam[15:0] _e_4284 = 8;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_4281;
    (* src = "src/fpga.spade:28,28" *)
    logic[3:0] _e_4280;
    localparam[5:0] _e_4286 = 0;
    
    assign _e_6605 = _e_6606_mut;
    assign _e_4236 = {_e_6605};
    assign {_e_6606_mut} = _e_4236_mut;
    assign \clk_200  = _e_4236;
    assign _e_4236_mut = \clk_200_out_mut ;
    
    assign _e_6607 = _e_6608_mut;
    assign _e_4243 = {_e_6607};
    assign {_e_6608_mut} = _e_4243_mut;
    assign \locked  = _e_4243;
    assign _e_4243_mut = \locked_out_mut ;
    (* src = "src/fpga.spade:19,5" *)
    
    clk_wiz_200 \clk_wiz_200_0 (.clk_in1(\clk ), .clk_out1(\clk_200_out_mut ), .locked(\locked_out_mut ));
    initial begin
        \locked_meta  = 'b0;
    end
    always @(posedge \clk_200 ) begin
        \locked_meta  <= \locked ;
    end
    initial begin
        \locked_sync  = 'b0;
    end
    always @(posedge \clk_200 ) begin
        \locked_sync  <= \locked_meta ;
    end
    assign _e_27542 = {\locked_sync };
    assign _e_27541 = ~_e_27542;
    assign \rst  = _e_27541;
    assign _e_4265 = \ja_mosi  ? _e_4268 : _e_4270;
    (* src = "src/fpga.spade:26,16" *)
    
    \ferisc::core::ferisc_core  \ferisc_core_0 (.clk_i(\clk_200 ), .rst_i(\rst ), .in_vec_i(_e_4262), .host_sck_i(\ja_sck ), .host_csn_i(\ja_csn ), .host_din_i(_e_4265), .output__(\pads ));
    assign _e_4275 = \pads [4:1];
    assign \lhs  = _e_4275;
    assign \rhs  = _e_4277;
    assign _e_27551 = \lhs  & \rhs ;
    assign _e_27550 = _e_27551;
    assign _e_27556 = _e_27550 == _e_4278;
    assign \ja_miso_mut  = _e_27556;
    assign _e_4282 = \pads [36:21];
    assign _e_4281 = _e_4282 >> _e_4284;
    assign _e_4280 = _e_4281[3:0];
    assign \leds_4bits_tri_o_mut  = _e_4280;
    assign \rgbleds_6bits_tri_o_mut  = _e_4286;
    
endmodule


module \ferisc::sm::is_op  (
        input[15:0] instr_i,
        input[2:0] op_i,
        output output__
    );
    `COCOTB_CODE( ferisc::sm::is_op )
    logic[15:0] \instr ;
    assign \instr  = instr_i;
    logic[2:0] \op ;
    assign \op  = op_i;
    localparam[15:0] _e_4291 = 13;
    (* src = "src/sm.spade:106,31" *)
    logic[15:0] _e_4289;
    (* src = "src/sm.spade:106,25" *)
    logic[2:0] \code ;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4293;
    assign _e_4289 = \instr  >> _e_4291;
    assign \code  = _e_4289[2:0];
    assign _e_4293 = \code  == \op ;
    assign output__ = _e_4293;
endmodule


module \ferisc::sm::count_of  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::sm::count_of )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_4300 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27560;
    localparam[5:0] _e_4302 = 32;
    logic[5:0] _e_4304;
    (* src = "src/sm.spade:112,5" *)
    logic[5:0] _e_4297;
    assign _e_27560 = \field  == _e_4300;
    assign _e_4304 = {1'b0, \field };
    assign _e_4297 = _e_27560 ? _e_4302 : _e_4304;
    assign output__ = _e_4297;
endmodule


module \ferisc::sm::crc_step  (
        input[31:0] crc_i,
        input[31:0] poly_i,
        input d_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::sm::crc_step )
    logic[31:0] \crc ;
    assign \crc  = crc_i;
    logic[31:0] \poly ;
    assign \poly  = poly_i;
    logic \d ;
    assign \d  = d_i;
    localparam[31:0] _e_4311 = 32'd31;
    (* src = "src/sm.spade:118,21" *)
    logic[31:0] _e_4309;
    localparam[31:0] _e_4312 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4308;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic \feedback ;
    localparam[31:0] _e_4317 = 32'd1;
    (* src = "src/sm.spade:119,19" *)
    logic[31:0] \shifted ;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:417,34" *)
    logic[31:0] _e_27569;
    logic[31:0] _e_27568;
    (* src = "src/sm.spade:120,5" *)
    logic[31:0] _e_4319;
    assign _e_4309 = \crc  >> _e_4311;
    assign _e_4308 = _e_4309 == _e_4312;
    assign \feedback  = _e_4308 != \d ;
    assign \shifted  = \crc  << _e_4317;
    assign \lhs  = \shifted ;
    assign \rhs  = \poly ;
    assign _e_27569 = \lhs  ^ \rhs ;
    assign _e_27568 = _e_27569;
    assign _e_4319 = \feedback  ? _e_27568 : \shifted ;
    assign output__ = _e_4319;
endmodule


module \ferisc::sm::sm  (
        input clk_i,
        input rst_i,
        input[166:0] cfg_i,
        input[93:0] i_i,
        output[133:0] output__
    );
    `COCOTB_CODE( ferisc::sm::sm )
    logic \clk ;
    assign \clk  = clk_i;
    logic \rst ;
    assign \rst  = rst_i;
    logic[166:0] \cfg ;
    assign \cfg  = cfg_i;
    logic[93:0] \i ;
    assign \i  = i_i;
    (* src = "src/sm.spade:125,19" *)
    logic _e_4329;
    (* src = "src/sm.spade:125,31" *)
    logic[16:0] _e_27577;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] \_ ;
    logic _e_27579;
    localparam[0:0] _e_27580 = 1;
    logic _e_27581;
    localparam[0:0] _e_27576 = 1;
    logic _e_27582;
    localparam[0:0] _e_27578 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_4331;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27590;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27591;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27589;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \running ;
    localparam[16:0] _e_4337 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \tick ;
    logic[7:0] _e_4340;
    (* src = "src/sm.spade:133,51" *)
    logic[7:0] _e_4343;
    logic[7:0] _e_4342;
    (* src = "src/sm.spade:133,29" *)
    logic[8:0] \frac_sum ;
    localparam[8:0] _e_4349 = 8;
    (* src = "src/sm.spade:134,37" *)
    logic[8:0] _e_4347;
    logic[16:0] \frac_carry ;
    localparam[16:0] _e_4354 = 0;
    (* src = "src/sm.spade:136,12" *)
    logic _e_4356;
    localparam[16:0] _e_4359 = 0;
    (* src = "src/sm.spade:138,19" *)
    logic _e_4361;
    (* src = "src/sm.spade:141,34" *)
    logic[15:0] _e_4371;
    logic[16:0] _e_4370;
    (* src = "src/sm.spade:141,19" *)
    logic[17:0] _e_4369;
    (* src = "src/sm.spade:141,13" *)
    logic[16:0] _e_4368;
    localparam[16:0] _e_4377 = 1;
    (* src = "src/sm.spade:143,13" *)
    logic[16:0] _e_4375;
    (* src = "src/sm.spade:140,16" *)
    logic[16:0] _e_4365;
    (* src = "src/sm.spade:138,16" *)
    logic[16:0] _e_4360;
    (* src = "src/sm.spade:136,9" *)
    logic[16:0] _e_4355;
    (* src = "src/sm.spade:135,14" *)
    reg[16:0] \div_counter ;
    localparam[7:0] _e_4381 = 0;
    (* src = "src/sm.spade:146,12" *)
    logic _e_4383;
    localparam[7:0] _e_4386 = 0;
    (* src = "src/sm.spade:146,38" *)
    logic _e_4389;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27602;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27601;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27600;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27610;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27611;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27609;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4388;
    (* src = "src/sm.spade:146,74" *)
    logic[7:0] _e_4396;
    (* src = "src/sm.spade:146,35" *)
    logic[7:0] _e_4387;
    (* src = "src/sm.spade:146,9" *)
    logic[7:0] _e_4382;
    (* src = "src/sm.spade:145,14" *)
    reg[7:0] \div_frac ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27620;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27621;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27619;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4400;
    (* src = "src/sm.spade:148,36" *)
    logic _e_4404;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27630;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27629;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27628;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27638;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27639;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27637;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4399;
    (* src = "src/sm.spade:148,50" *)
    logic _e_4407;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27648;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27647;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4406;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27656;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27657;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27655;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \step ;
    localparam[4:0] _e_4412 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \in_delay ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27668;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27667;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27666;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27676;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27677;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27675;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \issue ;
    (* src = "src/sm.spade:156,23" *)
    logic[16:0] _e_4420;
    (* src = "src/sm.spade:157,9" *)
    logic[15:0] \f ;
    logic _e_6610;
    localparam[0:0] _e_6611 = 1;
    logic _e_6612;
    logic _e_6614;
    (* src = "src/sm.spade:158,17" *)
    logic[15:0] _e_4426;
    (* src = "src/sm.spade:156,17" *)
    logic[15:0] \instr ;
    localparam[15:0] _e_4432 = 13;
    (* src = "src/sm.spade:160,29" *)
    logic[15:0] _e_4430;
    (* src = "src/sm.spade:160,23" *)
    logic[2:0] __n1;
    localparam[15:0] _e_4437 = 8;
    (* src = "src/sm.spade:161,29" *)
    logic[15:0] _e_4435;
    (* src = "src/sm.spade:161,23" *)
    logic[4:0] \sd ;
    localparam[15:0] _e_4442 = 5;
    (* src = "src/sm.spade:162,30" *)
    logic[15:0] _e_4440;
    (* src = "src/sm.spade:162,24" *)
    logic[2:0] \hi3 ;
    (* src = "src/sm.spade:163,24" *)
    logic[4:0] \lo5 ;
    localparam[15:0] _e_4451 = 7;
    (* src = "src/sm.spade:164,17" *)
    logic[15:0] _e_4449;
    localparam[15:0] _e_4452 = 1;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27687;
    logic[15:0] _e_4448;
    localparam[15:0] _e_4453 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \is_pull ;
    localparam[15:0] _e_4459 = 6;
    (* src = "src/sm.spade:165,17" *)
    logic[15:0] _e_4457;
    localparam[15:0] _e_4460 = 1;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27697;
    logic[15:0] _e_4456;
    localparam[15:0] _e_4461 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \bit6 ;
    localparam[15:0] _e_4467 = 5;
    (* src = "src/sm.spade:166,17" *)
    logic[15:0] _e_4465;
    localparam[15:0] _e_4468 = 1;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27707;
    logic[15:0] _e_4464;
    localparam[15:0] _e_4469 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \bit5 ;
    (* src = "src/sm.spade:168,33" *)
    logic[2:0] _e_4473;
    localparam[2:0] _e_4475 = 5;
    (* src = "<compiler dir>/core/ops.spade:464,9" *)
    logic _e_4472;
    localparam[2:0] _e_4477 = 5;
    (* src = "src/sm.spade:168,69" *)
    logic[2:0] _e_4479;
    (* src = "src/sm.spade:168,30" *)
    logic[2:0] \side_bits ;
    localparam[2:0] _e_4483 = 5;
    (* src = "src/sm.spade:169,31" *)
    logic[2:0] \delay_bits ;
    logic[5:0] _e_4488;
    logic[5:0] _e_4490;
    (* src = "src/sm.spade:170,35" *)
    logic[5:0] _e_4487;
    (* src = "src/sm.spade:170,29" *)
    logic[4:0] \side_val ;
    logic[5:0] _e_4497;
    (* src = "src/sm.spade:171,41" *)
    logic[31:0] _e_4496;
    (* src = "src/sm.spade:171,35" *)
    logic[4:0] _e_4495;
    logic[4:0] lhs_n3;
    logic[4:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_27719;
    logic[4:0] \delay_val ;
    (* src = "src/sm.spade:173,15" *)
    logic[5:0] \cnt ;
    (* src = "src/sm.spade:174,20" *)
    logic[31:0] \cnt_mask ;
    (* src = "src/sm.spade:175,41" *)
    logic[15:0] _e_4508;
    (* src = "src/sm.spade:175,51" *)
    logic[3:0] _e_4510;
    (* src = "src/sm.spade:175,34" *)
    logic[15:0] _e_4507;
    logic[31:0] \in_pins ;
    (* src = "src/sm.spade:176,38" *)
    logic[5:0] _e_4515;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic \osr_exhausted ;
    (* src = "src/sm.spade:177,31" *)
    logic _e_4519;
    localparam[31:0] _e_4522 = 32'd4294967295;
    localparam[31:0] _e_4524 = 32'd0;
    (* src = "src/sm.spade:177,28" *)
    logic[31:0] \status ;
    (* src = "src/sm.spade:186,21" *)
    logic _e_4528;
    localparam[2:0] _e_4532 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4530;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27730;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27731;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27729;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4527;
    localparam[2:0] _e_4535 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27738;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27742;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27743;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27741;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_out ;
    (* src = "src/sm.spade:187,20" *)
    logic _e_4539;
    localparam[2:0] _e_4543 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4541;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27754;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27755;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27753;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4538;
    localparam[2:0] _e_4546 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27762;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27766;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27767;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27765;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_in ;
    (* src = "src/sm.spade:188,22" *)
    logic _e_4551;
    (* src = "src/sm.spade:188,37" *)
    logic _e_4553;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27776;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27777;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27775;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27774;
    localparam[2:0] _e_4557 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27784;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27788;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27789;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27787;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4549;
    localparam[2:0] _e_4560 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27796;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27800;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27801;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27799;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_set ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27810;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27811;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27809;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27808;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27820;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27821;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27819;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \coded ;
    (* src = "src/sm.spade:190,17" *)
    logic \manch ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27830;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27829;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4573;
    (* src = "src/sm.spade:191,31" *)
    logic[2:0] _e_4576;
    localparam[2:0] _e_4578 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_4575;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27840;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27841;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27839;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4572;
    (* src = "src/sm.spade:191,62" *)
    logic[2:0] _e_4581;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_27848;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27852;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27853;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27851;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \stuff_due ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27862;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27861;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4589;
    (* src = "src/sm.spade:192,30" *)
    logic _e_4586;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27870;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27871;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27869;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \manch_due ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27880;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27881;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27879;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \extra_due ;
    localparam[4:0] _e_4600 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \pace_wait ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27892;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27893;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27891;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27890;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27902;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27901;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27900;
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
    logic \slot ;
    (* src = "src/sm.spade:196,50" *)
    logic _e_4615;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27930;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27931;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27929;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4613;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27940;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27941;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27939;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_drives ;
    (* src = "src/sm.spade:197,49" *)
    logic _e_4622;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27950;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27951;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27949;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27948;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27960;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27961;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27959;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_checks ;
    localparam[31:0] _e_4628 = 32'd1;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27971;
    logic[31:0] _e_27970;
    localparam[31:0] _e_4629 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sample ;
    (* src = "src/sm.spade:201,25" *)
    logic _e_4632;
    (* src = "src/sm.spade:201,42" *)
    logic _e_4636;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27980;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27979;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27978;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27988;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27989;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27987;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4635;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27998;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27997;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27996;
    (* src = "src/sm.spade:201,22" *)
    logic \stuff_line ;
    (* src = "src/sm.spade:204,22" *)
    logic \extra_line ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28006;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28007;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28005;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28004;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28016;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28015;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4657;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28024;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28025;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28023;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4653;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_4659;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28036;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28037;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28035;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4652;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28046;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28047;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28045;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4666;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28056;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28055;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4669;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28064;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28065;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28063;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28062;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28074;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28073;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4671;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28082;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28083;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28081;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4664;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28092;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28093;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28091;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28090;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28100;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28104;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28105;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28103;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28102;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28114;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28115;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28113;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \stuff_err ;
    (* src = "src/sm.spade:208,24" *)
    logic _e_4682;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28124;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28125;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28123;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4680;
    (* src = "src/sm.spade:208,39" *)
    logic _e_4684;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28134;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28135;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28133;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4679;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_28142;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28146;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28147;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28145;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \edge ;
    localparam[31:0] _e_4692 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \x_zero ;
    (* src = "src/sm.spade:212,35" *)
    logic[3:0] _e_4695;
    (* src = "src/sm.spade:212,29" *)
    logic[2:0] \jmp_flag ;
    localparam[2:0] _e_6616 = 0;
    logic _e_6615;
    localparam[0:0] _e_4701 = 1;
    localparam[2:0] _e_6618 = 1;
    logic _e_6617;
    localparam[2:0] _e_6620 = 2;
    logic _e_6619;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28158;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28157;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4705;
    localparam[2:0] _e_6622 = 3;
    logic _e_6621;
    localparam[31:0] _e_4710 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28164;
    localparam[2:0] _e_6624 = 4;
    logic _e_6623;
    localparam[31:0] _e_4714 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_4712;
    localparam[2:0] _e_6626 = 5;
    logic _e_6625;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_4716;
    localparam[2:0] _e_6628 = 6;
    logic _e_6627;
    (* src = "src/sm.spade:220,17" *)
    logic _e_4721;
    (* src = "src/sm.spade:220,36" *)
    logic[7:0] _e_4725;
    (* src = "src/sm.spade:220,31" *)
    logic _e_4724;
    (* src = "src/sm.spade:220,68" *)
    logic[15:0] _e_4730;
    (* src = "src/sm.spade:220,78" *)
    logic[3:0] _e_4732;
    (* src = "src/sm.spade:220,62" *)
    logic _e_4729;
    (* src = "src/sm.spade:220,14" *)
    logic _e_4720;
    localparam[0:0] _e_6629 = 1;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28172;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28171;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28170;
    (* src = "src/sm.spade:213,21" *)
    logic \jmp_taken ;
    (* src = "src/sm.spade:225,32" *)
    logic[3:0] \wait_index4 ;
    (* src = "src/sm.spade:226,32" *)
    logic[2:0] \wait_index3 ;
    localparam[15:0] _e_4747 = 5;
    (* src = "src/sm.spade:227,35" *)
    logic[15:0] _e_4745;
    (* src = "src/sm.spade:227,29" *)
    logic[1:0] \wait_src ;
    localparam[1:0] _e_6631 = 0;
    logic _e_6630;
    (* src = "src/sm.spade:229,25" *)
    logic[15:0] _e_4754;
    (* src = "src/sm.spade:229,19" *)
    logic _e_4753;
    (* src = "src/sm.spade:229,14" *)
    logic[1:0] _e_4752;
    localparam[1:0] _e_6633 = 1;
    logic _e_6632;
    (* src = "src/sm.spade:230,32" *)
    logic[15:0] _e_4761;
    (* src = "src/sm.spade:230,42" *)
    logic[3:0] _e_4763;
    (* src = "src/sm.spade:230,25" *)
    logic[15:0] _e_4760;
    (* src = "src/sm.spade:230,19" *)
    logic _e_4759;
    (* src = "src/sm.spade:230,14" *)
    logic[1:0] _e_4758;
    localparam[1:0] _e_6635 = 2;
    logic _e_6634;
    (* src = "src/sm.spade:231,24" *)
    logic[7:0] _e_4769;
    (* src = "src/sm.spade:231,19" *)
    logic _e_4768;
    (* src = "src/sm.spade:231,14" *)
    logic[1:0] _e_4767;
    localparam[0:0] _e_6636 = 1;
    (* src = "src/sm.spade:232,14" *)
    logic[1:0] _e_4773;
    (* src = "src/sm.spade:228,22" *)
    logic[1:0] \wait_level ;
    (* src = "src/sm.spade:235,9" *)
    logic \level ;
    logic _e_6638;
    localparam[0:0] _e_6639 = 1;
    logic _e_6640;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28178;
    logic _e_6642;
    localparam[0:0] _e_4783 = 0;
    (* src = "src/sm.spade:234,19" *)
    logic \wait_ok ;
    (* src = "src/sm.spade:242,24" *)
    logic _e_4786;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28182;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28183;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28181;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_expired ;
    (* src = "src/sm.spade:245,46" *)
    logic _e_4795;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_4798;
    (* src = "src/sm.spade:245,43" *)
    logic _e_4794;
    (* src = "src/sm.spade:245,18" *)
    logic \rx_bit ;
    localparam[2:0] _e_6644 = 0;
    logic _e_6643;
    localparam[31:0] _e_4813 = 32'd1;
    localparam[31:0] _e_4815 = 32'd0;
    (* src = "src/sm.spade:247,28" *)
    logic[31:0] _e_4810;
    (* src = "src/sm.spade:247,14" *)
    logic[31:0] _e_4807;
    localparam[2:0] _e_6646 = 1;
    logic _e_6645;
    localparam[2:0] _e_6648 = 2;
    logic _e_6647;
    localparam[2:0] _e_6650 = 6;
    logic _e_6649;
    localparam[2:0] _e_6652 = 7;
    logic _e_6651;
    localparam[0:0] _e_6653 = 1;
    localparam[31:0] _e_4827 = 32'd0;
    (* src = "src/sm.spade:246,18" *)
    logic[31:0] \in_src ;
    logic[31:0] lhs_n5;
    logic[31:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28195;
    logic[31:0] \in_data ;
    (* src = "src/sm.spade:255,20" *)
    logic[5:0] \in_count ;
    (* src = "src/sm.spade:258,46" *)
    logic[5:0] _e_4840;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_28200;
    localparam[5:0] _e_4843 = 0;
    (* src = "src/sm.spade:258,77" *)
    logic[5:0] _e_4846;
    (* src = "src/sm.spade:258,77" *)
    logic[5:0] _e_4845;
    (* src = "src/sm.spade:258,30" *)
    logic[5:0] \push_need ;
    (* src = "src/sm.spade:259,23" *)
    logic _e_4851;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_4853;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28206;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28207;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28205;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \in_autopush ;
    (* src = "src/sm.spade:260,35" *)
    logic _e_4859;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28216;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28217;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28215;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \in_stall ;
    (* src = "src/sm.spade:263,22" *)
    logic _e_4863;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28226;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28227;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28225;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \out_refill ;
    (* src = "src/sm.spade:264,35" *)
    logic _e_4869;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28236;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28237;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28235;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \out_stall ;
    (* src = "src/sm.spade:265,35" *)
    logic[31:0] _e_4875;
    (* src = "src/sm.spade:265,19" *)
    logic[31:0] \osr_src ;
    localparam[5:0] _e_4883 = 0;
    (* src = "src/sm.spade:266,25" *)
    logic[5:0] \osr_count_src ;
    (* src = "src/sm.spade:268,21" *)
    logic _e_4888;
    localparam[31:0] _e_4894 = 32'd1;
    logic[31:0] lhs_n6;
    logic[31:0] rhs_n6;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28247;
    logic[31:0] _e_4892;
    localparam[31:0] _e_4895 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4891;
    localparam[31:0] _e_4900 = 32'd31;
    (* src = "src/sm.spade:268,71" *)
    logic[31:0] _e_4898;
    localparam[31:0] _e_4901 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28254;
    (* src = "src/sm.spade:268,18" *)
    logic \tx_bit ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28258;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28257;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4906;
    (* src = "src/sm.spade:269,48" *)
    logic _e_4909;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28264;
    (* src = "src/sm.spade:269,45" *)
    logic _e_4908;
    (* src = "src/sm.spade:269,19" *)
    logic \tx_line ;
    localparam[2:0] _e_4920 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \is_in ;
    (* src = "src/sm.spade:276,32" *)
    logic _e_4925;
    (* src = "src/sm.spade:276,54" *)
    logic _e_4928;
    (* src = "src/sm.spade:276,21" *)
    logic \rot_right ;
    (* src = "src/sm.spade:278,12" *)
    logic _e_4935;
    logic[31:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28270;
    logic[31:0] _e_4941;
    logic[31:0] lhs_n7;
    logic[31:0] rhs_n7;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28277;
    logic[31:0] _e_4939;
    logic[31:0] lhs_n8;
    logic[31:0] rhs_n8;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28285;
    logic[31:0] _e_4938;
    (* src = "src/sm.spade:278,9" *)
    logic[31:0] _e_4934;
    (* src = "src/sm.spade:280,12" *)
    logic _e_4948;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28292;
    logic[31:0] _e_4953;
    logic[31:0] lhs_n9;
    logic[31:0] rhs_n9;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28299;
    logic[31:0] _e_4951;
    (* src = "src/sm.spade:280,9" *)
    logic[31:0] _e_4947;
    (* src = "src/sm.spade:277,19" *)
    logic[31:0] \rot_src ;
    localparam[4:0] _e_4964 = 0;
    (* src = "src/sm.spade:282,59" *)
    logic[4:0] _e_4963;
    (* src = "src/sm.spade:282,31" *)
    logic[4:0] \rot_amount ;
    (* src = "src/sm.spade:283,15" *)
    logic[31:0] \rot ;
    (* src = "src/sm.spade:285,21" *)
    logic _e_4972;
    logic[31:0] bits_n2;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28306;
    logic[31:0] _e_4980;
    logic[31:0] lhs_n10;
    logic[31:0] rhs_n10;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28313;
    logic[31:0] _e_28312;
    logic[31:0] lhs_n11;
    logic[31:0] rhs_n11;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28321;
    logic[31:0] _e_28320;
    (* src = "src/sm.spade:285,18" *)
    logic[31:0] \in_isr ;
    (* src = "src/sm.spade:289,23" *)
    logic _e_4985;
    logic[31:0] lhs_n12;
    logic[31:0] rhs_n12;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28329;
    logic[31:0] _e_4988;
    (* src = "src/sm.spade:289,67" *)
    logic[31:0] _e_4993;
    logic[31:0] lhs_n13;
    logic[31:0] rhs_n13;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28337;
    logic[31:0] _e_28336;
    (* src = "src/sm.spade:289,20" *)
    logic[31:0] \out_data ;
    (* src = "src/sm.spade:290,22" *)
    logic _e_4999;
    logic[31:0] bits_n3;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28344;
    logic[31:0] _e_5006;
    logic[31:0] lhs_n14;
    logic[31:0] rhs_n14;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28351;
    logic[31:0] _e_5004;
    (* src = "src/sm.spade:290,19" *)
    logic[31:0] \out_osr ;
    (* src = "src/sm.spade:291,21" *)
    logic[5:0] \out_count ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28358;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28357;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28356;
    (* src = "src/sm.spade:295,41" *)
    logic[5:0] _e_5020;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_5018;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28368;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28369;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28367;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \push_go ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28378;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28377;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28376;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28386;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28387;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28385;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \pull_go ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28396;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28397;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28395;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28394;
    (* src = "src/sm.spade:297,52" *)
    logic _e_5035;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28406;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28407;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28405;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5031;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28416;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28417;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28415;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28414;
    (* src = "src/sm.spade:297,91" *)
    logic _e_5042;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28426;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28427;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28425;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28424;
    (* src = "src/sm.spade:297,20" *)
    logic \pp_stall ;
    (* src = "src/sm.spade:302,33" *)
    logic _e_5046;
    (* src = "src/sm.spade:302,49" *)
    logic[31:0] _e_5049;
    (* src = "src/sm.spade:302,30" *)
    logic[31:0] \crc_view ;
    (* src = "src/sm.spade:303,32" *)
    logic[2:0] __n2;
    localparam[15:0] _e_5060 = 3;
    (* src = "src/sm.spade:304,33" *)
    logic[15:0] _e_5058;
    (* src = "src/sm.spade:304,27" *)
    logic[1:0] \mov_op ;
    localparam[2:0] _e_6655 = 0;
    logic _e_6654;
    localparam[2:0] _e_6657 = 1;
    logic _e_6656;
    localparam[2:0] _e_6659 = 2;
    logic _e_6658;
    localparam[2:0] _e_6661 = 4;
    logic _e_6660;
    localparam[2:0] _e_6663 = 5;
    logic _e_6662;
    localparam[2:0] _e_6665 = 6;
    logic _e_6664;
    localparam[2:0] _e_6667 = 7;
    logic _e_6666;
    localparam[0:0] _e_6668 = 1;
    localparam[31:0] _e_5079 = 32'd0;
    (* src = "src/sm.spade:305,19" *)
    logic[31:0] \mov_raw ;
    localparam[1:0] _e_6670 = 1;
    logic _e_6669;
    logic[31:0] bits_n4;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28436;
    logic[31:0] _e_28435;
    localparam[1:0] _e_6672 = 2;
    logic _e_6671;
    (* src = "src/sm.spade:317,14" *)
    logic[31:0] _e_5087;
    localparam[0:0] _e_6673 = 1;
    (* src = "src/sm.spade:315,19" *)
    logic[31:0] \mov_val ;
    localparam[2:0] _e_6675 = 1;
    logic _e_6674;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28442;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28441;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28440;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28450;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28449;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5098;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28458;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28459;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28457;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28456;
    localparam[2:0] _e_6677 = 2;
    logic _e_6676;
    localparam[2:0] _e_6679 = 3;
    logic _e_6678;
    localparam[2:0] _e_6681 = 4;
    logic _e_6680;
    localparam[0:0] _e_6682 = 1;
    localparam[0:0] _e_5107 = 0;
    (* src = "src/sm.spade:322,20" *)
    logic \op_stall ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28468;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28469;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28467;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28466;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28478;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28479;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28477;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28476;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28488;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28489;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28487;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \stall ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28498;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28497;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28496;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28506;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28507;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28505;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \complete ;
    localparam[7:0] _e_5127 = 5;
    (* src = "src/sm.spade:340,31" *)
    logic[7:0] _e_5125;
    (* src = "src/sm.spade:340,25" *)
    logic[2:0] \page ;
    (* src = "src/sm.spade:341,21" *)
    logic[16:0] _e_5131;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n3;
    logic _e_28519;
    localparam[0:0] _e_28520 = 1;
    logic _e_28521;
    localparam[0:0] _e_28516 = 1;
    logic _e_28522;
    localparam[0:0] _e_28518 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_28514;
    (* src = "src/sm.spade:341,61" *)
    logic[7:0] _e_5138;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5136;
    (* src = "src/sm.spade:341,76" *)
    logic[7:0] _e_5141;
    localparam[7:0] _e_5146 = 1;
    (* src = "src/sm.spade:341,101" *)
    logic[7:0] _e_5144;
    (* src = "src/sm.spade:341,52" *)
    logic[7:0] _e_5135;
    (* src = "src/sm.spade:341,18" *)
    logic[7:0] \pc_seq ;
    (* src = "src/sm.spade:342,31" *)
    logic[7:0] \jmp_target ;
    (* src = "src/sm.spade:343,31" *)
    logic[7:0] \out_target ;
    (* src = "src/sm.spade:344,31" *)
    logic[7:0] \mov_target ;
    localparam[2:0] _e_5161 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5159;
    localparam[2:0] _e_5164 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5162;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28536;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28537;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28535;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_out ;
    localparam[2:0] _e_5169 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28544;
    localparam[2:0] _e_5172 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28546;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28550;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28551;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28549;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_mov ;
    localparam[2:0] _e_5177 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5175;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28562;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28563;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28561;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_jmp ;
    (* src = "src/sm.spade:352,12" *)
    logic[7:0] _e_5188;
    (* src = "src/sm.spade:350,12" *)
    logic[7:0] _e_5184;
    (* src = "src/sm.spade:348,19" *)
    logic[7:0] \pc_next ;
    localparam[31:0] _e_5197 = 32'd1;
    (* src = "src/sm.spade:361,17" *)
    logic[31:0] \x_dec ;
    localparam[31:0] _e_5201 = 32'd1;
    (* src = "src/sm.spade:362,17" *)
    logic[31:0] \y_dec ;
    logic[31:0] \set_val ;
    localparam[2:0] _e_6684 = 0;
    logic _e_6683;
    localparam[2:0] _e_5213 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5211;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28574;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28573;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28572;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28582;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28583;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28581;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5210;
    (* src = "src/sm.spade:365,14" *)
    logic[31:0] _e_5209;
    localparam[2:0] _e_6686 = 3;
    logic _e_6685;
    localparam[2:0] _e_5224 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5222;
    (* src = "src/sm.spade:366,14" *)
    logic[31:0] _e_5221;
    localparam[2:0] _e_6688 = 5;
    logic _e_6687;
    localparam[2:0] _e_5233 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5231;
    (* src = "src/sm.spade:367,14" *)
    logic[31:0] _e_5230;
    localparam[2:0] _e_6690 = 7;
    logic _e_6689;
    localparam[2:0] _e_5242 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28594;
    (* src = "src/sm.spade:368,14" *)
    logic[31:0] _e_5239;
    localparam[0:0] _e_6691 = 1;
    (* src = "src/sm.spade:364,18" *)
    logic[31:0] \x_next ;
    localparam[2:0] _e_6693 = 0;
    logic _e_6692;
    localparam[2:0] _e_5257 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5255;
    localparam[31:0] _e_5260 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_5258;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28602;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28603;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28601;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5254;
    (* src = "src/sm.spade:372,14" *)
    logic[31:0] _e_5253;
    localparam[2:0] _e_6695 = 3;
    logic _e_6694;
    localparam[2:0] _e_5269 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5267;
    (* src = "src/sm.spade:373,14" *)
    logic[31:0] _e_5266;
    localparam[2:0] _e_6697 = 5;
    logic _e_6696;
    localparam[2:0] _e_5278 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5276;
    (* src = "src/sm.spade:374,14" *)
    logic[31:0] _e_5275;
    localparam[2:0] _e_6699 = 7;
    logic _e_6698;
    localparam[2:0] _e_5287 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28614;
    (* src = "src/sm.spade:375,14" *)
    logic[31:0] _e_5284;
    localparam[0:0] _e_6700 = 1;
    (* src = "src/sm.spade:371,18" *)
    logic[31:0] \y_next ;
    localparam[2:0] _e_6702 = 2;
    logic _e_6701;
    localparam[31:0] _e_5302 = 32'd0;
    localparam[5:0] _e_5303 = 0;
    (* src = "src/sm.spade:382,43" *)
    logic[32:0] _e_5304;
    (* src = "src/sm.spade:382,31" *)
    logic[70:0] _e_5301;
    (* src = "src/sm.spade:382,85" *)
    logic[32:0] _e_5310;
    (* src = "src/sm.spade:382,66" *)
    logic[70:0] _e_5307;
    (* src = "src/sm.spade:382,14" *)
    logic[70:0] _e_5298;
    localparam[2:0] _e_6704 = 3;
    logic _e_6703;
    localparam[2:0] _e_5315 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28616;
    (* src = "src/sm.spade:383,46" *)
    logic[32:0] _e_5320;
    (* src = "src/sm.spade:383,30" *)
    logic[70:0] _e_5317;
    (* src = "src/sm.spade:383,78" *)
    logic[32:0] _e_5325;
    (* src = "src/sm.spade:383,61" *)
    logic[70:0] _e_5322;
    (* src = "src/sm.spade:383,14" *)
    logic[70:0] _e_5312;
    localparam[2:0] _e_6706 = 4;
    logic _e_6705;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28620;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28619;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28618;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28628;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28629;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28627;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5328;
    localparam[31:0] _e_5334 = 32'd0;
    localparam[5:0] _e_5335 = 0;
    (* src = "src/sm.spade:385,32" *)
    logic _e_5337;
    (* src = "src/sm.spade:385,44" *)
    logic[32:0] _e_5340;
    (* src = "src/sm.spade:385,58" *)
    logic[32:0] _e_5342;
    (* src = "src/sm.spade:385,29" *)
    logic[32:0] _e_5336;
    (* src = "src/sm.spade:385,17" *)
    logic[70:0] _e_5333;
    (* src = "src/sm.spade:387,34" *)
    logic[32:0] _e_5348;
    (* src = "src/sm.spade:387,17" *)
    logic[70:0] _e_5345;
    (* src = "src/sm.spade:384,14" *)
    logic[70:0] _e_5327;
    localparam[2:0] _e_6708 = 5;
    logic _e_6707;
    localparam[2:0] _e_5353 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5351;
    localparam[5:0] _e_5357 = 0;
    (* src = "src/sm.spade:389,45" *)
    logic[32:0] _e_5358;
    (* src = "src/sm.spade:389,30" *)
    logic[70:0] _e_5355;
    (* src = "src/sm.spade:389,77" *)
    logic[32:0] _e_5363;
    (* src = "src/sm.spade:389,60" *)
    logic[70:0] _e_5360;
    (* src = "src/sm.spade:389,14" *)
    logic[70:0] _e_5350;
    localparam[0:0] _e_6709 = 1;
    (* src = "src/sm.spade:390,31" *)
    logic[32:0] _e_5368;
    (* src = "src/sm.spade:390,14" *)
    logic[70:0] _e_5365;
    (* src = "src/sm.spade:381,58" *)
    logic[70:0] \isr_upd ;
    localparam[2:0] _e_6711 = 3;
    logic _e_6710;
    (* src = "src/sm.spade:394,14" *)
    logic[38:0] _e_5373;
    localparam[2:0] _e_6713 = 4;
    logic _e_6712;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28640;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28641;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28639;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28638;
    (* src = "src/sm.spade:396,20" *)
    logic _e_5384;
    localparam[5:0] _e_5389 = 0;
    localparam[0:0] _e_5390 = 0;
    (* src = "src/sm.spade:396,33" *)
    logic[38:0] _e_5387;
    (* src = "src/sm.spade:396,59" *)
    logic[31:0] _e_5393;
    localparam[5:0] _e_5395 = 0;
    localparam[0:0] _e_5396 = 1;
    (* src = "src/sm.spade:396,58" *)
    logic[38:0] _e_5392;
    (* src = "src/sm.spade:396,17" *)
    logic[38:0] _e_5383;
    localparam[0:0] _e_5401 = 0;
    (* src = "src/sm.spade:398,17" *)
    logic[38:0] _e_5398;
    (* src = "src/sm.spade:395,14" *)
    logic[38:0] _e_5378;
    localparam[2:0] _e_6715 = 5;
    logic _e_6714;
    localparam[2:0] _e_5406 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5404;
    localparam[5:0] _e_5410 = 0;
    localparam[0:0] _e_5411 = 0;
    (* src = "src/sm.spade:400,30" *)
    logic[38:0] _e_5408;
    localparam[0:0] _e_5416 = 0;
    (* src = "src/sm.spade:400,61" *)
    logic[38:0] _e_5413;
    (* src = "src/sm.spade:400,14" *)
    logic[38:0] _e_5403;
    localparam[0:0] _e_6716 = 1;
    localparam[0:0] _e_5421 = 0;
    (* src = "src/sm.spade:401,14" *)
    logic[38:0] _e_5418;
    (* src = "src/sm.spade:393,46" *)
    logic[38:0] \osr_upd ;
    (* src = "src/sm.spade:409,48" *)
    logic _e_5428;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28652;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28653;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28651;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28650;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28662;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28663;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28661;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28660;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28672;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28673;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28671;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \code_pins ;
    (* src = "src/sm.spade:410,21" *)
    logic \code_line ;
    localparam[2:0] _e_5442 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5440;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28684;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28683;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5443;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28692;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28693;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28691;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \is_set ;
    (* src = "src/sm.spade:412,32" *)
    logic[3:0] _e_5447;
    (* src = "src/sm.spade:412,51" *)
    logic[2:0] _e_5450;
    logic[4:0] _e_5449;
    (* src = "src/sm.spade:412,21" *)
    logic[15:0] \set_group ;
    (* src = "src/sm.spade:413,32" *)
    logic[3:0] _e_5454;
    (* src = "src/sm.spade:413,46" *)
    logic[4:0] _e_5456;
    (* src = "src/sm.spade:413,21" *)
    logic[15:0] \out_group ;
    (* src = "src/sm.spade:414,21" *)
    logic[15:0] \pin_group ;
    localparam[15:0] _e_5470 = 1;
    localparam[15:0] _e_5472 = 2;
    (* src = "src/sm.spade:417,28" *)
    logic[15:0] _e_5467;
    (* src = "src/sm.spade:417,65" *)
    logic[3:0] _e_5473;
    (* src = "src/sm.spade:417,21" *)
    logic[15:0] \code_vals ;
    logic[15:0] _e_5477;
    (* src = "src/sm.spade:418,38" *)
    logic[3:0] _e_5479;
    (* src = "src/sm.spade:418,20" *)
    logic[15:0] \set_vals ;
    (* src = "src/sm.spade:419,27" *)
    logic[15:0] _e_5483;
    (* src = "src/sm.spade:419,43" *)
    logic[3:0] _e_5485;
    (* src = "src/sm.spade:419,20" *)
    logic[15:0] \mov_vals ;
    (* src = "src/sm.spade:420,27" *)
    logic[15:0] _e_5489;
    (* src = "src/sm.spade:420,44" *)
    logic[3:0] _e_5491;
    (* src = "src/sm.spade:420,20" *)
    logic[15:0] \out_vals ;
    localparam[2:0] _e_5505 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5503;
    (* src = "src/sm.spade:425,12" *)
    logic[15:0] _e_5502;
    (* src = "src/sm.spade:423,12" *)
    logic[15:0] _e_5498;
    (* src = "src/sm.spade:421,20" *)
    logic[15:0] \pin_vals ;
    (* src = "src/sm.spade:431,33" *)
    logic[3:0] _e_5512;
    logic[4:0] _e_5514;
    (* src = "src/sm.spade:431,22" *)
    logic[15:0] \side_group ;
    logic[15:0] _e_5518;
    (* src = "src/sm.spade:432,44" *)
    logic[3:0] _e_5520;
    (* src = "src/sm.spade:432,21" *)
    logic[15:0] \side_vals ;
    localparam[2:0] _e_6718 = 3;
    logic _e_6717;
    localparam[0:0] _e_5526 = 1;
    localparam[2:0] _e_6720 = 5;
    logic _e_6719;
    localparam[2:0] _e_5530 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5528;
    localparam[2:0] _e_6722 = 7;
    logic _e_6721;
    localparam[0:0] _e_5532 = 1;
    localparam[0:0] _e_6723 = 1;
    localparam[0:0] _e_5534 = 0;
    (* src = "src/sm.spade:435,22" *)
    logic \pin_dst_ok ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28706;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28707;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28705;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5537;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28716;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28717;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28715;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5540;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28726;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28727;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28725;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \pin_write ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28736;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28735;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28734;
    localparam[15:0] _e_5549 = 0;
    localparam[15:0] _e_5550 = 0;
    localparam[15:0] _e_5551 = 0;
    localparam[15:0] _e_5552 = 0;
    (* src = "src/sm.spade:443,9" *)
    logic[63:0] _e_5548;
    localparam[2:0] _e_6725 = 0;
    logic _e_6724;
    localparam[15:0] _e_5560 = 0;
    localparam[15:0] _e_5561 = 0;
    (* src = "src/sm.spade:446,18" *)
    logic[63:0] _e_5557;
    localparam[2:0] _e_6727 = 4;
    logic _e_6726;
    localparam[15:0] _e_5564 = 0;
    localparam[15:0] _e_5565 = 0;
    (* src = "src/sm.spade:447,18" *)
    logic[63:0] _e_5563;
    localparam[0:0] _e_6728 = 1;
    localparam[15:0] _e_5570 = 0;
    localparam[15:0] _e_5571 = 0;
    localparam[15:0] _e_5572 = 0;
    localparam[15:0] _e_5573 = 0;
    (* src = "src/sm.spade:448,18" *)
    logic[63:0] _e_5569;
    (* src = "src/sm.spade:445,9" *)
    logic[63:0] _e_5554;
    (* src = "src/sm.spade:442,61" *)
    logic[63:0] \pin_upd ;
    (* src = "src/sm.spade:451,9" *)
    logic[15:0] \instr_out_mask ;
    (* src = "src/sm.spade:451,9" *)
    logic[15:0] \instr_out_val ;
    (* src = "src/sm.spade:451,9" *)
    logic[15:0] \dir_mask ;
    (* src = "src/sm.spade:451,9" *)
    logic[15:0] \dir_val ;
    localparam[15:0] _e_5586 = 0;
    (* src = "src/sm.spade:452,21" *)
    logic[15:0] \side_mask ;
    logic[15:0] lhs_n15;
    logic[15:0] rhs_n15;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_28745;
    logic[15:0] \out_mask ;
    logic[15:0] bits_n5;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_28752;
    logic[15:0] _e_5596;
    logic[15:0] lhs_n16;
    logic[15:0] rhs_n16;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28759;
    logic[15:0] _e_28758;
    logic[15:0] lhs_n17;
    logic[15:0] rhs_n17;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28767;
    logic[15:0] _e_5598;
    logic[15:0] lhs_n18;
    logic[15:0] rhs_n18;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_28775;
    logic[15:0] _e_5593;
    logic[15:0] lhs_n19;
    logic[15:0] rhs_n19;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28783;
    logic[15:0] \out_val ;
    (* src = "src/sm.spade:457,30" *)
    logic[2:0] \irq_index ;
    localparam[2:0] _e_5612 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5610;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28792;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28793;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28791;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5608;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28802;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28801;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28800;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28810;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28811;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28809;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5607;
    (* src = "src/sm.spade:458,55" *)
    logic[7:0] _e_5616;
    localparam[7:0] _e_5619 = 0;
    (* src = "src/sm.spade:458,19" *)
    logic[7:0] \irq_set ;
    localparam[2:0] _e_5627 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28818;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28822;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28823;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28821;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28820;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28832;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28833;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28831;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5622;
    (* src = "src/sm.spade:460,9" *)
    logic[7:0] _e_5630;
    localparam[2:0] _e_5640 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28840;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28844;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28845;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28843;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28842;
    localparam[1:0] _e_5643 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28852;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28856;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28857;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28855;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28854;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28866;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28867;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28865;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28864;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28876;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28875;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5645;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28884;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28885;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28883;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5633;
    (* src = "src/sm.spade:462,9" *)
    logic[7:0] _e_5648;
    localparam[2:0] _e_5658 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5656;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28896;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28897;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28895;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5654;
    localparam[2:0] _e_5661 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28904;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28908;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28909;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28907;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5653;
    (* src = "src/sm.spade:463,54" *)
    logic _e_5662;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28918;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28919;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28917;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5652;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28928;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28929;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28927;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5651;
    (* src = "src/sm.spade:464,9" *)
    logic[7:0] _e_5666;
    localparam[7:0] _e_5669 = 0;
    (* src = "src/sm.spade:463,12" *)
    logic[7:0] _e_5650;
    (* src = "src/sm.spade:461,12" *)
    logic[7:0] _e_5632;
    (* src = "src/sm.spade:459,19" *)
    logic[7:0] \irq_clr ;
    (* src = "src/sm.spade:470,9" *)
    logic[31:0] \isr_n ;
    (* src = "src/sm.spade:470,9" *)
    logic[5:0] \isr_count_n ;
    (* src = "src/sm.spade:470,9" *)
    logic[32:0] \rx_word ;
    (* src = "src/sm.spade:471,9" *)
    logic[31:0] \osr_n ;
    (* src = "src/sm.spade:471,9" *)
    logic[5:0] \osr_count_n ;
    (* src = "src/sm.spade:471,9" *)
    logic \popped ;
    (* src = "src/sm.spade:473,25" *)
    logic _e_5682;
    localparam[7:0] _e_5685 = 0;
    (* src = "src/sm.spade:473,48" *)
    logic[7:0] _e_5686;
    (* src = "src/sm.spade:473,22" *)
    logic[7:0] \fetch_addr ;
    localparam[7:0] _e_5696 = 0;
    (* src = "src/sm.spade:474,14" *)
    reg[7:0] \pc ;
    localparam[2:0] _e_5705 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5703;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28940;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28941;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28939;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5701;
    (* src = "src/sm.spade:476,44" *)
    logic _e_5706;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28950;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28951;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28949;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5700;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28960;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28959;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28958;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28968;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28969;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28967;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5699;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28978;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28977;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5710;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28986;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28987;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28985;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_count ;
    localparam[31:0] _e_5716 = 32'd0;
    (* src = "src/sm.spade:478,12" *)
    logic _e_5718;
    localparam[31:0] _e_5721 = 32'd0;
    (* src = "src/sm.spade:478,64" *)
    logic[31:0] _e_5726;
    (* src = "src/sm.spade:478,36" *)
    logic[31:0] _e_5722;
    (* src = "src/sm.spade:478,9" *)
    logic[31:0] _e_5717;
    (* src = "src/sm.spade:477,14" *)
    reg[31:0] \x ;
    localparam[31:0] _e_5735 = 32'd0;
    (* src = "src/sm.spade:480,12" *)
    logic _e_5737;
    localparam[31:0] _e_5740 = 32'd0;
    (* src = "src/sm.spade:480,36" *)
    logic[31:0] _e_5741;
    (* src = "src/sm.spade:480,9" *)
    logic[31:0] _e_5736;
    (* src = "src/sm.spade:479,14" *)
    reg[31:0] \y ;
    localparam[31:0] _e_5750 = 32'd0;
    (* src = "src/sm.spade:482,12" *)
    logic _e_5752;
    localparam[31:0] _e_5755 = 32'd0;
    (* src = "src/sm.spade:482,36" *)
    logic[31:0] _e_5756;
    (* src = "src/sm.spade:482,9" *)
    logic[31:0] _e_5751;
    (* src = "src/sm.spade:481,14" *)
    reg[31:0] \isr ;
    localparam[5:0] _e_5765 = 0;
    (* src = "src/sm.spade:484,12" *)
    logic _e_5767;
    localparam[5:0] _e_5770 = 0;
    (* src = "src/sm.spade:484,35" *)
    logic[5:0] _e_5771;
    (* src = "src/sm.spade:484,9" *)
    logic[5:0] _e_5766;
    (* src = "src/sm.spade:483,14" *)
    reg[5:0] \isr_count ;
    localparam[31:0] _e_5780 = 32'd0;
    (* src = "src/sm.spade:486,12" *)
    logic _e_5782;
    localparam[31:0] _e_5785 = 32'd0;
    (* src = "src/sm.spade:486,36" *)
    logic[31:0] _e_5786;
    (* src = "src/sm.spade:486,9" *)
    logic[31:0] _e_5781;
    (* src = "src/sm.spade:485,14" *)
    reg[31:0] \osr ;
    localparam[5:0] _e_5795 = 32;
    (* src = "src/sm.spade:488,12" *)
    logic _e_5797;
    localparam[5:0] _e_5800 = 32;
    (* src = "src/sm.spade:488,36" *)
    logic[5:0] _e_5801;
    (* src = "src/sm.spade:488,9" *)
    logic[5:0] _e_5796;
    (* src = "src/sm.spade:487,14" *)
    reg[5:0] \osr_count ;
    localparam[4:0] _e_5810 = 0;
    (* src = "src/sm.spade:490,12" *)
    logic _e_5812;
    localparam[4:0] _e_5815 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28996;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28997;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28995;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28994;
    localparam[4:0] _e_5823 = 1;
    (* src = "src/sm.spade:493,13" *)
    logic[4:0] _e_5821;
    (* src = "src/sm.spade:494,16" *)
    logic[4:0] _e_5824;
    (* src = "src/sm.spade:492,16" *)
    logic[4:0] _e_5816;
    (* src = "src/sm.spade:490,9" *)
    logic[4:0] _e_5811;
    (* src = "src/sm.spade:489,14" *)
    reg[4:0] \delay ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29006;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29007;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29005;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5832;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29016;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29017;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29015;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \code_done ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29026;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29027;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29025;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \set_done ;
    (* src = "src/sm.spade:503,20" *)
    logic \code_bit ;
    (* src = "src/sm.spade:504,22" *)
    logic \code_level ;
    localparam[2:0] _e_5857 = 1;
    (* src = "src/sm.spade:505,34" *)
    logic[3:0] _e_5855;
    (* src = "src/sm.spade:505,28" *)
    logic[2:0] \run_inc ;
    (* src = "src/sm.spade:506,32" *)
    logic _e_5860;
    localparam[2:0] _e_5868 = 0;
    (* src = "src/sm.spade:507,9" *)
    logic[2:0] _e_5863;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_29034;
    localparam[2:0] _e_5877 = 1;
    (* src = "src/sm.spade:509,9" *)
    logic[2:0] _e_5870;
    (* src = "src/sm.spade:506,29" *)
    logic[2:0] \run_data ;
    (* src = "src/sm.spade:511,37" *)
    logic _e_5880;
    (* src = "src/sm.spade:511,53" *)
    logic[31:0] _e_5883;
    (* src = "src/sm.spade:511,34" *)
    logic[31:0] \crc_load_raw ;
    (* src = "src/sm.spade:512,35" *)
    logic[31:0] _e_5890;
    logic[31:0] lhs_n20;
    logic[31:0] rhs_n20;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_29039;
    logic[31:0] \crc_load ;
    localparam[31:0] _e_5896 = 32'd0;
    (* src = "src/sm.spade:514,12" *)
    logic _e_5898;
    localparam[31:0] _e_5901 = 32'd0;
    localparam[2:0] _e_5908 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29044;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29048;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29049;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29047;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29046;
    localparam[2:0] _e_5911 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5909;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29060;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29061;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29059;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5903;
    (* src = "src/sm.spade:519,27" *)
    logic[31:0] _e_5919;
    (* src = "src/sm.spade:519,13" *)
    logic[31:0] _e_5917;
    (* src = "src/sm.spade:518,16" *)
    logic[31:0] _e_5914;
    (* src = "src/sm.spade:516,16" *)
    logic[31:0] _e_5902;
    (* src = "src/sm.spade:514,9" *)
    logic[31:0] _e_5897;
    (* src = "src/sm.spade:513,14" *)
    reg[31:0] \crc ;
    localparam[2:0] _e_5927 = 0;
    (* src = "src/sm.spade:524,12" *)
    logic _e_5930;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29070;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29071;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29069;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29068;
    localparam[2:0] _e_5934 = 0;
    (* src = "src/sm.spade:527,16" *)
    logic _e_5939;
    localparam[2:0] _e_5942 = 0;
    localparam[2:0] _e_5944 = 1;
    (* src = "src/sm.spade:527,13" *)
    logic[2:0] _e_5938;
    (* src = "src/sm.spade:528,16" *)
    logic[2:0] _e_5945;
    (* src = "src/sm.spade:526,16" *)
    logic[2:0] _e_5935;
    (* src = "src/sm.spade:524,9" *)
    logic[2:0] _e_5928;
    (* src = "src/sm.spade:523,14" *)
    reg[2:0] \run ;
    localparam[0:0] _e_5954 = 0;
    (* src = "src/sm.spade:534,12" *)
    logic _e_5956;
    localparam[0:0] _e_5959 = 0;
    (* src = "src/sm.spade:537,13" *)
    logic _e_5963;
    localparam[4:0] _e_5975 = 1;
    logic[4:0] lhs_n21;
    logic[4:0] rhs_n21;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_29081;
    logic[4:0] _e_5973;
    localparam[4:0] _e_5976 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5972;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29090;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29091;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29089;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29088;
    (* src = "src/sm.spade:542,13" *)
    logic _e_5980;
    (* src = "src/sm.spade:540,16" *)
    logic _e_5977;
    (* src = "src/sm.spade:538,16" *)
    logic _e_5969;
    (* src = "src/sm.spade:536,16" *)
    logic _e_5960;
    (* src = "src/sm.spade:534,9" *)
    logic _e_5955;
    (* src = "src/sm.spade:533,14" *)
    reg level_n1;
    localparam[0:0] _e_5993 = 0;
    (* src = "src/sm.spade:548,12" *)
    logic _e_5996;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29100;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29101;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29099;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5995;
    localparam[0:0] _e_6000 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29110;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29111;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29109;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29108;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29120;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29119;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_6006;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29128;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29129;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29127;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6009;
    (* src = "src/sm.spade:552,16" *)
    logic _e_6008;
    (* src = "src/sm.spade:550,16" *)
    logic _e_6001;
    (* src = "src/sm.spade:548,9" *)
    logic _e_5994;
    (* src = "src/sm.spade:547,14" *)
    reg \half ;
    localparam[0:0] _e_6019 = 0;
    (* src = "src/sm.spade:558,12" *)
    logic _e_6021;
    localparam[0:0] _e_6024 = 0;
    (* src = "src/sm.spade:558,37" *)
    logic _e_6025;
    (* src = "src/sm.spade:558,9" *)
    logic _e_6020;
    (* src = "src/sm.spade:557,14" *)
    reg \last ;
    (* src = "src/sm.spade:567,35" *)
    logic[4:0] _e_6033;
    localparam[4:0] _e_6035 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6032;
    localparam[4:0] _e_6037 = 0;
    (* src = "src/sm.spade:567,72" *)
    logic[4:0] _e_6041;
    localparam[4:0] _e_6043 = 1;
    (* src = "src/sm.spade:567,71" *)
    logic[4:0] _e_6040;
    localparam[4:0] _e_6044 = 1;
    (* src = "src/sm.spade:567,71" *)
    logic[4:0] _e_6039;
    (* src = "src/sm.spade:567,32" *)
    logic[4:0] \half_period ;
    (* src = "src/sm.spade:568,45" *)
    logic[4:0] _e_6050;
    localparam[4:0] _e_6052 = 31;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_6049;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29142;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29143;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29141;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29140;
    (* src = "src/sm.spade:568,75" *)
    logic[4:0] _e_6056;
    localparam[4:0] _e_6058 = 1;
    (* src = "src/sm.spade:568,75" *)
    logic[5:0] _e_6055;
    (* src = "src/sm.spade:568,69" *)
    logic[4:0] _e_6054;
    (* src = "src/sm.spade:568,105" *)
    logic[4:0] _e_6060;
    (* src = "src/sm.spade:568,34" *)
    logic[4:0] \period_nudged ;
    localparam[4:0] _e_6066 = 0;
    (* src = "src/sm.spade:570,12" *)
    logic _e_6068;
    localparam[4:0] _e_6071 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29152;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29153;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29151;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6075;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29162;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29163;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29161;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6073;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29172;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29173;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29171;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29170;
    localparam[4:0] _e_6091 = 1;
    (* src = "src/sm.spade:577,13" *)
    logic[4:0] _e_6089;
    (* src = "src/sm.spade:576,16" *)
    logic[4:0] _e_6084;
    (* src = "src/sm.spade:574,16" *)
    logic[4:0] _e_6080;
    (* src = "src/sm.spade:572,16" *)
    logic[4:0] _e_6072;
    (* src = "src/sm.spade:570,9" *)
    logic[4:0] _e_6067;
    (* src = "src/sm.spade:569,14" *)
    reg[4:0] \pace ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29182;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29183;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29181;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6101;
    (* src = "src/sm.spade:590,49" *)
    logic[32:0] _e_6109;
    (* src = "src/sm.spade:590,18" *)
    logic[32:0] _e_6104;
    (* src = "src/sm.spade:593,34" *)
    logic[16:0] _e_29191;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n4;
    logic _e_29195;
    localparam[0:0] _e_29196 = 1;
    logic _e_29197;
    localparam[0:0] _e_29192 = 1;
    logic _e_29198;
    localparam[0:0] _e_29194 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_6114;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29206;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29207;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29205;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29204;
    localparam[2:0] _e_6124 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6122;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29218;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29219;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29217;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29216;
    localparam[2:0] _e_6131 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29226;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29230;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29229;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29228;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29238;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29239;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29237;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29236;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29248;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29249;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29247;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29246;
    (* src = "src/sm.spade:595,93" *)
    logic _e_6135;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29258;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29259;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29257;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6126;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29268;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29269;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29267;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6120;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29278;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29279;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29277;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6118;
    localparam[2:0] _e_6143 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29286;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29290;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29291;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29289;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29288;
    localparam[2:0] _e_6151 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6149;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29302;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29303;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29301;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6148;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29312;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29313;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29311;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29310;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29322;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29323;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29321;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29320;
    (* src = "src/sm.spade:596,101" *)
    logic _e_6155;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29332;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29333;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29331;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6145;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29342;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29343;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29341;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29340;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29352;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29353;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29351;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6137;
    (* src = "src/sm.spade:582,5" *)
    logic[133:0] _e_6094;
    logic[2:0] __n5;
    logic[2:0] __n6;
    logic[2:0] __n7;
    logic[2:0] __n8;
    logic[2:0] __n9;
    logic[2:0] \op ;
    logic[2:0] __n10;
    logic[2:0] \dst ;
    logic[2:0] __n11;
    logic[2:0] __n12;
    logic \bit7 ;
    logic[1:0] __n13;
    logic[2:0] \mov_src_sel ;
    logic[1:0] __n14;
    assign _e_4329 = \i [93];
    assign _e_27577 = \i [74:58];
    assign \_  = _e_27577[15:0];
    assign _e_27579 = _e_27577[16] == 1'd1;
    assign _e_27581 = _e_27579 && _e_27580;
    assign _e_27582 = _e_27577[16] == 1'd0;
    always_comb begin
        priority casez ({_e_27581, _e_27582})
            2'b1?: _e_4331 = _e_27576;
            2'b01: _e_4331 = _e_27578;
            2'b?: _e_4331 = 1'dx;
        endcase
    end
    assign _e_27590 = {_e_4329};
    assign _e_27591 = {_e_4331};
    assign _e_27589 = _e_27590 | _e_27591;
    assign \running  = _e_27589;
    assign \tick  = \div_counter  == _e_4337;
    assign _e_4340 = \div_frac ;
    assign _e_4343 = \cfg [150:143];
    assign _e_4342 = _e_4343;
    assign \frac_sum  = _e_4340 + _e_4342;
    assign _e_4347 = \frac_sum  >> _e_4349;
    assign \frac_carry  = {8'b0, _e_4347};
    assign _e_4356 = \i [92];
    assign _e_4361 = \i [75];
    assign _e_4371 = \cfg [166:151];
    assign _e_4370 = {1'b0, _e_4371};
    assign _e_4369 = _e_4370 + \frac_carry ;
    assign _e_4368 = _e_4369[16:0];
    (* src = "src/sm.spade:143,13" *)
    
    \core::ops::impl#81::wrapping_sub[2240]  \wrapping_sub_0 (.self_i(\div_counter ), .rhs_i(_e_4377), .output__(_e_4375));
    assign _e_4365 = \tick  ? _e_4368 : _e_4375;
    assign _e_4360 = _e_4361 ? \div_counter  : _e_4365;
    assign _e_4355 = _e_4356 ? _e_4359 : _e_4360;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_counter  <= _e_4354;
        end
        else begin
            \div_counter  <= _e_4355;
        end
    end
    assign _e_4383 = \i [92];
    assign _e_4389 = \i [75];
    assign _e_27602 = {\tick };
    assign _e_27601 = ~_e_27602;
    assign _e_27600 = _e_27601;
    assign _e_27610 = {_e_4389};
    assign _e_27611 = {_e_27600};
    assign _e_27609 = _e_27610 | _e_27611;
    assign _e_4388 = _e_27609;
    assign _e_4396 = \frac_sum [7:0];
    assign _e_4387 = _e_4388 ? \div_frac  : _e_4396;
    assign _e_4382 = _e_4383 ? _e_4386 : _e_4387;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_frac  <= _e_4381;
        end
        else begin
            \div_frac  <= _e_4382;
        end
    end
    assign _e_27620 = {\tick };
    assign _e_27621 = {\running };
    assign _e_27619 = _e_27620 & _e_27621;
    assign _e_4400 = _e_27619;
    assign _e_4404 = \i [92];
    assign _e_27630 = {_e_4404};
    assign _e_27629 = ~_e_27630;
    assign _e_27628 = _e_27629;
    assign _e_27638 = {_e_4400};
    assign _e_27639 = {_e_27628};
    assign _e_27637 = _e_27638 & _e_27639;
    assign _e_4399 = _e_27637;
    assign _e_4407 = \i [75];
    assign _e_27648 = {_e_4407};
    assign _e_27647 = ~_e_27648;
    assign _e_4406 = _e_27647;
    assign _e_27656 = {_e_4399};
    assign _e_27657 = {_e_4406};
    assign _e_27655 = _e_27656 & _e_27657;
    assign \step  = _e_27655;
    assign \in_delay  = \delay  != _e_4412;
    assign _e_27668 = {\in_delay };
    assign _e_27667 = ~_e_27668;
    assign _e_27666 = _e_27667;
    assign _e_27676 = {\step };
    assign _e_27677 = {_e_27666};
    assign _e_27675 = _e_27676 & _e_27677;
    assign \issue  = _e_27675;
    assign _e_4420 = \i [74:58];
    assign \f  = _e_4420[15:0];
    assign _e_6610 = _e_4420[16] == 1'd1;
    assign _e_6612 = _e_6610 && _e_6611;
    assign _e_6614 = _e_4420[16] == 1'd0;
    assign _e_4426 = \i [91:76];
    always_comb begin
        priority casez ({_e_6612, _e_6614})
            2'b1?: \instr  = \f ;
            2'b01: \instr  = _e_4426;
            2'b?: \instr  = 16'dx;
        endcase
    end
    assign _e_4430 = \instr  >> _e_4432;
    assign __n1 = _e_4430[2:0];
    assign _e_4435 = \instr  >> _e_4437;
    assign \sd  = _e_4435[4:0];
    assign _e_4440 = \instr  >> _e_4442;
    assign \hi3  = _e_4440[2:0];
    assign \lo5  = \instr [4:0];
    assign _e_4449 = \instr  >> _e_4451;
    assign \lhs  = _e_4449;
    assign \rhs  = _e_4452;
    assign _e_27687 = \lhs  & \rhs ;
    assign _e_4448 = _e_27687;
    assign \is_pull  = _e_4448 == _e_4453;
    assign _e_4457 = \instr  >> _e_4459;
    assign lhs_n1 = _e_4457;
    assign rhs_n1 = _e_4460;
    assign _e_27697 = lhs_n1 & rhs_n1;
    assign _e_4456 = _e_27697;
    assign \bit6  = _e_4456 == _e_4461;
    assign _e_4465 = \instr  >> _e_4467;
    assign lhs_n2 = _e_4465;
    assign rhs_n2 = _e_4468;
    assign _e_27707 = lhs_n2 & rhs_n2;
    assign _e_4464 = _e_27707;
    assign \bit5  = _e_4464 == _e_4469;
    assign _e_4473 = \cfg [84:82];
    assign _e_4472 = _e_4473 > _e_4475;
    assign _e_4479 = \cfg [84:82];
    assign \side_bits  = _e_4472 ? _e_4477 : _e_4479;
    (* src = "src/sm.spade:169,31" *)
    
    \core::ops::impl#81::wrapping_sub[2243]  \wrapping_sub_1 (.self_i(_e_4483), .rhs_i(\side_bits ), .output__(\delay_bits ));
    assign _e_4488 = {1'b0, \sd };
    assign _e_4490 = {3'b0, \delay_bits };
    assign _e_4487 = _e_4488 >> _e_4490;
    assign \side_val  = _e_4487[4:0];
    assign _e_4497 = {3'b0, \delay_bits };
    (* src = "src/sm.spade:171,41" *)
    
    \ferisc::bits::low_mask32  \low_mask32_0 (.n_i(_e_4497), .output__(_e_4496));
    assign _e_4495 = _e_4496[4:0];
    assign lhs_n3 = \sd ;
    assign rhs_n3 = _e_4495;
    assign _e_27719 = lhs_n3 & rhs_n3;
    assign \delay_val  = _e_27719;
    (* src = "src/sm.spade:173,15" *)
    
    \ferisc::sm::count_of  \count_of_0 (.field_i(\lo5 ), .output__(\cnt ));
    (* src = "src/sm.spade:174,20" *)
    
    \ferisc::bits::count_mask32  \count_mask32_0 (.field_i(\lo5 ), .output__(\cnt_mask ));
    assign _e_4508 = \i [57:42];
    assign _e_4510 = \cfg [81:78];
    (* src = "src/sm.spade:175,34" *)
    
    \ferisc::bits::rotr16  \rotr16_0 (.v_i(_e_4508), .s_i(_e_4510), .output__(_e_4507));
    assign \in_pins  = {16'b0, _e_4507};
    assign _e_4515 = \cfg [110:105];
    assign \osr_exhausted  = \osr_count  >= _e_4515;
    assign _e_4519 = \i [1];
    assign \status  = _e_4519 ? _e_4522 : _e_4524;
    assign _e_4528 = \cfg [77];
    assign _e_4530 = __n1 == _e_4532;
    assign _e_27730 = {_e_4528};
    assign _e_27731 = {_e_4530};
    assign _e_27729 = _e_27730 & _e_27731;
    assign _e_4527 = _e_27729;
    assign _e_27738 = \hi3  == _e_4535;
    assign _e_27742 = {_e_4527};
    assign _e_27743 = {_e_27738};
    assign _e_27741 = _e_27742 & _e_27743;
    assign \coded_out  = _e_27741;
    assign _e_4539 = \cfg [76];
    assign _e_4541 = __n1 == _e_4543;
    assign _e_27754 = {_e_4539};
    assign _e_27755 = {_e_4541};
    assign _e_27753 = _e_27754 & _e_27755;
    assign _e_4538 = _e_27753;
    assign _e_27762 = \hi3  == _e_4546;
    assign _e_27766 = {_e_4538};
    assign _e_27767 = {_e_27762};
    assign _e_27765 = _e_27766 & _e_27767;
    assign \coded_in  = _e_27765;
    assign _e_4551 = \cfg [77];
    assign _e_4553 = \cfg [76];
    assign _e_27776 = {_e_4551};
    assign _e_27777 = {_e_4553};
    assign _e_27775 = _e_27776 | _e_27777;
    assign _e_27774 = _e_27775;
    assign _e_27784 = __n1 == _e_4557;
    assign _e_27788 = {_e_27774};
    assign _e_27789 = {_e_27784};
    assign _e_27787 = _e_27788 & _e_27789;
    assign _e_4549 = _e_27787;
    assign _e_27796 = \hi3  == _e_4560;
    assign _e_27800 = {_e_4549};
    assign _e_27801 = {_e_27796};
    assign _e_27799 = _e_27800 & _e_27801;
    assign \coded_set  = _e_27799;
    assign _e_27810 = {\coded_out };
    assign _e_27811 = {\coded_in };
    assign _e_27809 = _e_27810 | _e_27811;
    assign _e_27808 = _e_27809;
    assign _e_27820 = {_e_27808};
    assign _e_27821 = {\coded_set };
    assign _e_27819 = _e_27820 | _e_27821;
    assign \coded  = _e_27819;
    assign \manch  = \cfg [72];
    assign _e_27830 = {\manch };
    assign _e_27829 = ~_e_27830;
    assign _e_4573 = _e_27829;
    assign _e_4576 = \cfg [71:69];
    assign _e_4575 = _e_4576 != _e_4578;
    assign _e_27840 = {_e_4573};
    assign _e_27841 = {_e_4575};
    assign _e_27839 = _e_27840 & _e_27841;
    assign _e_4572 = _e_27839;
    assign _e_4581 = \cfg [71:69];
    assign _e_27848 = \run  >= _e_4581;
    assign _e_27852 = {_e_4572};
    assign _e_27853 = {_e_27848};
    assign _e_27851 = _e_27852 & _e_27853;
    assign \stuff_due  = _e_27851;
    assign _e_27862 = {\half };
    assign _e_27861 = ~_e_27862;
    assign _e_4589 = _e_27861;
    assign _e_4586 = \coded_in  ? _e_4589 : \half ;
    assign _e_27870 = {\manch };
    assign _e_27871 = {_e_4586};
    assign _e_27869 = _e_27870 & _e_27871;
    assign \manch_due  = _e_27869;
    assign _e_27880 = {\stuff_due };
    assign _e_27881 = {\manch_due };
    assign _e_27879 = _e_27880 | _e_27881;
    assign \extra_due  = _e_27879;
    assign \pace_wait  = \pace  != _e_4600;
    assign _e_27892 = {\issue };
    assign _e_27893 = {\coded };
    assign _e_27891 = _e_27892 & _e_27893;
    assign _e_27890 = _e_27891;
    assign _e_27902 = {\pace_wait };
    assign _e_27901 = ~_e_27902;
    assign _e_27900 = _e_27901;
    assign _e_27910 = {_e_27890};
    assign _e_27911 = {_e_27900};
    assign _e_27909 = _e_27910 & _e_27911;
    assign _e_27908 = _e_27909;
    assign _e_27920 = {_e_27908};
    assign _e_27921 = {\extra_due };
    assign _e_27919 = _e_27920 & _e_27921;
    assign \slot  = _e_27919;
    assign _e_4615 = \cfg [77];
    assign _e_27930 = {\coded_set };
    assign _e_27931 = {_e_4615};
    assign _e_27929 = _e_27930 & _e_27931;
    assign _e_4613 = _e_27929;
    assign _e_27940 = {\coded_out };
    assign _e_27941 = {_e_4613};
    assign _e_27939 = _e_27940 | _e_27941;
    assign \slot_drives  = _e_27939;
    assign _e_4622 = \cfg [76];
    assign _e_27950 = {\coded_set };
    assign _e_27951 = {_e_4622};
    assign _e_27949 = _e_27950 & _e_27951;
    assign _e_27948 = _e_27949;
    assign _e_27960 = {\coded_in };
    assign _e_27961 = {_e_27948};
    assign _e_27959 = _e_27960 | _e_27961;
    assign \slot_checks  = _e_27959;
    assign lhs_n4 = \in_pins ;
    assign rhs_n4 = _e_4628;
    assign _e_27971 = lhs_n4 & rhs_n4;
    assign _e_27970 = _e_27971;
    assign \sample  = _e_27970 == _e_4629;
    assign _e_4632 = \cfg [74];
    assign _e_4636 = \cfg [75];
    assign _e_27980 = {level_n1};
    assign _e_27979 = ~_e_27980;
    assign _e_27978 = _e_27979;
    assign _e_27988 = {_e_4636};
    assign _e_27989 = {_e_27978};
    assign _e_27987 = _e_27988 & _e_27989;
    assign _e_4635 = _e_27987;
    assign _e_27998 = {level_n1};
    assign _e_27997 = ~_e_27998;
    assign _e_27996 = _e_27997;
    assign \stuff_line  = _e_4632 ? _e_4635 : _e_27996;
    assign \extra_line  = \manch  ? level_n1 : \stuff_line ;
    assign _e_28006 = {\slot };
    assign _e_28007 = {\slot_checks };
    assign _e_28005 = _e_28006 & _e_28007;
    assign _e_28004 = _e_28005;
    assign _e_28016 = {\manch };
    assign _e_28015 = ~_e_28016;
    assign _e_4657 = _e_28015;
    assign _e_28024 = {_e_28004};
    assign _e_28025 = {_e_4657};
    assign _e_28023 = _e_28024 & _e_28025;
    assign _e_4653 = _e_28023;
    assign _e_4659 = \sample  != \stuff_line ;
    assign _e_28036 = {_e_4653};
    assign _e_28037 = {_e_4659};
    assign _e_28035 = _e_28036 & _e_28037;
    assign _e_4652 = _e_28035;
    assign _e_28046 = {\issue };
    assign _e_28047 = {\coded_in };
    assign _e_28045 = _e_28046 & _e_28047;
    assign _e_4666 = _e_28045;
    assign _e_28056 = {\pace_wait };
    assign _e_28055 = ~_e_28056;
    assign _e_4669 = _e_28055;
    assign _e_28064 = {_e_4666};
    assign _e_28065 = {_e_4669};
    assign _e_28063 = _e_28064 & _e_28065;
    assign _e_28062 = _e_28063;
    assign _e_28074 = {\extra_due };
    assign _e_28073 = ~_e_28074;
    assign _e_4671 = _e_28073;
    assign _e_28082 = {_e_28062};
    assign _e_28083 = {_e_4671};
    assign _e_28081 = _e_28082 & _e_28083;
    assign _e_4664 = _e_28081;
    assign _e_28092 = {_e_4664};
    assign _e_28093 = {\manch };
    assign _e_28091 = _e_28092 & _e_28093;
    assign _e_28090 = _e_28091;
    assign _e_28100 = \sample  == level_n1;
    assign _e_28104 = {_e_28090};
    assign _e_28105 = {_e_28100};
    assign _e_28103 = _e_28104 & _e_28105;
    assign _e_28102 = _e_28103;
    assign _e_28114 = {_e_4652};
    assign _e_28115 = {_e_28102};
    assign _e_28113 = _e_28114 | _e_28115;
    assign \stuff_err  = _e_28113;
    assign _e_4682 = \cfg [76];
    assign _e_28124 = {\step };
    assign _e_28125 = {_e_4682};
    assign _e_28123 = _e_28124 & _e_28125;
    assign _e_4680 = _e_28123;
    assign _e_4684 = \cfg [73];
    assign _e_28134 = {_e_4680};
    assign _e_28135 = {_e_4684};
    assign _e_28133 = _e_28134 & _e_28135;
    assign _e_4679 = _e_28133;
    assign _e_28142 = \sample  != \last ;
    assign _e_28146 = {_e_4679};
    assign _e_28147 = {_e_28142};
    assign _e_28145 = _e_28146 & _e_28147;
    assign \edge  = _e_28145;
    assign \x_zero  = \x  == _e_4692;
    assign _e_4695 = \cfg [126:123];
    assign \jmp_flag  = _e_4695[2:0];
    assign _e_6615 = \hi3  == _e_6616;
    assign _e_6617 = \hi3  == _e_6618;
    assign _e_6619 = \hi3  == _e_6620;
    assign _e_28158 = {\x_zero };
    assign _e_28157 = ~_e_28158;
    assign _e_4705 = _e_28157;
    assign _e_6621 = \hi3  == _e_6622;
    assign _e_28164 = \y  == _e_4710;
    assign _e_6623 = \hi3  == _e_6624;
    assign _e_4712 = \y  != _e_4714;
    assign _e_6625 = \hi3  == _e_6626;
    assign _e_4716 = \x  != \y ;
    assign _e_6627 = \hi3  == _e_6628;
    assign _e_4721 = \cfg [122];
    assign _e_4725 = \i [41:34];
    (* src = "src/sm.spade:220,31" *)
    
    \ferisc::bits::bit8  \bit8_0 (.v_i(_e_4725), .i_i(\jmp_flag ), .output__(_e_4724));
    assign _e_4730 = \i [57:42];
    assign _e_4732 = \cfg [126:123];
    (* src = "src/sm.spade:220,62" *)
    
    \ferisc::bits::bit16  \bit16_0 (.v_i(_e_4730), .i_i(_e_4732), .output__(_e_4729));
    assign _e_4720 = _e_4721 ? _e_4724 : _e_4729;
    assign _e_28172 = {\osr_exhausted };
    assign _e_28171 = ~_e_28172;
    assign _e_28170 = _e_28171;
    always_comb begin
        priority casez ({_e_6615, _e_6617, _e_6619, _e_6621, _e_6623, _e_6625, _e_6627, _e_6629})
            8'b1???????: \jmp_taken  = _e_4701;
            8'b01??????: \jmp_taken  = \x_zero ;
            8'b001?????: \jmp_taken  = _e_4705;
            8'b0001????: \jmp_taken  = _e_28164;
            8'b00001???: \jmp_taken  = _e_4712;
            8'b000001??: \jmp_taken  = _e_4716;
            8'b0000001?: \jmp_taken  = _e_4720;
            8'b00000001: \jmp_taken  = _e_28170;
            8'b?: \jmp_taken  = 1'dx;
        endcase
    end
    assign \wait_index4  = \lo5 [3:0];
    assign \wait_index3  = \lo5 [2:0];
    assign _e_4745 = \instr  >> _e_4747;
    assign \wait_src  = _e_4745[1:0];
    assign _e_6630 = \wait_src  == _e_6631;
    assign _e_4754 = \i [57:42];
    (* src = "src/sm.spade:229,19" *)
    
    \ferisc::bits::bit16  \bit16_1 (.v_i(_e_4754), .i_i(\wait_index4 ), .output__(_e_4753));
    assign _e_4752 = {1'd1, _e_4753};
    assign _e_6632 = \wait_src  == _e_6633;
    assign _e_4761 = \i [57:42];
    assign _e_4763 = \cfg [81:78];
    (* src = "src/sm.spade:230,25" *)
    
    \ferisc::bits::rotr16  \rotr16_1 (.v_i(_e_4761), .s_i(_e_4763), .output__(_e_4760));
    (* src = "src/sm.spade:230,19" *)
    
    \ferisc::bits::bit16  \bit16_2 (.v_i(_e_4760), .i_i(\wait_index4 ), .output__(_e_4759));
    assign _e_4758 = {1'd1, _e_4759};
    assign _e_6634 = \wait_src  == _e_6635;
    assign _e_4769 = \i [41:34];
    (* src = "src/sm.spade:231,19" *)
    
    \ferisc::bits::bit8  \bit8_1 (.v_i(_e_4769), .i_i(\wait_index3 ), .output__(_e_4768));
    assign _e_4767 = {1'd1, _e_4768};
    assign _e_4773 = {1'd0, 1'bX};
    always_comb begin
        priority casez ({_e_6630, _e_6632, _e_6634, _e_6636})
            4'b1???: \wait_level  = _e_4752;
            4'b01??: \wait_level  = _e_4758;
            4'b001?: \wait_level  = _e_4767;
            4'b0001: \wait_level  = _e_4773;
            4'b?: \wait_level  = 2'dx;
        endcase
    end
    assign \level  = \wait_level [0:0];
    assign _e_6638 = \wait_level [1] == 1'd1;
    assign _e_6640 = _e_6638 && _e_6639;
    assign _e_28178 = \level  == \is_pull ;
    assign _e_6642 = \wait_level [1] == 1'd0;
    always_comb begin
        priority casez ({_e_6640, _e_6642})
            2'b1?: \wait_ok  = _e_28178;
            2'b01: \wait_ok  = _e_4783;
            2'b?: \wait_ok  = 1'dx;
        endcase
    end
    assign _e_4786 = \cfg [121];
    assign _e_28182 = {_e_4786};
    assign _e_28183 = {\x_zero };
    assign _e_28181 = _e_28182 & _e_28183;
    assign \wait_expired  = _e_28181;
    assign _e_4795 = \cfg [75];
    assign _e_4798 = \sample  == level_n1;
    assign _e_4794 = _e_4795 ? _e_4798 : \sample ;
    assign \rx_bit  = \manch  ? \sample  : _e_4794;
    assign _e_6643 = \hi3  == _e_6644;
    assign _e_4810 = \rx_bit  ? _e_4813 : _e_4815;
    assign _e_4807 = \coded_in  ? _e_4810 : \in_pins ;
    assign _e_6645 = \hi3  == _e_6646;
    assign _e_6647 = \hi3  == _e_6648;
    assign _e_6649 = \hi3  == _e_6650;
    assign _e_6651 = \hi3  == _e_6652;
    always_comb begin
        priority casez ({_e_6643, _e_6645, _e_6647, _e_6649, _e_6651, _e_6653})
            6'b1?????: \in_src  = _e_4807;
            6'b01????: \in_src  = \x ;
            6'b001???: \in_src  = \y ;
            6'b0001??: \in_src  = \isr ;
            6'b00001?: \in_src  = \osr ;
            6'b000001: \in_src  = _e_4827;
            6'b?: \in_src  = 32'dx;
        endcase
    end
    assign lhs_n5 = \in_src ;
    assign rhs_n5 = \cnt_mask ;
    assign _e_28195 = lhs_n5 & rhs_n5;
    assign \in_data  = _e_28195;
    (* src = "src/sm.spade:255,20" *)
    
    \ferisc::bits::sat_add32  \sat_add32_0 (.a_i(\isr_count ), .b_i(\cnt ), .output__(\in_count ));
    assign _e_4840 = \cfg [116:111];
    assign _e_28200 = \isr_count  >= _e_4840;
    assign _e_4846 = \cfg [116:111];
    (* src = "src/sm.spade:258,77" *)
    
    \core::ops::impl#81::wrapping_sub[2247]  \wrapping_sub_2 (.self_i(_e_4846), .rhs_i(\isr_count ), .output__(_e_4845));
    assign \push_need  = _e_28200 ? _e_4843 : _e_4845;
    assign _e_4851 = \cfg [120];
    assign _e_4853 = \cnt  >= \push_need ;
    assign _e_28206 = {_e_4851};
    assign _e_28207 = {_e_4853};
    assign _e_28205 = _e_28206 & _e_28207;
    assign \in_autopush  = _e_28205;
    assign _e_4859 = \i [0];
    assign _e_28216 = {\in_autopush };
    assign _e_28217 = {_e_4859};
    assign _e_28215 = _e_28216 & _e_28217;
    assign \in_stall  = _e_28215;
    assign _e_4863 = \cfg [119];
    assign _e_28226 = {_e_4863};
    assign _e_28227 = {\osr_exhausted };
    assign _e_28225 = _e_28226 & _e_28227;
    assign \out_refill  = _e_28225;
    assign _e_4869 = \i [1];
    assign _e_28236 = {\out_refill };
    assign _e_28237 = {_e_4869};
    assign _e_28235 = _e_28236 & _e_28237;
    assign \out_stall  = _e_28235;
    assign _e_4875 = \i [33:2];
    assign \osr_src  = \out_refill  ? _e_4875 : \osr ;
    assign \osr_count_src  = \out_refill  ? _e_4883 : \osr_count ;
    assign _e_4888 = \cfg [117];
    assign lhs_n6 = \osr_src ;
    assign rhs_n6 = _e_4894;
    assign _e_28247 = lhs_n6 & rhs_n6;
    assign _e_4892 = _e_28247;
    assign _e_4891 = _e_4892 == _e_4895;
    assign _e_4898 = \osr_src  >> _e_4900;
    assign _e_28254 = _e_4898 == _e_4901;
    assign \tx_bit  = _e_4888 ? _e_4891 : _e_28254;
    assign _e_28258 = {\tx_bit };
    assign _e_28257 = ~_e_28258;
    assign _e_4906 = _e_28257;
    assign _e_4909 = \cfg [75];
    assign _e_28264 = \tx_bit  == level_n1;
    assign _e_4908 = _e_4909 ? _e_28264 : \tx_bit ;
    assign \tx_line  = \manch  ? _e_4906 : _e_4908;
    assign \is_in  = __n1 == _e_4920;
    assign _e_4925 = \cfg [118];
    assign _e_4928 = \cfg [117];
    assign \rot_right  = \is_in  ? _e_4925 : _e_4928;
    assign _e_4935 = \cfg [118];
    assign \bits  = \cnt_mask ;
    assign _e_28270 = ~\bits ;
    assign _e_4941 = _e_28270;
    assign lhs_n7 = \isr ;
    assign rhs_n7 = _e_4941;
    assign _e_28277 = lhs_n7 & rhs_n7;
    assign _e_4939 = _e_28277;
    assign lhs_n8 = _e_4939;
    assign rhs_n8 = \in_data ;
    assign _e_28285 = lhs_n8 | rhs_n8;
    assign _e_4938 = _e_28285;
    assign _e_4934 = _e_4935 ? _e_4938 : \isr ;
    assign _e_4948 = \cfg [117];
    assign bits_n1 = \cnt_mask ;
    assign _e_28292 = ~bits_n1;
    assign _e_4953 = _e_28292;
    assign lhs_n9 = \osr_src ;
    assign rhs_n9 = _e_4953;
    assign _e_28299 = lhs_n9 & rhs_n9;
    assign _e_4951 = _e_28299;
    assign _e_4947 = _e_4948 ? _e_4951 : \osr_src ;
    assign \rot_src  = \is_in  ? _e_4934 : _e_4947;
    (* src = "src/sm.spade:282,59" *)
    
    \core::ops::impl#81::wrapping_sub[2248]  \wrapping_sub_3 (.self_i(_e_4964), .rhs_i(\lo5 ), .output__(_e_4963));
    assign \rot_amount  = \rot_right  ? \lo5  : _e_4963;
    (* src = "src/sm.spade:283,15" *)
    
    \ferisc::bits::rotr32  \rotr32_0 (.v_i(\rot_src ), .s_i(\rot_amount ), .output__(\rot ));
    assign _e_4972 = \cfg [118];
    assign bits_n2 = \cnt_mask ;
    assign _e_28306 = ~bits_n2;
    assign _e_4980 = _e_28306;
    assign lhs_n10 = \rot ;
    assign rhs_n10 = _e_4980;
    assign _e_28313 = lhs_n10 & rhs_n10;
    assign _e_28312 = _e_28313;
    assign lhs_n11 = _e_28312;
    assign rhs_n11 = \in_data ;
    assign _e_28321 = lhs_n11 | rhs_n11;
    assign _e_28320 = _e_28321;
    assign \in_isr  = _e_4972 ? \rot  : _e_28320;
    assign _e_4985 = \cfg [117];
    assign lhs_n12 = \osr_src ;
    assign rhs_n12 = \cnt_mask ;
    assign _e_28329 = lhs_n12 & rhs_n12;
    assign _e_4988 = _e_28329;
    (* src = "src/sm.spade:289,67" *)
    
    \ferisc::bits::rotl32  \rotl32_0 (.v_i(\osr_src ), .s_i(\lo5 ), .output__(_e_4993));
    assign lhs_n13 = _e_4993;
    assign rhs_n13 = \cnt_mask ;
    assign _e_28337 = lhs_n13 & rhs_n13;
    assign _e_28336 = _e_28337;
    assign \out_data  = _e_4985 ? _e_4988 : _e_28336;
    assign _e_4999 = \cfg [117];
    assign bits_n3 = \cnt_mask ;
    assign _e_28344 = ~bits_n3;
    assign _e_5006 = _e_28344;
    assign lhs_n14 = \rot ;
    assign rhs_n14 = _e_5006;
    assign _e_28351 = lhs_n14 & rhs_n14;
    assign _e_5004 = _e_28351;
    assign \out_osr  = _e_4999 ? \rot  : _e_5004;
    (* src = "src/sm.spade:291,21" *)
    
    \ferisc::bits::sat_add32  \sat_add32_1 (.a_i(\osr_count_src ), .b_i(\cnt ), .output__(\out_count ));
    assign _e_28358 = {\bit6 };
    assign _e_28357 = ~_e_28358;
    assign _e_28356 = _e_28357;
    assign _e_5020 = \cfg [116:111];
    assign _e_5018 = \isr_count  >= _e_5020;
    assign _e_28368 = {_e_28356};
    assign _e_28369 = {_e_5018};
    assign _e_28367 = _e_28368 | _e_28369;
    assign \push_go  = _e_28367;
    assign _e_28378 = {\bit6 };
    assign _e_28377 = ~_e_28378;
    assign _e_28376 = _e_28377;
    assign _e_28386 = {_e_28376};
    assign _e_28387 = {\osr_exhausted };
    assign _e_28385 = _e_28386 | _e_28387;
    assign \pull_go  = _e_28385;
    assign _e_28396 = {\pull_go };
    assign _e_28397 = {\bit5 };
    assign _e_28395 = _e_28396 & _e_28397;
    assign _e_28394 = _e_28395;
    assign _e_5035 = \i [1];
    assign _e_28406 = {_e_28394};
    assign _e_28407 = {_e_5035};
    assign _e_28405 = _e_28406 & _e_28407;
    assign _e_5031 = _e_28405;
    assign _e_28416 = {\push_go };
    assign _e_28417 = {\bit5 };
    assign _e_28415 = _e_28416 & _e_28417;
    assign _e_28414 = _e_28415;
    assign _e_5042 = \i [0];
    assign _e_28426 = {_e_28414};
    assign _e_28427 = {_e_5042};
    assign _e_28425 = _e_28426 & _e_28427;
    assign _e_28424 = _e_28425;
    assign \pp_stall  = \is_pull  ? _e_5031 : _e_28424;
    assign _e_5046 = \cfg [117];
    (* src = "src/sm.spade:302,49" *)
    
    \ferisc::bits::reverse32  \reverse32_0 (.v_i(\crc ), .output__(_e_5049));
    assign \crc_view  = _e_5046 ? _e_5049 : \crc ;
    assign __n2 = \instr [2:0];
    assign _e_5058 = \instr  >> _e_5060;
    assign \mov_op  = _e_5058[1:0];
    assign _e_6654 = __n2 == _e_6655;
    assign _e_6656 = __n2 == _e_6657;
    assign _e_6658 = __n2 == _e_6659;
    assign _e_6660 = __n2 == _e_6661;
    assign _e_6662 = __n2 == _e_6663;
    assign _e_6664 = __n2 == _e_6665;
    assign _e_6666 = __n2 == _e_6667;
    always_comb begin
        priority casez ({_e_6654, _e_6656, _e_6658, _e_6660, _e_6662, _e_6664, _e_6666, _e_6668})
            8'b1???????: \mov_raw  = \in_pins ;
            8'b01??????: \mov_raw  = \x ;
            8'b001?????: \mov_raw  = \y ;
            8'b0001????: \mov_raw  = \crc_view ;
            8'b00001???: \mov_raw  = \status ;
            8'b000001??: \mov_raw  = \isr ;
            8'b0000001?: \mov_raw  = \osr ;
            8'b00000001: \mov_raw  = _e_5079;
            8'b?: \mov_raw  = 32'dx;
        endcase
    end
    assign _e_6669 = \mov_op  == _e_6670;
    assign bits_n4 = \mov_raw ;
    assign _e_28436 = ~bits_n4;
    assign _e_28435 = _e_28436;
    assign _e_6671 = \mov_op  == _e_6672;
    (* src = "src/sm.spade:317,14" *)
    
    \ferisc::bits::reverse32  \reverse32_1 (.v_i(\mov_raw ), .output__(_e_5087));
    always_comb begin
        priority casez ({_e_6669, _e_6671, _e_6673})
            3'b1??: \mov_val  = _e_28435;
            3'b01?: \mov_val  = _e_5087;
            3'b001: \mov_val  = \mov_raw ;
            3'b?: \mov_val  = 32'dx;
        endcase
    end
    assign _e_6674 = __n1 == _e_6675;
    assign _e_28442 = {\wait_ok };
    assign _e_28441 = ~_e_28442;
    assign _e_28440 = _e_28441;
    assign _e_28450 = {\wait_expired };
    assign _e_28449 = ~_e_28450;
    assign _e_5098 = _e_28449;
    assign _e_28458 = {_e_28440};
    assign _e_28459 = {_e_5098};
    assign _e_28457 = _e_28458 & _e_28459;
    assign _e_28456 = _e_28457;
    assign _e_6676 = __n1 == _e_6677;
    assign _e_6678 = __n1 == _e_6679;
    assign _e_6680 = __n1 == _e_6681;
    always_comb begin
        priority casez ({_e_6674, _e_6676, _e_6678, _e_6680, _e_6682})
            5'b1????: \op_stall  = _e_28456;
            5'b01???: \op_stall  = \in_stall ;
            5'b001??: \op_stall  = \out_stall ;
            5'b0001?: \op_stall  = \pp_stall ;
            5'b00001: \op_stall  = _e_5107;
            5'b?: \op_stall  = 1'dx;
        endcase
    end
    assign _e_28468 = {\pace_wait };
    assign _e_28469 = {\extra_due };
    assign _e_28467 = _e_28468 | _e_28469;
    assign _e_28466 = _e_28467;
    assign _e_28478 = {\coded };
    assign _e_28479 = {_e_28466};
    assign _e_28477 = _e_28478 & _e_28479;
    assign _e_28476 = _e_28477;
    assign _e_28488 = {\op_stall };
    assign _e_28489 = {_e_28476};
    assign _e_28487 = _e_28488 | _e_28489;
    assign \stall  = _e_28487;
    assign _e_28498 = {\stall };
    assign _e_28497 = ~_e_28498;
    assign _e_28496 = _e_28497;
    assign _e_28506 = {\issue };
    assign _e_28507 = {_e_28496};
    assign _e_28505 = _e_28506 & _e_28507;
    assign \complete  = _e_28505;
    assign _e_5125 = \pc  >> _e_5127;
    assign \page  = _e_5125[2:0];
    assign _e_5131 = \i [74:58];
    assign __n3 = _e_5131[15:0];
    assign _e_28519 = _e_5131[16] == 1'd1;
    assign _e_28521 = _e_28519 && _e_28520;
    assign _e_28522 = _e_5131[16] == 1'd0;
    always_comb begin
        priority casez ({_e_28521, _e_28522})
            2'b1?: _e_28514 = _e_28516;
            2'b01: _e_28514 = _e_28518;
            2'b?: _e_28514 = 1'dx;
        endcase
    end
    assign _e_5138 = \cfg [134:127];
    assign _e_5136 = \pc  == _e_5138;
    assign _e_5141 = \cfg [142:135];
    (* src = "src/sm.spade:341,101" *)
    
    \core::ops::impl#79::wrapping_add[2249]  \wrapping_add_0 (.self_i(\pc ), .rhs_i(_e_5146), .output__(_e_5144));
    assign _e_5135 = _e_5136 ? _e_5141 : _e_5144;
    assign \pc_seq  = _e_28514 ? \pc  : _e_5135;
    (* src = "src/sm.spade:342,31" *)
    
    \std::num::impl#32::concat[2224]  \concat_0 (.self_i(\page ), .other_i(\lo5 ), .output__(\jmp_target ));
    assign \out_target  = \out_data [7:0];
    assign \mov_target  = \mov_val [7:0];
    assign _e_5159 = __n1 == _e_5161;
    assign _e_5162 = \hi3  == _e_5164;
    assign _e_28536 = {_e_5159};
    assign _e_28537 = {_e_5162};
    assign _e_28535 = _e_28536 & _e_28537;
    assign \take_out  = _e_28535;
    assign _e_28544 = __n1 == _e_5169;
    assign _e_28546 = \hi3  == _e_5172;
    assign _e_28550 = {_e_28544};
    assign _e_28551 = {_e_28546};
    assign _e_28549 = _e_28550 & _e_28551;
    assign \take_mov  = _e_28549;
    assign _e_5175 = __n1 == _e_5177;
    assign _e_28562 = {_e_5175};
    assign _e_28563 = {\jmp_taken };
    assign _e_28561 = _e_28562 & _e_28563;
    assign \take_jmp  = _e_28561;
    assign _e_5188 = \take_jmp  ? \jmp_target  : \pc_seq ;
    assign _e_5184 = \take_mov  ? \mov_target  : _e_5188;
    assign \pc_next  = \take_out  ? \out_target  : _e_5184;
    (* src = "src/sm.spade:361,17" *)
    
    \core::ops::impl#81::wrapping_sub[2250]  \wrapping_sub_4 (.self_i(\x ), .rhs_i(_e_5197), .output__(\x_dec ));
    (* src = "src/sm.spade:362,17" *)
    
    \core::ops::impl#81::wrapping_sub[2250]  \wrapping_sub_5 (.self_i(\y ), .rhs_i(_e_5201), .output__(\y_dec ));
    assign \set_val  = {27'b0, \lo5 };
    assign _e_6683 = __n1 == _e_6684;
    assign _e_5211 = \hi3  == _e_5213;
    assign _e_28574 = {\x_zero };
    assign _e_28573 = ~_e_28574;
    assign _e_28572 = _e_28573;
    assign _e_28582 = {_e_5211};
    assign _e_28583 = {_e_28572};
    assign _e_28581 = _e_28582 & _e_28583;
    assign _e_5210 = _e_28581;
    assign _e_5209 = _e_5210 ? \x_dec  : \x ;
    assign _e_6685 = __n1 == _e_6686;
    assign _e_5222 = \hi3  == _e_5224;
    assign _e_5221 = _e_5222 ? \out_data  : \x ;
    assign _e_6687 = __n1 == _e_6688;
    assign _e_5231 = \hi3  == _e_5233;
    assign _e_5230 = _e_5231 ? \mov_val  : \x ;
    assign _e_6689 = __n1 == _e_6690;
    assign _e_28594 = \hi3  == _e_5242;
    assign _e_5239 = _e_28594 ? \set_val  : \x ;
    always_comb begin
        priority casez ({_e_6683, _e_6685, _e_6687, _e_6689, _e_6691})
            5'b1????: \x_next  = _e_5209;
            5'b01???: \x_next  = _e_5221;
            5'b001??: \x_next  = _e_5230;
            5'b0001?: \x_next  = _e_5239;
            5'b00001: \x_next  = \x ;
            5'b?: \x_next  = 32'dx;
        endcase
    end
    assign _e_6692 = __n1 == _e_6693;
    assign _e_5255 = \hi3  == _e_5257;
    assign _e_5258 = \y  != _e_5260;
    assign _e_28602 = {_e_5255};
    assign _e_28603 = {_e_5258};
    assign _e_28601 = _e_28602 & _e_28603;
    assign _e_5254 = _e_28601;
    assign _e_5253 = _e_5254 ? \y_dec  : \y ;
    assign _e_6694 = __n1 == _e_6695;
    assign _e_5267 = \hi3  == _e_5269;
    assign _e_5266 = _e_5267 ? \out_data  : \y ;
    assign _e_6696 = __n1 == _e_6697;
    assign _e_5276 = \hi3  == _e_5278;
    assign _e_5275 = _e_5276 ? \mov_val  : \y ;
    assign _e_6698 = __n1 == _e_6699;
    assign _e_28614 = \hi3  == _e_5287;
    assign _e_5284 = _e_28614 ? \set_val  : \y ;
    always_comb begin
        priority casez ({_e_6692, _e_6694, _e_6696, _e_6698, _e_6700})
            5'b1????: \y_next  = _e_5253;
            5'b01???: \y_next  = _e_5266;
            5'b001??: \y_next  = _e_5275;
            5'b0001?: \y_next  = _e_5284;
            5'b00001: \y_next  = \y ;
            5'b?: \y_next  = 32'dx;
        endcase
    end
    assign _e_6701 = __n1 == _e_6702;
    assign _e_5304 = {1'd1, \in_isr };
    assign _e_5301 = {_e_5302, _e_5303, _e_5304};
    assign _e_5310 = {1'd0, 32'bX};
    assign _e_5307 = {\in_isr , \in_count , _e_5310};
    assign _e_5298 = \in_autopush  ? _e_5301 : _e_5307;
    assign _e_6703 = __n1 == _e_6704;
    assign _e_28616 = \hi3  == _e_5315;
    assign _e_5320 = {1'd0, 32'bX};
    assign _e_5317 = {\out_data , \cnt , _e_5320};
    assign _e_5325 = {1'd0, 32'bX};
    assign _e_5322 = {\isr , \isr_count , _e_5325};
    assign _e_5312 = _e_28616 ? _e_5317 : _e_5322;
    assign _e_6705 = __n1 == _e_6706;
    assign _e_28620 = {\is_pull };
    assign _e_28619 = ~_e_28620;
    assign _e_28618 = _e_28619;
    assign _e_28628 = {_e_28618};
    assign _e_28629 = {\push_go };
    assign _e_28627 = _e_28628 & _e_28629;
    assign _e_5328 = _e_28627;
    assign _e_5337 = \i [0];
    assign _e_5340 = {1'd0, 32'bX};
    assign _e_5342 = {1'd1, \isr };
    assign _e_5336 = _e_5337 ? _e_5340 : _e_5342;
    assign _e_5333 = {_e_5334, _e_5335, _e_5336};
    assign _e_5348 = {1'd0, 32'bX};
    assign _e_5345 = {\isr , \isr_count , _e_5348};
    assign _e_5327 = _e_5328 ? _e_5333 : _e_5345;
    assign _e_6707 = __n1 == _e_6708;
    assign _e_5351 = \hi3  == _e_5353;
    assign _e_5358 = {1'd0, 32'bX};
    assign _e_5355 = {\mov_val , _e_5357, _e_5358};
    assign _e_5363 = {1'd0, 32'bX};
    assign _e_5360 = {\isr , \isr_count , _e_5363};
    assign _e_5350 = _e_5351 ? _e_5355 : _e_5360;
    assign _e_5368 = {1'd0, 32'bX};
    assign _e_5365 = {\isr , \isr_count , _e_5368};
    always_comb begin
        priority casez ({_e_6701, _e_6703, _e_6705, _e_6707, _e_6709})
            5'b1????: \isr_upd  = _e_5298;
            5'b01???: \isr_upd  = _e_5312;
            5'b001??: \isr_upd  = _e_5327;
            5'b0001?: \isr_upd  = _e_5350;
            5'b00001: \isr_upd  = _e_5365;
            5'b?: \isr_upd  = 71'dx;
        endcase
    end
    assign _e_6710 = __n1 == _e_6711;
    assign _e_5373 = {\out_osr , \out_count , \out_refill };
    assign _e_6712 = __n1 == _e_6713;
    assign _e_28640 = {\is_pull };
    assign _e_28641 = {\pull_go };
    assign _e_28639 = _e_28640 & _e_28641;
    assign _e_28638 = _e_28639;
    assign _e_5384 = \i [1];
    assign _e_5387 = {\x , _e_5389, _e_5390};
    assign _e_5393 = \i [33:2];
    assign _e_5392 = {_e_5393, _e_5395, _e_5396};
    assign _e_5383 = _e_5384 ? _e_5387 : _e_5392;
    assign _e_5398 = {\osr , \osr_count , _e_5401};
    assign _e_5378 = _e_28638 ? _e_5383 : _e_5398;
    assign _e_6714 = __n1 == _e_6715;
    assign _e_5404 = \hi3  == _e_5406;
    assign _e_5408 = {\mov_val , _e_5410, _e_5411};
    assign _e_5413 = {\osr , \osr_count , _e_5416};
    assign _e_5403 = _e_5404 ? _e_5408 : _e_5413;
    assign _e_5418 = {\osr , \osr_count , _e_5421};
    always_comb begin
        priority casez ({_e_6710, _e_6712, _e_6714, _e_6716})
            4'b1???: \osr_upd  = _e_5373;
            4'b01??: \osr_upd  = _e_5378;
            4'b001?: \osr_upd  = _e_5403;
            4'b0001: \osr_upd  = _e_5418;
            4'b?: \osr_upd  = 39'dx;
        endcase
    end
    assign _e_5428 = \cfg [77];
    assign _e_28652 = {\coded_set };
    assign _e_28653 = {_e_5428};
    assign _e_28651 = _e_28652 & _e_28653;
    assign _e_28650 = _e_28651;
    assign _e_28662 = {_e_28650};
    assign _e_28663 = {\extra_due };
    assign _e_28661 = _e_28662 & _e_28663;
    assign _e_28660 = _e_28661;
    assign _e_28672 = {\coded_out };
    assign _e_28673 = {_e_28660};
    assign _e_28671 = _e_28672 | _e_28673;
    assign \code_pins  = _e_28671;
    assign \code_line  = \extra_due  ? \extra_line  : \tx_line ;
    assign _e_5440 = __n1 == _e_5442;
    assign _e_28684 = {\code_pins };
    assign _e_28683 = ~_e_28684;
    assign _e_5443 = _e_28683;
    assign _e_28692 = {_e_5440};
    assign _e_28693 = {_e_5443};
    assign _e_28691 = _e_28692 & _e_28693;
    assign \is_set  = _e_28691;
    assign _e_5447 = \cfg [95:92];
    assign _e_5450 = \cfg [91:89];
    assign _e_5449 = {2'b0, _e_5450};
    (* src = "src/sm.spade:412,21" *)
    
    \ferisc::bits::group_mask  \group_mask_0 (.base_i(_e_5447), .count_i(_e_5449), .output__(\set_group ));
    assign _e_5454 = \cfg [104:101];
    assign _e_5456 = \cfg [100:96];
    (* src = "src/sm.spade:413,21" *)
    
    \ferisc::bits::group_mask  \group_mask_1 (.base_i(_e_5454), .count_i(_e_5456), .output__(\out_group ));
    assign \pin_group  = \is_set  ? \set_group  : \out_group ;
    assign _e_5467 = \code_line  ? _e_5470 : _e_5472;
    assign _e_5473 = \cfg [104:101];
    (* src = "src/sm.spade:417,21" *)
    
    \ferisc::bits::rotl16  \rotl16_0 (.v_i(_e_5467), .s_i(_e_5473), .output__(\code_vals ));
    assign _e_5477 = {11'b0, \lo5 };
    assign _e_5479 = \cfg [95:92];
    (* src = "src/sm.spade:418,20" *)
    
    \ferisc::bits::rotl16  \rotl16_1 (.v_i(_e_5477), .s_i(_e_5479), .output__(\set_vals ));
    assign _e_5483 = \mov_val [15:0];
    assign _e_5485 = \cfg [104:101];
    (* src = "src/sm.spade:419,20" *)
    
    \ferisc::bits::rotl16  \rotl16_2 (.v_i(_e_5483), .s_i(_e_5485), .output__(\mov_vals ));
    assign _e_5489 = \out_data [15:0];
    assign _e_5491 = \cfg [104:101];
    (* src = "src/sm.spade:420,20" *)
    
    \ferisc::bits::rotl16  \rotl16_3 (.v_i(_e_5489), .s_i(_e_5491), .output__(\out_vals ));
    assign _e_5503 = __n1 == _e_5505;
    assign _e_5502 = _e_5503 ? \mov_vals  : \out_vals ;
    assign _e_5498 = \is_set  ? \set_vals  : _e_5502;
    assign \pin_vals  = \code_pins  ? \code_vals  : _e_5498;
    assign _e_5512 = \cfg [88:85];
    assign _e_5514 = {2'b0, \side_bits };
    (* src = "src/sm.spade:431,22" *)
    
    \ferisc::bits::group_mask  \group_mask_2 (.base_i(_e_5512), .count_i(_e_5514), .output__(\side_group ));
    assign _e_5518 = {11'b0, \side_val };
    assign _e_5520 = \cfg [88:85];
    (* src = "src/sm.spade:432,21" *)
    
    \ferisc::bits::rotl16  \rotl16_4 (.v_i(_e_5518), .s_i(_e_5520), .output__(\side_vals ));
    assign _e_6717 = __n1 == _e_6718;
    assign _e_6719 = __n1 == _e_6720;
    assign _e_5528 = \hi3  == _e_5530;
    assign _e_6721 = __n1 == _e_6722;
    always_comb begin
        priority casez ({_e_6717, _e_6719, _e_6721, _e_6723})
            4'b1???: \pin_dst_ok  = _e_5526;
            4'b01??: \pin_dst_ok  = _e_5528;
            4'b001?: \pin_dst_ok  = _e_5532;
            4'b0001: \pin_dst_ok  = _e_5534;
            4'b?: \pin_dst_ok  = 1'dx;
        endcase
    end
    assign _e_28706 = {\complete };
    assign _e_28707 = {\pin_dst_ok };
    assign _e_28705 = _e_28706 & _e_28707;
    assign _e_5537 = _e_28705;
    assign _e_28716 = {\slot };
    assign _e_28717 = {\slot_drives };
    assign _e_28715 = _e_28716 & _e_28717;
    assign _e_5540 = _e_28715;
    assign _e_28726 = {_e_5537};
    assign _e_28727 = {_e_5540};
    assign _e_28725 = _e_28726 | _e_28727;
    assign \pin_write  = _e_28725;
    assign _e_28736 = {\pin_write };
    assign _e_28735 = ~_e_28736;
    assign _e_28734 = _e_28735;
    assign _e_5548 = {_e_5549, _e_5550, _e_5551, _e_5552};
    assign _e_6724 = \hi3  == _e_6725;
    assign _e_5557 = {\pin_group , \pin_vals , _e_5560, _e_5561};
    assign _e_6726 = \hi3  == _e_6727;
    assign _e_5563 = {_e_5564, _e_5565, \pin_group , \pin_vals };
    assign _e_5569 = {_e_5570, _e_5571, _e_5572, _e_5573};
    always_comb begin
        priority casez ({_e_6724, _e_6726, _e_6728})
            3'b1??: _e_5554 = _e_5557;
            3'b01?: _e_5554 = _e_5563;
            3'b001: _e_5554 = _e_5569;
            3'b?: _e_5554 = 64'dx;
        endcase
    end
    assign \pin_upd  = _e_28734 ? _e_5548 : _e_5554;
    assign \instr_out_mask  = \pin_upd [63:48];
    assign \instr_out_val  = \pin_upd [47:32];
    assign \dir_mask  = \pin_upd [31:16];
    assign \dir_val  = \pin_upd [15:0];
    assign \side_mask  = \issue  ? \side_group  : _e_5586;
    assign lhs_n15 = \instr_out_mask ;
    assign rhs_n15 = \side_mask ;
    assign _e_28745 = lhs_n15 | rhs_n15;
    assign \out_mask  = _e_28745;
    assign bits_n5 = \side_mask ;
    assign _e_28752 = ~bits_n5;
    assign _e_5596 = _e_28752;
    assign lhs_n16 = \instr_out_val ;
    assign rhs_n16 = _e_5596;
    assign _e_28759 = lhs_n16 & rhs_n16;
    assign _e_28758 = _e_28759;
    assign lhs_n17 = \side_vals ;
    assign rhs_n17 = \side_mask ;
    assign _e_28767 = lhs_n17 & rhs_n17;
    assign _e_5598 = _e_28767;
    assign lhs_n18 = _e_28758;
    assign rhs_n18 = _e_5598;
    assign _e_28775 = lhs_n18 | rhs_n18;
    assign _e_5593 = _e_28775;
    assign lhs_n19 = _e_5593;
    assign rhs_n19 = \out_mask ;
    assign _e_28783 = lhs_n19 & rhs_n19;
    assign \out_val  = _e_28783;
    assign \irq_index  = \instr [2:0];
    assign _e_5610 = __n1 == _e_5612;
    assign _e_28792 = {\complete };
    assign _e_28793 = {_e_5610};
    assign _e_28791 = _e_28792 & _e_28793;
    assign _e_5608 = _e_28791;
    assign _e_28802 = {\bit6 };
    assign _e_28801 = ~_e_28802;
    assign _e_28800 = _e_28801;
    assign _e_28810 = {_e_5608};
    assign _e_28811 = {_e_28800};
    assign _e_28809 = _e_28810 & _e_28811;
    assign _e_5607 = _e_28809;
    (* src = "src/sm.spade:458,55" *)
    
    \ferisc::bits::onehot8  \onehot8_0 (.i_i(\irq_index ), .output__(_e_5616));
    assign \irq_set  = _e_5607 ? _e_5616 : _e_5619;
    assign _e_28818 = __n1 == _e_5627;
    assign _e_28822 = {\complete };
    assign _e_28823 = {_e_28818};
    assign _e_28821 = _e_28822 & _e_28823;
    assign _e_28820 = _e_28821;
    assign _e_28832 = {_e_28820};
    assign _e_28833 = {\bit6 };
    assign _e_28831 = _e_28832 & _e_28833;
    assign _e_5622 = _e_28831;
    (* src = "src/sm.spade:460,9" *)
    
    \ferisc::bits::onehot8  \onehot8_1 (.i_i(\irq_index ), .output__(_e_5630));
    assign _e_28840 = __n1 == _e_5640;
    assign _e_28844 = {\complete };
    assign _e_28845 = {_e_28840};
    assign _e_28843 = _e_28844 & _e_28845;
    assign _e_28842 = _e_28843;
    assign _e_28852 = \wait_src  == _e_5643;
    assign _e_28856 = {_e_28842};
    assign _e_28857 = {_e_28852};
    assign _e_28855 = _e_28856 & _e_28857;
    assign _e_28854 = _e_28855;
    assign _e_28866 = {_e_28854};
    assign _e_28867 = {\is_pull };
    assign _e_28865 = _e_28866 & _e_28867;
    assign _e_28864 = _e_28865;
    assign _e_28876 = {\wait_expired };
    assign _e_28875 = ~_e_28876;
    assign _e_5645 = _e_28875;
    assign _e_28884 = {_e_28864};
    assign _e_28885 = {_e_5645};
    assign _e_28883 = _e_28884 & _e_28885;
    assign _e_5633 = _e_28883;
    (* src = "src/sm.spade:462,9" *)
    
    \ferisc::bits::onehot8  \onehot8_2 (.i_i(\wait_index3 ), .output__(_e_5648));
    assign _e_5656 = __n1 == _e_5658;
    assign _e_28896 = {\complete };
    assign _e_28897 = {_e_5656};
    assign _e_28895 = _e_28896 & _e_28897;
    assign _e_5654 = _e_28895;
    assign _e_28904 = \hi3  == _e_5661;
    assign _e_28908 = {_e_5654};
    assign _e_28909 = {_e_28904};
    assign _e_28907 = _e_28908 & _e_28909;
    assign _e_5653 = _e_28907;
    assign _e_5662 = \cfg [122];
    assign _e_28918 = {_e_5653};
    assign _e_28919 = {_e_5662};
    assign _e_28917 = _e_28918 & _e_28919;
    assign _e_5652 = _e_28917;
    assign _e_28928 = {_e_5652};
    assign _e_28929 = {\jmp_taken };
    assign _e_28927 = _e_28928 & _e_28929;
    assign _e_5651 = _e_28927;
    (* src = "src/sm.spade:464,9" *)
    
    \ferisc::bits::onehot8  \onehot8_3 (.i_i(\jmp_flag ), .output__(_e_5666));
    assign _e_5650 = _e_5651 ? _e_5666 : _e_5669;
    assign _e_5632 = _e_5633 ? _e_5648 : _e_5650;
    assign \irq_clr  = _e_5622 ? _e_5630 : _e_5632;
    assign \isr_n  = \isr_upd [70:39];
    assign \isr_count_n  = \isr_upd [38:33];
    assign \rx_word  = \isr_upd [32:0];
    assign \osr_n  = \osr_upd [38:7];
    assign \osr_count_n  = \osr_upd [6:1];
    assign \popped  = \osr_upd [0];
    assign _e_5682 = \i [92];
    assign _e_5686 = \complete  ? \pc_next  : \pc ;
    assign \fetch_addr  = _e_5682 ? _e_5685 : _e_5686;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pc  <= _e_5696;
        end
        else begin
            \pc  <= \fetch_addr ;
        end
    end
    assign _e_5703 = __n1 == _e_5705;
    assign _e_28940 = {\issue };
    assign _e_28941 = {_e_5703};
    assign _e_28939 = _e_28940 & _e_28941;
    assign _e_5701 = _e_28939;
    assign _e_5706 = \cfg [121];
    assign _e_28950 = {_e_5701};
    assign _e_28951 = {_e_5706};
    assign _e_28949 = _e_28950 & _e_28951;
    assign _e_5700 = _e_28949;
    assign _e_28960 = {\wait_ok };
    assign _e_28959 = ~_e_28960;
    assign _e_28958 = _e_28959;
    assign _e_28968 = {_e_5700};
    assign _e_28969 = {_e_28958};
    assign _e_28967 = _e_28968 & _e_28969;
    assign _e_5699 = _e_28967;
    assign _e_28978 = {\x_zero };
    assign _e_28977 = ~_e_28978;
    assign _e_5710 = _e_28977;
    assign _e_28986 = {_e_5699};
    assign _e_28987 = {_e_5710};
    assign _e_28985 = _e_28986 & _e_28987;
    assign \wait_count  = _e_28985;
    assign _e_5718 = \i [92];
    assign _e_5726 = \wait_count  ? \x_dec  : \x ;
    assign _e_5722 = \complete  ? \x_next  : _e_5726;
    assign _e_5717 = _e_5718 ? _e_5721 : _e_5722;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \x  <= _e_5716;
        end
        else begin
            \x  <= _e_5717;
        end
    end
    assign _e_5737 = \i [92];
    assign _e_5741 = \complete  ? \y_next  : \y ;
    assign _e_5736 = _e_5737 ? _e_5740 : _e_5741;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \y  <= _e_5735;
        end
        else begin
            \y  <= _e_5736;
        end
    end
    assign _e_5752 = \i [92];
    assign _e_5756 = \complete  ? \isr_n  : \isr ;
    assign _e_5751 = _e_5752 ? _e_5755 : _e_5756;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr  <= _e_5750;
        end
        else begin
            \isr  <= _e_5751;
        end
    end
    assign _e_5767 = \i [92];
    assign _e_5771 = \complete  ? \isr_count_n  : \isr_count ;
    assign _e_5766 = _e_5767 ? _e_5770 : _e_5771;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr_count  <= _e_5765;
        end
        else begin
            \isr_count  <= _e_5766;
        end
    end
    assign _e_5782 = \i [92];
    assign _e_5786 = \complete  ? \osr_n  : \osr ;
    assign _e_5781 = _e_5782 ? _e_5785 : _e_5786;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr  <= _e_5780;
        end
        else begin
            \osr  <= _e_5781;
        end
    end
    assign _e_5797 = \i [92];
    assign _e_5801 = \complete  ? \osr_count_n  : \osr_count ;
    assign _e_5796 = _e_5797 ? _e_5800 : _e_5801;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr_count  <= _e_5795;
        end
        else begin
            \osr_count  <= _e_5796;
        end
    end
    assign _e_5812 = \i [92];
    assign _e_28996 = {\step };
    assign _e_28997 = {\in_delay };
    assign _e_28995 = _e_28996 & _e_28997;
    assign _e_28994 = _e_28995;
    (* src = "src/sm.spade:493,13" *)
    
    \core::ops::impl#81::wrapping_sub[2248]  \wrapping_sub_6 (.self_i(\delay ), .rhs_i(_e_5823), .output__(_e_5821));
    assign _e_5824 = \complete  ? \delay_val  : \delay ;
    assign _e_5816 = _e_28994 ? _e_5821 : _e_5824;
    assign _e_5811 = _e_5812 ? _e_5815 : _e_5816;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \delay  <= _e_5810;
        end
        else begin
            \delay  <= _e_5811;
        end
    end
    assign _e_29006 = {\coded_out };
    assign _e_29007 = {\coded_in };
    assign _e_29005 = _e_29006 | _e_29007;
    assign _e_5832 = _e_29005;
    assign _e_29016 = {\complete };
    assign _e_29017 = {_e_5832};
    assign _e_29015 = _e_29016 & _e_29017;
    assign \code_done  = _e_29015;
    assign _e_29026 = {\complete };
    assign _e_29027 = {\coded_set };
    assign _e_29025 = _e_29026 & _e_29027;
    assign \set_done  = _e_29025;
    assign \code_bit  = \coded_out  ? \tx_bit  : \rx_bit ;
    assign \code_level  = \coded_out  ? \tx_line  : \sample ;
    assign _e_5855 = \run  + _e_5857;
    assign \run_inc  = _e_5855[2:0];
    assign _e_5860 = \cfg [74];
    assign _e_5863 = \code_bit  ? \run_inc  : _e_5868;
    assign _e_29034 = \code_level  == level_n1;
    assign _e_5870 = _e_29034 ? \run_inc  : _e_5877;
    assign \run_data  = _e_5860 ? _e_5863 : _e_5870;
    assign _e_5880 = \cfg [117];
    (* src = "src/sm.spade:511,53" *)
    
    \ferisc::bits::reverse32  \reverse32_2 (.v_i(\mov_val ), .output__(_e_5883));
    assign \crc_load_raw  = _e_5880 ? _e_5883 : \mov_val ;
    assign _e_5890 = \cfg [31:0];
    assign lhs_n20 = \crc_load_raw ;
    assign rhs_n20 = _e_5890;
    assign _e_29039 = lhs_n20 & rhs_n20;
    assign \crc_load  = _e_29039;
    assign _e_5898 = \i [92];
    assign _e_29044 = __n1 == _e_5908;
    assign _e_29048 = {\complete };
    assign _e_29049 = {_e_29044};
    assign _e_29047 = _e_29048 & _e_29049;
    assign _e_29046 = _e_29047;
    assign _e_5909 = \hi3  == _e_5911;
    assign _e_29060 = {_e_29046};
    assign _e_29061 = {_e_5909};
    assign _e_29059 = _e_29060 & _e_29061;
    assign _e_5903 = _e_29059;
    assign _e_5919 = \cfg [63:32];
    (* src = "src/sm.spade:519,13" *)
    
    \ferisc::sm::crc_step  \crc_step_0 (.crc_i(\crc ), .poly_i(_e_5919), .d_i(\code_bit ), .output__(_e_5917));
    assign _e_5914 = \code_done  ? _e_5917 : \crc ;
    assign _e_5902 = _e_5903 ? \crc_load  : _e_5914;
    assign _e_5897 = _e_5898 ? _e_5901 : _e_5902;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crc  <= _e_5896;
        end
        else begin
            \crc  <= _e_5897;
        end
    end
    assign _e_5930 = \i [92];
    assign _e_29070 = {_e_5930};
    assign _e_29071 = {\set_done };
    assign _e_29069 = _e_29070 | _e_29071;
    assign _e_29068 = _e_29069;
    assign _e_5939 = \cfg [74];
    assign _e_5938 = _e_5939 ? _e_5942 : _e_5944;
    assign _e_5945 = \code_done  ? \run_data  : \run ;
    assign _e_5935 = \slot  ? _e_5938 : _e_5945;
    assign _e_5928 = _e_29068 ? _e_5934 : _e_5935;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \run  <= _e_5927;
        end
        else begin
            \run  <= _e_5928;
        end
    end
    assign _e_5956 = \i [92];
    assign _e_5963 = \coded_in  ? \sample  : \extra_line ;
    assign lhs_n21 = \lo5 ;
    assign rhs_n21 = _e_5975;
    assign _e_29081 = lhs_n21 & rhs_n21;
    assign _e_5973 = _e_29081;
    assign _e_5972 = _e_5973 == _e_5976;
    assign _e_29090 = {\manch };
    assign _e_29091 = {\coded_out };
    assign _e_29089 = _e_29090 & _e_29091;
    assign _e_29088 = _e_29089;
    assign _e_5980 = _e_29088 ? \tx_bit  : \code_level ;
    assign _e_5977 = \code_done  ? _e_5980 : level_n1;
    assign _e_5969 = \set_done  ? _e_5972 : _e_5977;
    assign _e_5960 = \slot  ? _e_5963 : _e_5969;
    assign _e_5955 = _e_5956 ? _e_5959 : _e_5960;
    always @(posedge \clk ) begin
        if (\rst ) begin
            level_n1 <= _e_5954;
        end
        else begin
            level_n1 <= _e_5955;
        end
    end
    assign _e_5996 = \i [92];
    assign _e_29100 = {_e_5996};
    assign _e_29101 = {\set_done };
    assign _e_29099 = _e_29100 | _e_29101;
    assign _e_5995 = _e_29099;
    assign _e_29110 = {\slot };
    assign _e_29111 = {\manch };
    assign _e_29109 = _e_29110 & _e_29111;
    assign _e_29108 = _e_29109;
    assign _e_29120 = {\half };
    assign _e_29119 = ~_e_29120;
    assign _e_6006 = _e_29119;
    assign _e_29128 = {\code_done };
    assign _e_29129 = {\manch };
    assign _e_29127 = _e_29128 & _e_29129;
    assign _e_6009 = _e_29127;
    assign _e_6008 = _e_6009 ? \coded_out  : \half ;
    assign _e_6001 = _e_29108 ? _e_6006 : _e_6008;
    assign _e_5994 = _e_5995 ? _e_6000 : _e_6001;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \half  <= _e_5993;
        end
        else begin
            \half  <= _e_5994;
        end
    end
    assign _e_6021 = \i [92];
    assign _e_6025 = \step  ? \sample  : \last ;
    assign _e_6020 = _e_6021 ? _e_6024 : _e_6025;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \last  <= _e_6019;
        end
        else begin
            \last  <= _e_6020;
        end
    end
    assign _e_6033 = \cfg [68:64];
    assign _e_6032 = _e_6033 == _e_6035;
    assign _e_6041 = \cfg [68:64];
    (* src = "src/sm.spade:567,71" *)
    
    \core::ops::impl#81::wrapping_sub[2248]  \wrapping_sub_7 (.self_i(_e_6041), .rhs_i(_e_6043), .output__(_e_6040));
    assign _e_6039 = _e_6040 >> _e_6044;
    assign \half_period  = _e_6032 ? _e_6037 : _e_6039;
    assign _e_6050 = \cfg [68:64];
    assign _e_6049 = _e_6050 != _e_6052;
    assign _e_29142 = {\edge };
    assign _e_29143 = {_e_6049};
    assign _e_29141 = _e_29142 & _e_29143;
    assign _e_29140 = _e_29141;
    assign _e_6056 = \cfg [68:64];
    assign _e_6055 = _e_6056 + _e_6058;
    assign _e_6054 = _e_6055[4:0];
    assign _e_6060 = \cfg [68:64];
    assign \period_nudged  = _e_29140 ? _e_6054 : _e_6060;
    assign _e_6068 = \i [92];
    assign _e_29152 = {\complete };
    assign _e_29153 = {\coded };
    assign _e_29151 = _e_29152 & _e_29153;
    assign _e_6075 = _e_29151;
    assign _e_29162 = {\slot };
    assign _e_29163 = {_e_6075};
    assign _e_29161 = _e_29162 | _e_29163;
    assign _e_6073 = _e_29161;
    assign _e_29172 = {\step };
    assign _e_29173 = {\pace_wait };
    assign _e_29171 = _e_29172 & _e_29173;
    assign _e_29170 = _e_29171;
    (* src = "src/sm.spade:577,13" *)
    
    \core::ops::impl#81::wrapping_sub[2248]  \wrapping_sub_8 (.self_i(\pace ), .rhs_i(_e_6091), .output__(_e_6089));
    assign _e_6084 = _e_29170 ? _e_6089 : \pace ;
    assign _e_6080 = \edge  ? \half_period  : _e_6084;
    assign _e_6072 = _e_6073 ? \period_nudged  : _e_6080;
    assign _e_6067 = _e_6068 ? _e_6071 : _e_6072;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pace  <= _e_6066;
        end
        else begin
            \pace  <= _e_6067;
        end
    end
    assign _e_29182 = {\complete };
    assign _e_29183 = {\popped };
    assign _e_29181 = _e_29182 & _e_29183;
    assign _e_6101 = _e_29181;
    assign _e_6109 = {1'd0, 32'bX};
    assign _e_6104 = \complete  ? \rx_word  : _e_6109;
    assign _e_29191 = \i [74:58];
    assign __n4 = _e_29191[15:0];
    assign _e_29195 = _e_29191[16] == 1'd1;
    assign _e_29197 = _e_29195 && _e_29196;
    assign _e_29198 = _e_29191[16] == 1'd0;
    always_comb begin
        priority casez ({_e_29197, _e_29198})
            2'b1?: _e_6114 = _e_29192;
            2'b01: _e_6114 = _e_29194;
            2'b?: _e_6114 = 1'dx;
        endcase
    end
    assign _e_29206 = {\complete };
    assign _e_29207 = {_e_6114};
    assign _e_29205 = _e_29206 & _e_29207;
    assign _e_29204 = _e_29205;
    assign _e_6122 = __n1 == _e_6124;
    assign _e_29218 = {_e_6122};
    assign _e_29219 = {\in_stall };
    assign _e_29217 = _e_29218 & _e_29219;
    assign _e_29216 = _e_29217;
    assign _e_29226 = __n1 == _e_6131;
    assign _e_29230 = {\is_pull };
    assign _e_29229 = ~_e_29230;
    assign _e_29228 = _e_29229;
    assign _e_29238 = {_e_29226};
    assign _e_29239 = {_e_29228};
    assign _e_29237 = _e_29238 & _e_29239;
    assign _e_29236 = _e_29237;
    assign _e_29248 = {_e_29236};
    assign _e_29249 = {\push_go };
    assign _e_29247 = _e_29248 & _e_29249;
    assign _e_29246 = _e_29247;
    assign _e_6135 = \i [0];
    assign _e_29258 = {_e_29246};
    assign _e_29259 = {_e_6135};
    assign _e_29257 = _e_29258 & _e_29259;
    assign _e_6126 = _e_29257;
    assign _e_29268 = {_e_29216};
    assign _e_29269 = {_e_6126};
    assign _e_29267 = _e_29268 | _e_29269;
    assign _e_6120 = _e_29267;
    assign _e_29278 = {\issue };
    assign _e_29279 = {_e_6120};
    assign _e_29277 = _e_29278 & _e_29279;
    assign _e_6118 = _e_29277;
    assign _e_29286 = __n1 == _e_6143;
    assign _e_29290 = {_e_29286};
    assign _e_29291 = {\out_stall };
    assign _e_29289 = _e_29290 & _e_29291;
    assign _e_29288 = _e_29289;
    assign _e_6149 = __n1 == _e_6151;
    assign _e_29302 = {_e_6149};
    assign _e_29303 = {\is_pull };
    assign _e_29301 = _e_29302 & _e_29303;
    assign _e_6148 = _e_29301;
    assign _e_29312 = {_e_6148};
    assign _e_29313 = {\pull_go };
    assign _e_29311 = _e_29312 & _e_29313;
    assign _e_29310 = _e_29311;
    assign _e_29322 = {_e_29310};
    assign _e_29323 = {\bit5 };
    assign _e_29321 = _e_29322 & _e_29323;
    assign _e_29320 = _e_29321;
    assign _e_6155 = \i [1];
    assign _e_29332 = {_e_29320};
    assign _e_29333 = {_e_6155};
    assign _e_29331 = _e_29332 & _e_29333;
    assign _e_6145 = _e_29331;
    assign _e_29342 = {_e_29288};
    assign _e_29343 = {_e_6145};
    assign _e_29341 = _e_29342 | _e_29343;
    assign _e_29340 = _e_29341;
    assign _e_29352 = {\issue };
    assign _e_29353 = {_e_29340};
    assign _e_29351 = _e_29352 & _e_29353;
    assign _e_6137 = _e_29351;
    assign _e_6094 = {\pc , \fetch_addr , \out_mask , \out_val , \dir_mask , \dir_val , _e_6101, _e_6104, \irq_set , \irq_clr , _e_29204, \stuff_err , _e_6118, _e_6137};
    assign __n5 = __n1;
    assign __n6 = __n1;
    assign __n7 = __n1;
    assign __n8 = __n1;
    assign __n9 = __n1;
    assign \op  = __n1;
    assign __n10 = \hi3 ;
    assign \dst  = \hi3 ;
    assign __n11 = \hi3 ;
    assign __n12 = \hi3 ;
    assign \bit7  = \is_pull ;
    assign __n13 = \wait_src ;
    assign \mov_src_sel  = __n2;
    assign __n14 = \mov_op ;
    assign output__ = _e_6094;
endmodule


module \std::array::impl#0::concat[2297]  (
        input self_i,
        input other_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2297] )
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


module \std::array::impl#0::concat[2289]  (
        input[1:0] self_i,
        input[1:0] other_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2289] )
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


module \std::array::impl#0::concat[2279]  (
        input[3:0] self_i,
        input[3:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2279] )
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


module \std::array::impl#0::concat[2263]  (
        input[7:0] self_i,
        input[7:0] other_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2263] )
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


module \std::array::impl#0::concat[2260]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2260] )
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


module \std::array::impl#0::split_at[2295]  (
        input[1:0] self_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2295] )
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


module \std::array::impl#0::split_at[2309]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2309] )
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


module \std::array::impl#0::split_at[2315]  (
        input[9:0] self_i,
        output[9:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2315] )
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


module \std::array::impl#0::split_at[2287]  (
        input[3:0] self_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2287] )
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


module \std::array::impl#0::split_at[2300]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2300] )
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


module \std::array::impl#0::split_at[2307]  (
        input[19:0] self_i,
        output[19:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2307] )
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


module \std::array::impl#0::split_at[2277]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2277] )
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


module \std::array::impl#0::split_at[2285]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2285] )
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


module \std::array::impl#0::split_at[2298]  (
        input[39:0] self_i,
        output[39:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2298] )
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


module \std::array::impl#0::split_at[2261]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2261] )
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


module \std::array::impl#0::split_at[2271]  (
        input[63:0] self_i,
        output[63:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2271] )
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


module \std::array::impl#0::split_at[2283]  (
        input[79:0] self_i,
        output[79:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2283] )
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


module \std::array::impl#0::split_at[2259]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2259] )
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


module \std::array::impl#0::split_at[2269]  (
        input[159:0] self_i,
        output[159:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2269] )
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


module \std::conv::impl#9::as_uint[2207]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2207] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_860;
    assign _e_860 = \self ;
    assign output__ = _e_860;
endmodule


module \std::conv::impl#9::as_uint[2200]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2200] )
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


module \std::conv::impl#14::as_bits[2210]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2210] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_915;
    assign _e_915 = \self ;
    assign output__ = _e_915;
endmodule


module \std::conv::impl#14::as_bits[2208]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2208] )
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


module \std::num::impl#32::concat[2189]  (
        input[2:0] self_i,
        input[3:0] other_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2189] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[3:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[6:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2224]  (
        input[2:0] self_i,
        input[4:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2224] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[4:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2190]  (
        input self_i,
        input[6:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2190] )
    logic \self ;
    assign \self  = self_i;
    logic[6:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2186]  (
        input[4:0] self_i,
        input[7:0] other_i,
        output[12:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2186] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[7:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[12:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2202]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2202] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[31:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::option::impl#40::unwrap_or[2225]  (
        input[7:0] self_i,
        input[6:0] default_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2225] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[6:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[6:0] \val ;
    logic _e_6770;
    localparam[0:0] _e_6771 = 1;
    logic _e_6772;
    logic _e_6774;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[6:0] _e_1567;
    assign \val  = \self [6:0];
    assign _e_6770 = \self [7] == 1'd1;
    assign _e_6772 = _e_6770 && _e_6771;
    assign _e_6774 = \self [7] == 1'd0;
    always_comb begin
        priority casez ({_e_6772, _e_6774})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 7'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#40::unwrap_or[2266]  (
        input[32:0] self_i,
        input[31:0] default_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2266] )
    logic[32:0] \self ;
    assign \self  = self_i;
    logic[31:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[31:0] \val ;
    logic _e_6808;
    localparam[0:0] _e_6809 = 1;
    logic _e_6810;
    logic _e_6812;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[31:0] _e_1567;
    assign \val  = \self [31:0];
    assign _e_6808 = \self [32] == 1'd1;
    assign _e_6810 = _e_6808 && _e_6809;
    assign _e_6812 = \self [32] == 1'd0;
    always_comb begin
        priority casez ({_e_6810, _e_6812})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 32'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#42::eq[2223]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output output__
    );
    `COCOTB_CODE( std::option::impl#42::eq[2223] )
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
    logic _e_6739;
    localparam[0:0] _e_6740 = 1;
    logic _e_6741;
    logic _e_6743;
    localparam[0:0] _e_6744 = 1;
    logic _e_6745;
    logic _e_6746;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_1726;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1730;
    (* src = "<compiler dir>/stdlib/option.spade:261,14" *)
    logic[6:0] \_ ;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1731;
    logic _e_6749;
    localparam[0:0] _e_6750 = 1;
    logic _e_6751;
    logic _e_6753;
    logic _e_6754;
    localparam[0:0] _e_1733 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1734;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1736;
    (* src = "<compiler dir>/stdlib/option.spade:262,20" *)
    logic[6:0] __n1;
    logic _e_6757;
    logic _e_6759;
    localparam[0:0] _e_6760 = 1;
    logic _e_6761;
    logic _e_6762;
    localparam[0:0] _e_1738 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1739;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1740;
    logic _e_6765;
    logic _e_6767;
    logic _e_6768;
    localparam[0:0] _e_1742 = 1;
    (* src = "<compiler dir>/stdlib/option.spade:259,9" *)
    logic _e_1717;
    assign _e_1737 = {\self , \rhs };
    assign _e_1722 = _e_1737[15:8];
    assign \lhs  = _e_1722[6:0];
    assign _e_1724 = _e_1737[7:0];
    assign rhs_n1 = _e_1724[6:0];
    assign _e_6739 = _e_1722[7] == 1'd1;
    assign _e_6741 = _e_6739 && _e_6740;
    assign _e_6743 = _e_1724[7] == 1'd1;
    assign _e_6745 = _e_6743 && _e_6744;
    assign _e_6746 = _e_6741 && _e_6745;
    assign _e_1726 = \lhs  == rhs_n1;
    assign _e_1730 = _e_1737[15:8];
    assign \_  = _e_1730[6:0];
    assign _e_1731 = _e_1737[7:0];
    assign _e_6749 = _e_1730[7] == 1'd1;
    assign _e_6751 = _e_6749 && _e_6750;
    assign _e_6753 = _e_1731[7] == 1'd0;
    assign _e_6754 = _e_6751 && _e_6753;
    assign _e_1734 = _e_1737[15:8];
    assign _e_1736 = _e_1737[7:0];
    assign __n1 = _e_1736[6:0];
    assign _e_6757 = _e_1734[7] == 1'd0;
    assign _e_6759 = _e_1736[7] == 1'd1;
    assign _e_6761 = _e_6759 && _e_6760;
    assign _e_6762 = _e_6757 && _e_6761;
    assign _e_1739 = _e_1737[15:8];
    assign _e_1740 = _e_1737[7:0];
    assign _e_6765 = _e_1739[7] == 1'd0;
    assign _e_6767 = _e_1740[7] == 1'd0;
    assign _e_6768 = _e_6765 && _e_6767;
    always_comb begin
        priority casez ({_e_6746, _e_6754, _e_6762, _e_6768})
            4'b1???: _e_1717 = _e_1726;
            4'b01??: _e_1717 = _e_1733;
            4'b001?: _e_1717 = _e_1738;
            4'b0001: _e_1717 = _e_1742;
            4'b?: _e_1717 = 1'dx;
        endcase
    end
    assign output__ = _e_1717;
endmodule


module \ferisc::bits::impl#44::call[2321]  (
        input[4:0] self_i,
        input[4:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#44::call[2321] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[4:0] \args ;
    assign \args  = args_i;
    (* src = "<str>:1,1" *)
    logic[4:0] \i ;
    (* src = "src/bits.spade:14,21" *)
    logic[4:0] \field ;
    localparam[4:0] _e_2166 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2164;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_2167;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29368;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29369;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29367;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29366;
    assign \i  = \args [4:0];
    assign \field  = \self [4:0];
    assign _e_2164 = \field  == _e_2166;
    assign _e_2167 = \i  < \field ;
    assign _e_29368 = {_e_2164};
    assign _e_29369 = {_e_2167};
    assign _e_29367 = _e_29368 | _e_29369;
    assign _e_29366 = _e_29367;
    assign output__ = _e_29366;
endmodule


module \ferisc::bits::impl#45::call[2317]  (
        input[8:0] self_i,
        input[3:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#45::call[2317] )
    logic[8:0] \self ;
    assign \self  = self_i;
    logic[3:0] \args ;
    assign \args  = args_i;
    (* src = "<str>:1,1" *)
    logic[3:0] \i ;
    (* src = "src/bits.spade:71,19" *)
    logic[3:0] \base ;
    (* src = "src/bits.spade:71,34" *)
    logic[4:0] \count ;
    (* src = "src/bits.spade:73,34" *)
    logic[3:0] _e_2392;
    logic[4:0] _e_2391;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_2390;
    assign \i  = \args [3:0];
    assign \base  = \self [8:5];
    assign \count  = \self [4:0];
    (* src = "src/bits.spade:73,34" *)
    
    \core::ops::impl#81::wrapping_sub[2264]  \wrapping_sub_0 (.self_i(\i ), .rhs_i(\base ), .output__(_e_2392));
    assign _e_2391 = {1'b0, _e_2392};
    assign _e_2390 = _e_2391 < \count ;
    assign output__ = _e_2390;
endmodule


module \core::ops::impl#79::wrapping_add[2265]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2265] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[4:0] _e_6297;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[3:0] _e_6302;
    logic[3:0] _e_6301;
    assign _e_6297 = \self  + \rhs ;
    assign \bits  = _e_6297;
    assign _e_6302 = \bits [3-:4];
    assign _e_6301 = _e_6302;
    assign output__ = _e_6301;
endmodule


module \core::ops::impl#79::wrapping_add[2197]  (
        input[6:0] self_i,
        input[6:0] rhs_i,
        output[6:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2197] )
    logic[6:0] \self ;
    assign \self  = self_i;
    logic[6:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[7:0] _e_6297;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[6:0] _e_6302;
    logic[6:0] _e_6301;
    assign _e_6297 = \self  + \rhs ;
    assign \bits  = _e_6297;
    assign _e_6302 = \bits [6-:7];
    assign _e_6301 = _e_6302;
    assign output__ = _e_6301;
endmodule


module \core::ops::impl#79::wrapping_add[2249]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output[7:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2249] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[8:0] _e_6297;
    logic[8:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[7:0] _e_6302;
    logic[7:0] _e_6301;
    assign _e_6297 = \self  + \rhs ;
    assign \bits  = _e_6297;
    assign _e_6302 = \bits [7-:8];
    assign _e_6301 = _e_6302;
    assign output__ = _e_6301;
endmodule


module \core::ops::impl#81::wrapping_sub[2243]  (
        input[2:0] self_i,
        input[2:0] rhs_i,
        output[2:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2243] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[2:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[3:0] _e_6319;
    logic[3:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[2:0] _e_6324;
    logic[2:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [2-:3];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule


module \core::ops::impl#81::wrapping_sub[2264]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2264] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[4:0] _e_6319;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[3:0] _e_6324;
    logic[3:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [3-:4];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule


module \core::ops::impl#81::wrapping_sub[2248]  (
        input[4:0] self_i,
        input[4:0] rhs_i,
        output[4:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2248] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[4:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[5:0] _e_6319;
    logic[5:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[4:0] _e_6324;
    logic[4:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [4-:5];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule


module \core::ops::impl#81::wrapping_sub[2247]  (
        input[5:0] self_i,
        input[5:0] rhs_i,
        output[5:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2247] )
    logic[5:0] \self ;
    assign \self  = self_i;
    logic[5:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[6:0] _e_6319;
    logic[6:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[5:0] _e_6324;
    logic[5:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [5-:6];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule


module \core::ops::impl#81::wrapping_sub[2240]  (
        input[16:0] self_i,
        input[16:0] rhs_i,
        output[16:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2240] )
    logic[16:0] \self ;
    assign \self  = self_i;
    logic[16:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[17:0] _e_6319;
    logic[17:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[16:0] _e_6324;
    logic[16:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [16-:17];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule


module \core::ops::impl#81::wrapping_sub[2250]  (
        input[31:0] self_i,
        input[31:0] rhs_i,
        output[31:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2250] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[32:0] _e_6319;
    logic[32:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[31:0] _e_6324;
    logic[31:0] _e_6323;
    assign _e_6319 = \self  - \rhs ;
    assign \bits  = _e_6319;
    assign _e_6324 = \bits [31-:32];
    assign _e_6323 = _e_6324;
    assign output__ = _e_6323;
endmodule

`default_nettype none