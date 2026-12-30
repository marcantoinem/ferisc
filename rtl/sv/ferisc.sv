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


module \std::cdc::sync2[2192]  (
        input clk_i,
        input input_i,
        output output__
    );
    `COCOTB_CODE( std::cdc::sync2[2192] )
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
    
    \std::cdc::sync2[2192]  \sync2_0 (.clk_i(\clk ), .input_i(\input ), .output__(_e_542));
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
    logic _e_8836;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8835;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1068;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8844;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8845;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8843;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1066;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8836 = {\old_value };
    assign _e_8835 = ~_e_8836;
    assign _e_1068 = _e_8835;
    assign _e_8844 = {\value };
    assign _e_8845 = {_e_1068};
    assign _e_8843 = _e_8844 & _e_8845;
    assign _e_1066 = _e_8843;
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
    logic _e_8854;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8853;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_1075;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8862;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8863;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8861;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8860;
    always @(posedge \clk ) begin
        \old_value  <= \value ;
    end
    assign _e_8854 = {\value };
    assign _e_8853 = ~_e_8854;
    assign _e_1075 = _e_8853;
    assign _e_8862 = {_e_1075};
    assign _e_8863 = {\old_value };
    assign _e_8861 = _e_8862 & _e_8863;
    assign _e_8860 = _e_8861;
    assign output__ = _e_8860;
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
    logic _e_8872;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8871;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8870;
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
    logic[7:0] _e_8881;
    logic[7:0] _e_1784;
    localparam[7:0] _e_1787 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sck ;
    localparam[7:0] _e_1792 = 2;
    logic[7:0] lhs_n1;
    logic[7:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_8891;
    logic[7:0] _e_8890;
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
    assign _e_8872 = {\rst_n };
    assign _e_8871 = ~_e_8872;
    assign _e_8870 = _e_8871;
    initial begin
        \rst  = 'b1;
    end
    always @(posedge \clk ) begin
        \rst  <= _e_8870;
    end
    assign _e_1770 = \ui_in  >> _e_1772;
    assign \general_in  = _e_1770[4:0];
    (* src = "src/main.spade:29,39" *)
    
    \std::num::impl#32::concat[2193]  \concat_0 (.self_i(\general_in ), .other_i(\uio_in ), .output__(_e_1777));
    assign _e_1776 = {3'b0, _e_1777};
    always @(posedge \clk ) begin
        \in_meta  <= _e_1776;
    end
    always @(posedge \clk ) begin
        \in_vec  <= \in_meta ;
    end
    assign \lhs  = \ui_in ;
    assign \rhs  = _e_1786;
    assign _e_8881 = \lhs  & \rhs ;
    assign _e_1784 = _e_8881;
    assign \sck  = _e_1784 == _e_1787;
    assign lhs_n1 = \ui_in ;
    assign rhs_n1 = _e_1792;
    assign _e_8891 = lhs_n1 & rhs_n1;
    assign _e_8890 = _e_8891;
    assign \csn  = _e_8890 == _e_1793;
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
    
    \std::num::impl#32::concat[2196]  \concat_1 (.self_i(\lanes_out ), .other_i(\gpio_lo ), .output__(_e_1827));
    assign \uo_low  = _e_1824 ? _e_1827 : \gpio_hi ;
    assign _e_1834 = \pads [4:1];
    assign \miso  = _e_1834[0:0];
    (* src = "src/main.spade:44,18" *)
    
    \std::num::impl#32::concat[2197]  \concat_2 (.self_i(\miso ), .other_i(\uo_low ), .output__(_e_1838));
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
    logic _e_8900;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8904;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8905;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8903;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_1852;
    assign _e_1853 = \addr  >= _e_1855;
    assign _e_8900 = \addr  < _e_1858;
    assign _e_8904 = {_e_1853};
    assign _e_8905 = {_e_8900};
    assign _e_8903 = _e_8904 & _e_8905;
    assign _e_1852 = _e_8903;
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
    logic[3:0] _e_8916;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8917_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8915;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] _e_8915_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[3:0] \dout_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8922;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8923_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8921;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8921_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \cmd_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8928;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8929_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8927;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8927_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \wr_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8934;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8935_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8933;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic _e_8933_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic \take_t_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8940;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8941_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8939;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] _e_8939_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[7:0] \cmd_w_mut ;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8946;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8947_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8945;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_8945_mut;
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
    logic _e_8954;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_8955;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_8953;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_8952;
    (* src = "src/host.spade:102,40" *)
    logic[6:0] _e_1956;
    (* src = "src/host.spade:102,9" *)
    logic[6:0] _e_1952;
    (* src = "src/host.spade:101,14" *)
    reg[6:0] \addr ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8964;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8963;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8962;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_8972;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_8973;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_8971;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \read_first ;
    localparam[0:0] _e_1972 = 0;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_8982;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_8983;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_8981;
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
    
    assign _e_8916 = _e_8917_mut;
    assign _e_8915 = {_e_8916};
    assign {_e_8917_mut} = _e_8915_mut;
    assign _e_8915_mut[3:0] = \dout_mut ;
    
    assign _e_8922 = _e_8923_mut;
    assign _e_8921 = {_e_8922};
    assign {_e_8923_mut} = _e_8921_mut;
    assign _e_8921_mut = \cmd_t_mut ;
    
    assign _e_8928 = _e_8929_mut;
    assign _e_8927 = {_e_8928};
    assign {_e_8929_mut} = _e_8927_mut;
    assign _e_8927_mut = \wr_t_mut ;
    
    assign _e_8934 = _e_8935_mut;
    assign _e_8933 = {_e_8934};
    assign {_e_8935_mut} = _e_8933_mut;
    assign _e_8933_mut = \take_t_mut ;
    
    assign _e_8940 = _e_8941_mut;
    assign _e_8939 = {_e_8940};
    assign {_e_8941_mut} = _e_8939_mut;
    assign _e_8939_mut[7:0] = \cmd_w_mut ;
    
    assign _e_8946 = _e_8947_mut;
    assign _e_8945 = {_e_8946};
    assign {_e_8947_mut} = _e_8945_mut;
    assign _e_8945_mut[31:0] = \wr_data_w_mut ;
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
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_0 (.self_i(\addr ), .rhs_i(_e_1946), .output__(_e_1944));
    assign \next_addr  = _e_1939 ? \addr  : _e_1944;
    assign _e_8954 = {\written };
    assign _e_8955 = {\taken };
    assign _e_8953 = _e_8954 | _e_8955;
    assign _e_8952 = _e_8953;
    assign _e_1956 = _e_8952 ? \next_addr  : \addr ;
    assign _e_1952 = \commanded  ? \cmd_addr  : _e_1956;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \addr  <= _e_1951;
        end
        else begin
            \addr  <= _e_1952;
        end
    end
    assign _e_8964 = {\cmd_write };
    assign _e_8963 = ~_e_8964;
    assign _e_8962 = _e_8963;
    assign _e_8972 = {\commanded };
    assign _e_8973 = {_e_8962};
    assign _e_8971 = _e_8972 & _e_8973;
    assign \read_first  = _e_8971;
    assign _e_8982 = {\read_first };
    assign _e_8983 = {\taken };
    assign _e_8981 = _e_8982 | _e_8983;
    assign _e_1973 = _e_8981;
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


module \ferisc::fifo::fifo_held[2265]  (
        input clk_i,
        input rst_i,
        input[3:0] depth_i,
        input flush_i,
        input[32:0] push_i,
        input pop_i,
        output[33:0] output__
    );
    `COCOTB_CODE( ferisc::fifo::fifo_held[2265] )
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
    logic _e_6886;
    localparam[0:0] _e_6887 = 1;
    logic _e_6888;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_8996;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_8995;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2036;
    logic _e_6890;
    localparam[0:0] _e_2039 = 0;
    (* src = "src/fifo.spade:34,19" *)
    logic \do_push ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_9004;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_9003;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2043;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_9012;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_9013;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_9011;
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
    logic _e_9022;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_9021;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_9020;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_9030;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_9031;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_9029;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_2067;
    localparam[3:0] _e_2075 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_9041;
    logic[3:0] _e_2073;
    localparam[3:0] _e_2076 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_9046;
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
    
    \core::ops::impl#81::wrapping_sub[2273]  \wrapping_sub_0 (.self_i(\wr_ptr ), .rhs_i(\rd_ptr ), .output__(\count ));
    assign \empty  = \count  == _e_2026;
    assign \full  = \count  == \depth ;
    assign \_  = \push [31:0];
    assign _e_6886 = \push [32] == 1'd1;
    assign _e_6888 = _e_6886 && _e_6887;
    assign _e_8996 = {\full };
    assign _e_8995 = ~_e_8996;
    assign _e_2036 = _e_8995;
    assign _e_6890 = \push [32] == 1'd0;
    always_comb begin
        priority casez ({_e_6888, _e_6890})
            2'b1?: \do_push  = _e_2036;
            2'b01: \do_push  = _e_2039;
            2'b?: \do_push  = 1'dx;
        endcase
    end
    assign _e_9004 = {\empty };
    assign _e_9003 = ~_e_9004;
    assign _e_2043 = _e_9003;
    assign _e_9012 = {\pop };
    assign _e_9013 = {_e_2043};
    assign _e_9011 = _e_9012 & _e_9013;
    assign \do_pop  = _e_9011;
    assign \wr_addr  = \wr_ptr [2:0];
    assign \rd_addr  = \rd_ptr [2:0];
    (* src = "src/fifo.spade:45,54" *)
    
    \core::ops::impl#79::wrapping_add[2274]  \wrapping_add_0 (.self_i(\wr_ptr ), .rhs_i(_e_2061), .output__(_e_2059));
    assign _e_2056 = \do_push  ? _e_2059 : \wr_ptr ;
    assign \wr_next  = \flush  ? _e_2055 : _e_2056;
    assign _e_9022 = {\flush };
    assign _e_9021 = ~_e_9022;
    assign _e_9020 = _e_9021;
    assign _e_9030 = {\do_push };
    assign _e_9031 = {_e_9020};
    assign _e_9029 = _e_9030 & _e_9031;
    assign _e_2067 = _e_9029;
    assign \lhs  = \wr_next ;
    assign \rhs  = _e_2075;
    assign _e_9041 = \lhs  & \rhs ;
    assign _e_2073 = _e_9041;
    assign _e_9046 = _e_2073 == _e_2076;
    (* src = "src/fifo.spade:47,66" *)
    
    \std::option::impl#40::unwrap_or[2275]  \unwrap_or_0 (.self_i(\push ), .default_i(_e_2079), .output__(_e_2077));
    (* src = "src/fifo.spade:46,30" *)
    
    \ferisc::ram::latch_ram[2276]  \latch_ram_0 (.clk_i(\clk ), .we_i(_e_2067), .addr_i(\wr_addr ), .odd_next_i(_e_9046), .data_i(_e_2077), .output__(\mem ));
    (* src = "src/fifo.spade:50,16" *)
    
    \ferisc::ram::read_port[2277]  \read_port_0 (.words_i(\mem ), .addr_i(\rd_addr ), .output__(\head ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \wr_ptr  <= _e_2088;
        end
        else begin
            \wr_ptr  <= \wr_next ;
        end
    end
    (* src = "src/fifo.spade:54,43" *)
    
    \core::ops::impl#79::wrapping_add[2274]  \wrapping_add_1 (.self_i(\rd_ptr ), .rhs_i(_e_2103), .output__(_e_2101));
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
    logic[159:0] _e_9056;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[79:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[79:0] _e_9109;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_9181;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_9275;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9391;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9524;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9523;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9522;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9668;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9667;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9666;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_9801;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_9934;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_9933;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_9932;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10078;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10077;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10076;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_10196;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10311;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10445;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10444;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10443;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10589;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10588;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10587;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_10721;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10855;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10854;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10853;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_10999;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_10998;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_10997;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_11104;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_11198;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11312;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11446;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11445;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11444;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11590;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11589;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11588;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_11722;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_11856;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11855;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11854;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12000;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_11999;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_11998;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_12118;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12234;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12367;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12366;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12365;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12511;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12510;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12509;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_12643;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12777;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12776;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12775;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_12921;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_12920;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_12919;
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
    logic[79:0] _e_13012;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[39:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_13084;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_13178;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13293;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n19;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13427;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13426;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13425;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13571;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13570;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13569;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_13704;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n20;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n20;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13837;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13836;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13835;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_13981;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_13980;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_13979;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_14100;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14214;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n22;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14348;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14347;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14346;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14492;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14491;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14490;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_14625;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n23;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n23;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14758;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14757;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14756;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_14902;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_14901;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_14900;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n45;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[39:0] _e_15006;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] l_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[19:0] r_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_15100;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n25;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15215;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n26;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n26;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15349;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15348;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15347;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n46;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15493;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15492;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15491;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n47;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n48;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_15625;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n27;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n27;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15759;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15758;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15757;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n49;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_15903;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_15902;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_15901;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n50;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n51;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n52;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[19:0] _e_16021;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] l_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[9:0] r_n28;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16137;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n29;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n29;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16270;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16269;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16268;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n53;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16414;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16413;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16412;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n54;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n55;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[9:0] _e_16547;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] l_n30;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[4:0] r_n30;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16680;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16679;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16678;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n56;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[4:0] _e_16824;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[4:0] _e_16823;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_16822;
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
    
    \std::array::impl#0::split_at[2278]  \split_at_0 (.self_i(_e_2128), .output__(_e_9056));
    assign \l  = _e_9056[159:80];
    assign \r  = _e_9056[79:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2292]  \split_at_1 (.self_i(\l ), .output__(_e_9109));
    assign l_n1 = _e_9109[79:40];
    assign r_n1 = _e_9109[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_2 (.self_i(l_n1), .output__(_e_9181));
    assign l_n2 = _e_9181[39:20];
    assign r_n2 = _e_9181[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_3 (.self_i(l_n2), .output__(_e_9275));
    assign l_n3 = _e_9275[19:10];
    assign r_n3 = _e_9275[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_4 (.self_i(l_n3), .output__(_e_9391));
    assign l_n4 = _e_9391[9:5];
    assign r_n4 = _e_9391[4:0];
    assign _e_9524 = l_n4;
    assign _e_9523 = {_e_9524};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_0 (.self_i(_e_2161), .args_i(_e_9523), .output__(_e_9522));
    assign \result  = {_e_9522};
    assign _e_9668 = r_n4;
    assign _e_9667 = {_e_9668};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_1 (.self_i(_e_2161), .args_i(_e_9667), .output__(_e_9666));
    assign result_n1 = {_e_9666};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_5 (.self_i(r_n3), .output__(_e_9801));
    assign l_n5 = _e_9801[9:5];
    assign r_n5 = _e_9801[4:0];
    assign _e_9934 = l_n5;
    assign _e_9933 = {_e_9934};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_2 (.self_i(_e_2161), .args_i(_e_9933), .output__(_e_9932));
    assign result_n3 = {_e_9932};
    assign _e_10078 = r_n5;
    assign _e_10077 = {_e_10078};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_3 (.self_i(_e_2161), .args_i(_e_10077), .output__(_e_10076));
    assign result_n4 = {_e_10076};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_6 (.self_i(r_n2), .output__(_e_10196));
    assign l_n6 = _e_10196[19:10];
    assign r_n6 = _e_10196[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_7 (.self_i(l_n6), .output__(_e_10311));
    assign l_n7 = _e_10311[9:5];
    assign r_n7 = _e_10311[4:0];
    assign _e_10445 = l_n7;
    assign _e_10444 = {_e_10445};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_4 (.self_i(_e_2161), .args_i(_e_10444), .output__(_e_10443));
    assign result_n7 = {_e_10443};
    assign _e_10589 = r_n7;
    assign _e_10588 = {_e_10589};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_5 (.self_i(_e_2161), .args_i(_e_10588), .output__(_e_10587));
    assign result_n8 = {_e_10587};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_8 (.self_i(r_n6), .output__(_e_10721));
    assign l_n8 = _e_10721[9:5];
    assign r_n8 = _e_10721[4:0];
    assign _e_10855 = l_n8;
    assign _e_10854 = {_e_10855};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_6 (.self_i(_e_2161), .args_i(_e_10854), .output__(_e_10853));
    assign result_n10 = {_e_10853};
    assign _e_10999 = r_n8;
    assign _e_10998 = {_e_10999};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_7 (.self_i(_e_2161), .args_i(_e_10998), .output__(_e_10997));
    assign result_n11 = {_e_10997};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_9 (.self_i(r_n1), .output__(_e_11104));
    assign l_n9 = _e_11104[39:20];
    assign r_n9 = _e_11104[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_10 (.self_i(l_n9), .output__(_e_11198));
    assign l_n10 = _e_11198[19:10];
    assign r_n10 = _e_11198[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_11 (.self_i(l_n10), .output__(_e_11312));
    assign l_n11 = _e_11312[9:5];
    assign r_n11 = _e_11312[4:0];
    assign _e_11446 = l_n11;
    assign _e_11445 = {_e_11446};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_8 (.self_i(_e_2161), .args_i(_e_11445), .output__(_e_11444));
    assign result_n15 = {_e_11444};
    assign _e_11590 = r_n11;
    assign _e_11589 = {_e_11590};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_9 (.self_i(_e_2161), .args_i(_e_11589), .output__(_e_11588));
    assign result_n16 = {_e_11588};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_12 (.self_i(r_n10), .output__(_e_11722));
    assign l_n12 = _e_11722[9:5];
    assign r_n12 = _e_11722[4:0];
    assign _e_11856 = l_n12;
    assign _e_11855 = {_e_11856};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_10 (.self_i(_e_2161), .args_i(_e_11855), .output__(_e_11854));
    assign result_n18 = {_e_11854};
    assign _e_12000 = r_n12;
    assign _e_11999 = {_e_12000};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_11 (.self_i(_e_2161), .args_i(_e_11999), .output__(_e_11998));
    assign result_n19 = {_e_11998};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_13 (.self_i(r_n9), .output__(_e_12118));
    assign l_n13 = _e_12118[19:10];
    assign r_n13 = _e_12118[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_14 (.self_i(l_n13), .output__(_e_12234));
    assign l_n14 = _e_12234[9:5];
    assign r_n14 = _e_12234[4:0];
    assign _e_12367 = l_n14;
    assign _e_12366 = {_e_12367};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_12 (.self_i(_e_2161), .args_i(_e_12366), .output__(_e_12365));
    assign result_n22 = {_e_12365};
    assign _e_12511 = r_n14;
    assign _e_12510 = {_e_12511};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_13 (.self_i(_e_2161), .args_i(_e_12510), .output__(_e_12509));
    assign result_n23 = {_e_12509};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_15 (.self_i(r_n13), .output__(_e_12643));
    assign l_n15 = _e_12643[9:5];
    assign r_n15 = _e_12643[4:0];
    assign _e_12777 = l_n15;
    assign _e_12776 = {_e_12777};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_14 (.self_i(_e_2161), .args_i(_e_12776), .output__(_e_12775));
    assign result_n25 = {_e_12775};
    assign _e_12921 = r_n15;
    assign _e_12920 = {_e_12921};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_15 (.self_i(_e_2161), .args_i(_e_12920), .output__(_e_12919));
    assign result_n26 = {_e_12919};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2292]  \split_at_16 (.self_i(\r ), .output__(_e_13012));
    assign l_n16 = _e_13012[79:40];
    assign r_n16 = _e_13012[39:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_17 (.self_i(l_n16), .output__(_e_13084));
    assign l_n17 = _e_13084[39:20];
    assign r_n17 = _e_13084[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_18 (.self_i(l_n17), .output__(_e_13178));
    assign l_n18 = _e_13178[19:10];
    assign r_n18 = _e_13178[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_19 (.self_i(l_n18), .output__(_e_13293));
    assign l_n19 = _e_13293[9:5];
    assign r_n19 = _e_13293[4:0];
    assign _e_13427 = l_n19;
    assign _e_13426 = {_e_13427};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_16 (.self_i(_e_2161), .args_i(_e_13426), .output__(_e_13425));
    assign result_n31 = {_e_13425};
    assign _e_13571 = r_n19;
    assign _e_13570 = {_e_13571};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_17 (.self_i(_e_2161), .args_i(_e_13570), .output__(_e_13569));
    assign result_n32 = {_e_13569};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_15 (.self_i(result_n31), .other_i(result_n32), .output__(result_n33));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_20 (.self_i(r_n18), .output__(_e_13704));
    assign l_n20 = _e_13704[9:5];
    assign r_n20 = _e_13704[4:0];
    assign _e_13837 = l_n20;
    assign _e_13836 = {_e_13837};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_18 (.self_i(_e_2161), .args_i(_e_13836), .output__(_e_13835));
    assign result_n34 = {_e_13835};
    assign _e_13981 = r_n20;
    assign _e_13980 = {_e_13981};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_19 (.self_i(_e_2161), .args_i(_e_13980), .output__(_e_13979));
    assign result_n35 = {_e_13979};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_16 (.self_i(result_n34), .other_i(result_n35), .output__(result_n36));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_17 (.self_i(result_n33), .other_i(result_n36), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_21 (.self_i(r_n17), .output__(_e_14100));
    assign l_n21 = _e_14100[19:10];
    assign r_n21 = _e_14100[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_22 (.self_i(l_n21), .output__(_e_14214));
    assign l_n22 = _e_14214[9:5];
    assign r_n22 = _e_14214[4:0];
    assign _e_14348 = l_n22;
    assign _e_14347 = {_e_14348};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_20 (.self_i(_e_2161), .args_i(_e_14347), .output__(_e_14346));
    assign result_n38 = {_e_14346};
    assign _e_14492 = r_n22;
    assign _e_14491 = {_e_14492};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_21 (.self_i(_e_2161), .args_i(_e_14491), .output__(_e_14490));
    assign result_n39 = {_e_14490};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_18 (.self_i(result_n38), .other_i(result_n39), .output__(result_n40));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_23 (.self_i(r_n21), .output__(_e_14625));
    assign l_n23 = _e_14625[9:5];
    assign r_n23 = _e_14625[4:0];
    assign _e_14758 = l_n23;
    assign _e_14757 = {_e_14758};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_22 (.self_i(_e_2161), .args_i(_e_14757), .output__(_e_14756));
    assign result_n41 = {_e_14756};
    assign _e_14902 = r_n23;
    assign _e_14901 = {_e_14902};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_23 (.self_i(_e_2161), .args_i(_e_14901), .output__(_e_14900));
    assign result_n42 = {_e_14900};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_19 (.self_i(result_n41), .other_i(result_n42), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_20 (.self_i(result_n40), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_21 (.self_i(result_n37), .other_i(result_n44), .output__(result_n45));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2307]  \split_at_24 (.self_i(r_n16), .output__(_e_15006));
    assign l_n24 = _e_15006[39:20];
    assign r_n24 = _e_15006[19:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_25 (.self_i(l_n24), .output__(_e_15100));
    assign l_n25 = _e_15100[19:10];
    assign r_n25 = _e_15100[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_26 (.self_i(l_n25), .output__(_e_15215));
    assign l_n26 = _e_15215[9:5];
    assign r_n26 = _e_15215[4:0];
    assign _e_15349 = l_n26;
    assign _e_15348 = {_e_15349};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_24 (.self_i(_e_2161), .args_i(_e_15348), .output__(_e_15347));
    assign result_n46 = {_e_15347};
    assign _e_15493 = r_n26;
    assign _e_15492 = {_e_15493};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_25 (.self_i(_e_2161), .args_i(_e_15492), .output__(_e_15491));
    assign result_n47 = {_e_15491};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_22 (.self_i(result_n46), .other_i(result_n47), .output__(result_n48));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_27 (.self_i(r_n25), .output__(_e_15625));
    assign l_n27 = _e_15625[9:5];
    assign r_n27 = _e_15625[4:0];
    assign _e_15759 = l_n27;
    assign _e_15758 = {_e_15759};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_26 (.self_i(_e_2161), .args_i(_e_15758), .output__(_e_15757));
    assign result_n49 = {_e_15757};
    assign _e_15903 = r_n27;
    assign _e_15902 = {_e_15903};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_27 (.self_i(_e_2161), .args_i(_e_15902), .output__(_e_15901));
    assign result_n50 = {_e_15901};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_23 (.self_i(result_n49), .other_i(result_n50), .output__(result_n51));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_24 (.self_i(result_n48), .other_i(result_n51), .output__(result_n52));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2316]  \split_at_28 (.self_i(r_n24), .output__(_e_16021));
    assign l_n28 = _e_16021[19:10];
    assign r_n28 = _e_16021[9:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_29 (.self_i(l_n28), .output__(_e_16137));
    assign l_n29 = _e_16137[9:5];
    assign r_n29 = _e_16137[4:0];
    assign _e_16270 = l_n29;
    assign _e_16269 = {_e_16270};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_28 (.self_i(_e_2161), .args_i(_e_16269), .output__(_e_16268));
    assign result_n53 = {_e_16268};
    assign _e_16414 = r_n29;
    assign _e_16413 = {_e_16414};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_29 (.self_i(_e_2161), .args_i(_e_16413), .output__(_e_16412));
    assign result_n54 = {_e_16412};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_25 (.self_i(result_n53), .other_i(result_n54), .output__(result_n55));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2324]  \split_at_30 (.self_i(r_n28), .output__(_e_16547));
    assign l_n30 = _e_16547[9:5];
    assign r_n30 = _e_16547[4:0];
    assign _e_16680 = l_n30;
    assign _e_16679 = {_e_16680};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_30 (.self_i(_e_2161), .args_i(_e_16679), .output__(_e_16678));
    assign result_n56 = {_e_16678};
    assign _e_16824 = r_n30;
    assign _e_16823 = {_e_16824};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#44::call[2330]  \call_31 (.self_i(_e_2161), .args_i(_e_16823), .output__(_e_16822));
    assign result_n57 = {_e_16822};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_26 (.self_i(result_n56), .other_i(result_n57), .output__(result_n58));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_27 (.self_i(result_n55), .other_i(result_n58), .output__(result_n59));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_28 (.self_i(result_n52), .other_i(result_n59), .output__(result_n60));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_29 (.self_i(result_n45), .other_i(result_n60), .output__(result_n61));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2269]  \concat_30 (.self_i(result_n30), .other_i(result_n61), .output__(result_n62));
    (* src = "src/bits.spade:15,5" *)
    
    \std::conv::impl#9::as_uint[2207]  \as_uint_0 (.self_i(result_n62), .output__(_e_2126));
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
    logic _e_16876;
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
    assign _e_16876 = \n  >= _e_2177;
    assign _e_2185 = {12'b0, \n };
    assign _e_2183 = _e_2184 << _e_2185;
    assign _e_2182 = _e_2183 - _e_2187;
    assign _e_2181 = _e_2182[15:0];
    assign _e_2174 = _e_16876 ? _e_2179 : _e_2181;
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
    
    \std::num::impl#32::concat[2209]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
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
    
    \std::num::impl#32::concat[2209]  \concat_0 (.self_i(\v ), .other_i(\v ), .output__(\doubled ));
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
    logic[4:0] _e_16881;
    logic[4:0] _e_16880;
    localparam[4:0] _e_2217 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2211;
    assign _e_2213 = \s  >> \i ;
    assign \lhs  = _e_2213;
    assign \rhs  = _e_2216;
    assign _e_16881 = \lhs  & \rhs ;
    assign _e_16880 = _e_16881;
    assign _e_2211 = _e_16880 == _e_2217;
    assign output__ = _e_2211;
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
    logic[31:0] _e_16891;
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
    logic[31:0] _e_16899;
    logic[31:0] _e_2239;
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
    logic[31:0] _e_16907;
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
    logic[31:0] _e_16915;
    logic[31:0] _e_16914;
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
    logic[31:0] _e_16923;
    logic[31:0] _e_2284;
    (* src = "src/bits.spade:55,5" *)
    logic[31:0] _e_2279;
    (* src = "src/bits.spade:51,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_2222), .output__(_e_2220));
    assign _e_2225 = \v  >> _e_2227;
    assign _e_2228 = \v  << _e_2230;
    assign \lhs  = _e_2225;
    assign \rhs  = _e_2228;
    assign _e_16891 = \lhs  | \rhs ;
    assign _e_2224 = _e_16891;
    assign \a  = _e_2220 ? _e_2224 : \v ;
    (* src = "src/bits.spade:52,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_2237), .output__(_e_2235));
    assign _e_2240 = \a  >> _e_2242;
    assign _e_2243 = \a  << _e_2245;
    assign lhs_n1 = _e_2240;
    assign rhs_n1 = _e_2243;
    assign _e_16899 = lhs_n1 | rhs_n1;
    assign _e_2239 = _e_16899;
    assign \b  = _e_2235 ? _e_2239 : \a ;
    (* src = "src/bits.spade:53,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_2252), .output__(_e_2250));
    assign _e_2255 = \b  >> _e_2257;
    assign _e_2258 = \b  << _e_2260;
    assign lhs_n2 = _e_2255;
    assign rhs_n2 = _e_2258;
    assign _e_16907 = lhs_n2 | rhs_n2;
    assign _e_2254 = _e_16907;
    assign \c  = _e_2250 ? _e_2254 : \b ;
    (* src = "src/bits.spade:54,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2267), .output__(_e_2265));
    assign _e_2270 = \c  >> _e_2272;
    assign _e_2273 = \c  << _e_2275;
    assign lhs_n3 = _e_2270;
    assign rhs_n3 = _e_2273;
    assign _e_16915 = lhs_n3 | rhs_n3;
    assign _e_16914 = _e_16915;
    assign \d  = _e_2265 ? _e_16914 : \c ;
    (* src = "src/bits.spade:55,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2282), .output__(_e_2280));
    assign _e_2285 = \d  >> _e_2287;
    assign _e_2288 = \d  << _e_2290;
    assign lhs_n4 = _e_2285;
    assign rhs_n4 = _e_2288;
    assign _e_16923 = lhs_n4 | rhs_n4;
    assign _e_2284 = _e_16923;
    assign _e_2279 = _e_2280 ? _e_2284 : \d ;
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
    logic[31:0] _e_16931;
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
    logic[31:0] _e_16939;
    logic[31:0] _e_16938;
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
    logic[31:0] _e_16947;
    logic[31:0] _e_2329;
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
    logic[31:0] _e_16955;
    logic[31:0] _e_16954;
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
    logic[31:0] _e_16963;
    logic[31:0] _e_2359;
    (* src = "src/bits.spade:64,5" *)
    logic[31:0] _e_2354;
    (* src = "src/bits.spade:60,16" *)
    
    \ferisc::bits::bit5  \bit5_0 (.s_i(\s ), .i_i(_e_2297), .output__(_e_2295));
    assign _e_2300 = \v  << _e_2302;
    assign _e_2303 = \v  >> _e_2305;
    assign \lhs  = _e_2300;
    assign \rhs  = _e_2303;
    assign _e_16931 = \lhs  | \rhs ;
    assign _e_2299 = _e_16931;
    assign \a  = _e_2295 ? _e_2299 : \v ;
    (* src = "src/bits.spade:61,16" *)
    
    \ferisc::bits::bit5  \bit5_1 (.s_i(\s ), .i_i(_e_2312), .output__(_e_2310));
    assign _e_2315 = \a  << _e_2317;
    assign _e_2318 = \a  >> _e_2320;
    assign lhs_n1 = _e_2315;
    assign rhs_n1 = _e_2318;
    assign _e_16939 = lhs_n1 | rhs_n1;
    assign _e_16938 = _e_16939;
    assign \b  = _e_2310 ? _e_16938 : \a ;
    (* src = "src/bits.spade:62,16" *)
    
    \ferisc::bits::bit5  \bit5_2 (.s_i(\s ), .i_i(_e_2327), .output__(_e_2325));
    assign _e_2330 = \b  << _e_2332;
    assign _e_2333 = \b  >> _e_2335;
    assign lhs_n2 = _e_2330;
    assign rhs_n2 = _e_2333;
    assign _e_16947 = lhs_n2 | rhs_n2;
    assign _e_2329 = _e_16947;
    assign \c  = _e_2325 ? _e_2329 : \b ;
    (* src = "src/bits.spade:63,16" *)
    
    \ferisc::bits::bit5  \bit5_3 (.s_i(\s ), .i_i(_e_2342), .output__(_e_2340));
    assign _e_2345 = \c  << _e_2347;
    assign _e_2348 = \c  >> _e_2350;
    assign lhs_n3 = _e_2345;
    assign rhs_n3 = _e_2348;
    assign _e_16955 = lhs_n3 | rhs_n3;
    assign _e_16954 = _e_16955;
    assign \d  = _e_2340 ? _e_16954 : \c ;
    (* src = "src/bits.spade:64,8" *)
    
    \ferisc::bits::bit5  \bit5_4 (.s_i(\s ), .i_i(_e_2357), .output__(_e_2355));
    assign _e_2360 = \d  << _e_2362;
    assign _e_2363 = \d  >> _e_2365;
    assign lhs_n4 = _e_2360;
    assign rhs_n4 = _e_2363;
    assign _e_16963 = lhs_n4 | rhs_n4;
    assign _e_2359 = _e_16963;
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
    logic[63:0] _e_16974;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[31:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_17026;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_17100;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17194;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17306;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17305;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17304;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17429;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17428;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17427;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17540;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17653;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17652;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17651;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_17776;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_17775;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_17774;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_17874;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_17968;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18080;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18079;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18078;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18203;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18202;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18201;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18315;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18427;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18426;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18425;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18550;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18549;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18548;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[7:0] result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[31:0] _e_18633;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[15:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_18707;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_18801;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_18913;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_18912;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_18911;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19036;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19035;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19034;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19148;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19260;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19259;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19258;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19383;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19382;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19381;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[3:0] result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[15:0] _e_19481;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[7:0] r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19575;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19687;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19686;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19685;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_19810;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_19809;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_19808;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    logic[1:0] result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    logic[7:0] _e_19922;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:239,17" *)
    logic[3:0] r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_20034;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_20033;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_20032;
    (* src = "<compiler dir>/stdlib/array.spade:237,13" *)
    logic result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:237,22" *)
    logic[3:0] _e_20157;
    (* src = "<compiler dir>/stdlib/array.spade:237,21" *)
    logic[3:0] _e_20156;
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    logic _e_20155;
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
    
    \std::array::impl#0::split_at[2280]  \split_at_0 (.self_i(_e_2371), .output__(_e_16974));
    assign \l  = _e_16974[63:32];
    assign \r  = _e_16974[31:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2294]  \split_at_1 (.self_i(\l ), .output__(_e_17026));
    assign l_n1 = _e_17026[31:16];
    assign r_n1 = _e_17026[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_2 (.self_i(l_n1), .output__(_e_17100));
    assign l_n2 = _e_17100[15:8];
    assign r_n2 = _e_17100[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_3 (.self_i(l_n2), .output__(_e_17194));
    assign l_n3 = _e_17194[7:4];
    assign r_n3 = _e_17194[3:0];
    assign _e_17306 = l_n3;
    assign _e_17305 = {_e_17306};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_0 (.self_i(_e_2388), .args_i(_e_17305), .output__(_e_17304));
    assign \result  = {_e_17304};
    assign _e_17429 = r_n3;
    assign _e_17428 = {_e_17429};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_1 (.self_i(_e_2388), .args_i(_e_17428), .output__(_e_17427));
    assign result_n1 = {_e_17427};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_0 (.self_i(\result ), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_4 (.self_i(r_n2), .output__(_e_17540));
    assign l_n4 = _e_17540[7:4];
    assign r_n4 = _e_17540[3:0];
    assign _e_17653 = l_n4;
    assign _e_17652 = {_e_17653};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_2 (.self_i(_e_2388), .args_i(_e_17652), .output__(_e_17651));
    assign result_n3 = {_e_17651};
    assign _e_17776 = r_n4;
    assign _e_17775 = {_e_17776};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_3 (.self_i(_e_2388), .args_i(_e_17775), .output__(_e_17774));
    assign result_n4 = {_e_17774};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_1 (.self_i(result_n3), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_2 (.self_i(result_n2), .other_i(result_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_5 (.self_i(r_n1), .output__(_e_17874));
    assign l_n5 = _e_17874[15:8];
    assign r_n5 = _e_17874[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_6 (.self_i(l_n5), .output__(_e_17968));
    assign l_n6 = _e_17968[7:4];
    assign r_n6 = _e_17968[3:0];
    assign _e_18080 = l_n6;
    assign _e_18079 = {_e_18080};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_4 (.self_i(_e_2388), .args_i(_e_18079), .output__(_e_18078));
    assign result_n7 = {_e_18078};
    assign _e_18203 = r_n6;
    assign _e_18202 = {_e_18203};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_5 (.self_i(_e_2388), .args_i(_e_18202), .output__(_e_18201));
    assign result_n8 = {_e_18201};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_3 (.self_i(result_n7), .other_i(result_n8), .output__(result_n9));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_7 (.self_i(r_n5), .output__(_e_18315));
    assign l_n7 = _e_18315[7:4];
    assign r_n7 = _e_18315[3:0];
    assign _e_18427 = l_n7;
    assign _e_18426 = {_e_18427};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_6 (.self_i(_e_2388), .args_i(_e_18426), .output__(_e_18425));
    assign result_n10 = {_e_18425};
    assign _e_18550 = r_n7;
    assign _e_18549 = {_e_18550};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_7 (.self_i(_e_2388), .args_i(_e_18549), .output__(_e_18548));
    assign result_n11 = {_e_18548};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_4 (.self_i(result_n10), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_5 (.self_i(result_n9), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_6 (.self_i(result_n6), .other_i(result_n13), .output__(result_n14));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2294]  \split_at_8 (.self_i(\r ), .output__(_e_18633));
    assign l_n8 = _e_18633[31:16];
    assign r_n8 = _e_18633[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_9 (.self_i(l_n8), .output__(_e_18707));
    assign l_n9 = _e_18707[15:8];
    assign r_n9 = _e_18707[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_10 (.self_i(l_n9), .output__(_e_18801));
    assign l_n10 = _e_18801[7:4];
    assign r_n10 = _e_18801[3:0];
    assign _e_18913 = l_n10;
    assign _e_18912 = {_e_18913};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_8 (.self_i(_e_2388), .args_i(_e_18912), .output__(_e_18911));
    assign result_n15 = {_e_18911};
    assign _e_19036 = r_n10;
    assign _e_19035 = {_e_19036};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_9 (.self_i(_e_2388), .args_i(_e_19035), .output__(_e_19034));
    assign result_n16 = {_e_19034};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_7 (.self_i(result_n15), .other_i(result_n16), .output__(result_n17));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_11 (.self_i(r_n9), .output__(_e_19148));
    assign l_n11 = _e_19148[7:4];
    assign r_n11 = _e_19148[3:0];
    assign _e_19260 = l_n11;
    assign _e_19259 = {_e_19260};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_10 (.self_i(_e_2388), .args_i(_e_19259), .output__(_e_19258));
    assign result_n18 = {_e_19258};
    assign _e_19383 = r_n11;
    assign _e_19382 = {_e_19383};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_11 (.self_i(_e_2388), .args_i(_e_19382), .output__(_e_19381));
    assign result_n19 = {_e_19381};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_8 (.self_i(result_n18), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_9 (.self_i(result_n17), .other_i(result_n20), .output__(result_n21));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2309]  \split_at_12 (.self_i(r_n8), .output__(_e_19481));
    assign l_n12 = _e_19481[15:8];
    assign r_n12 = _e_19481[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_13 (.self_i(l_n12), .output__(_e_19575));
    assign l_n13 = _e_19575[7:4];
    assign r_n13 = _e_19575[3:0];
    assign _e_19687 = l_n13;
    assign _e_19686 = {_e_19687};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_12 (.self_i(_e_2388), .args_i(_e_19686), .output__(_e_19685));
    assign result_n22 = {_e_19685};
    assign _e_19810 = r_n13;
    assign _e_19809 = {_e_19810};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_13 (.self_i(_e_2388), .args_i(_e_19809), .output__(_e_19808));
    assign result_n23 = {_e_19808};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_10 (.self_i(result_n22), .other_i(result_n23), .output__(result_n24));
    (* src = "<compiler dir>/stdlib/array.spade:239,26" *)
    
    \std::array::impl#0::split_at[2318]  \split_at_14 (.self_i(r_n12), .output__(_e_19922));
    assign l_n14 = _e_19922[7:4];
    assign r_n14 = _e_19922[3:0];
    assign _e_20034 = l_n14;
    assign _e_20033 = {_e_20034};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_14 (.self_i(_e_2388), .args_i(_e_20033), .output__(_e_20032));
    assign result_n25 = {_e_20032};
    assign _e_20157 = r_n14;
    assign _e_20156 = {_e_20157};
    (* src = "<compiler dir>/stdlib/array.spade:237,14" *)
    
    \ferisc::bits::impl#45::call[2326]  \call_15 (.self_i(_e_2388), .args_i(_e_20156), .output__(_e_20155));
    assign result_n26 = {_e_20155};
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_11 (.self_i(result_n25), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_12 (.self_i(result_n24), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_13 (.self_i(result_n21), .other_i(result_n28), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:240,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_14 (.self_i(result_n14), .other_i(result_n29), .output__(result_n30));
    (* src = "src/bits.spade:72,5" *)
    
    \std::conv::impl#9::as_uint[2214]  \as_uint_0 (.self_i(result_n30), .output__(_e_2369));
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
    logic[31:0] _e_20204;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[15:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_20236;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_20279;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20333;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20400;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic \result ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20626;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_20844;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_20912;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n7;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21137;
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
    logic[7:0] _e_21349;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21405;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21471;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21696;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_21915;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_21982;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n21;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n22;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22207;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n23;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n24;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n25;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n26;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n27;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n28;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[15:0] _e_22415;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_22457;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_22512;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n12;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22580;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n29;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_22804;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n12;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n30;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n31;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23024;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23090;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n32;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n33;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23315;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n17;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n14;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n34;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n35;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n36;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_23529;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n18;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n15;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_23583;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23650;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n20;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n37;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_23876;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n21;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n38;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n39;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24094;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n22;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n19;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24162;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n23;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n40;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n41;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24387;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n24;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n20;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n42;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n43;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n44;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n45;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[31:0] result_n46;
    (* src = "src/bits.spade:79,5" *)
    logic[31:0] _e_2400;
    logic l_n25;
    logic r_n21;
    logic result_n47;
    logic r_n22;
    logic l_n26;
    logic r_n23;
    logic l_n27;
    logic r_n24;
    logic l_n28;
    logic r_n25;
    logic result_n48;
    logic r_n26;
    logic l_n29;
    logic r_n27;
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
    
    \std::conv::impl#14::as_bits[2215]  \as_bits_0 (.self_i(\v ), .output__(_e_2402));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2268]  \split_at_0 (.self_i(_e_2402), .output__(_e_20204));
    assign \l  = _e_20204[31:16];
    assign \r  = _e_20204[15:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2270]  \split_at_1 (.self_i(\r ), .output__(_e_20236));
    assign l_n1 = _e_20236[15:8];
    assign r_n1 = _e_20236[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_2 (.self_i(r_n1), .output__(_e_20279));
    assign l_n2 = _e_20279[7:4];
    assign r_n2 = _e_20279[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_3 (.self_i(r_n2), .output__(_e_20333));
    assign l_n3 = _e_20333[3:2];
    assign r_n3 = _e_20333[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_4 (.self_i(r_n3), .output__(_e_20400));
    assign \result  = _e_20400[1];
    assign result_n1 = _e_20400[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_0 (.self_i(result_n1), .other_i(\result ), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_5 (.self_i(l_n3), .output__(_e_20626));
    assign l_n4 = _e_20626[1];
    assign result_n3 = _e_20626[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_1 (.self_i(result_n3), .other_i(l_n4), .output__(result_n4));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_2 (.self_i(result_n2), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_6 (.self_i(l_n2), .output__(_e_20844));
    assign l_n5 = _e_20844[3:2];
    assign r_n4 = _e_20844[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_7 (.self_i(r_n4), .output__(_e_20912));
    assign result_n6 = _e_20912[1];
    assign result_n7 = _e_20912[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_3 (.self_i(result_n7), .other_i(result_n6), .output__(result_n8));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_8 (.self_i(l_n5), .output__(_e_21137));
    assign result_n9 = _e_21137[1];
    assign result_n10 = _e_21137[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_4 (.self_i(result_n10), .other_i(result_n9), .output__(result_n11));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_5 (.self_i(result_n8), .other_i(result_n11), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_6 (.self_i(result_n5), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_9 (.self_i(l_n1), .output__(_e_21349));
    assign l_n6 = _e_21349[7:4];
    assign r_n5 = _e_21349[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_10 (.self_i(r_n5), .output__(_e_21405));
    assign l_n7 = _e_21405[3:2];
    assign r_n6 = _e_21405[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_11 (.self_i(r_n6), .output__(_e_21471));
    assign result_n14 = _e_21471[1];
    assign result_n15 = _e_21471[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_7 (.self_i(result_n15), .other_i(result_n14), .output__(result_n16));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_12 (.self_i(l_n7), .output__(_e_21696));
    assign l_n8 = _e_21696[1];
    assign result_n17 = _e_21696[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_8 (.self_i(result_n17), .other_i(l_n8), .output__(result_n18));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_9 (.self_i(result_n16), .other_i(result_n18), .output__(result_n19));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_13 (.self_i(l_n6), .output__(_e_21915));
    assign l_n9 = _e_21915[3:2];
    assign r_n7 = _e_21915[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_14 (.self_i(r_n7), .output__(_e_21982));
    assign result_n20 = _e_21982[1];
    assign result_n21 = _e_21982[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_10 (.self_i(result_n21), .other_i(result_n20), .output__(result_n22));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_15 (.self_i(l_n9), .output__(_e_22207));
    assign result_n23 = _e_22207[1];
    assign result_n24 = _e_22207[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_11 (.self_i(result_n24), .other_i(result_n23), .output__(result_n25));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_12 (.self_i(result_n22), .other_i(result_n25), .output__(result_n26));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_13 (.self_i(result_n19), .other_i(result_n26), .output__(result_n27));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_14 (.self_i(result_n13), .other_i(result_n27), .output__(result_n28));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2270]  \split_at_16 (.self_i(\l ), .output__(_e_22415));
    assign l_n10 = _e_22415[15:8];
    assign r_n8 = _e_22415[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_17 (.self_i(r_n8), .output__(_e_22457));
    assign l_n11 = _e_22457[7:4];
    assign r_n9 = _e_22457[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_18 (.self_i(r_n9), .output__(_e_22512));
    assign l_n12 = _e_22512[3:2];
    assign r_n10 = _e_22512[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_19 (.self_i(r_n10), .output__(_e_22580));
    assign l_n13 = _e_22580[1];
    assign r_n11 = _e_22580[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_15 (.self_i(r_n11), .other_i(l_n13), .output__(result_n29));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_20 (.self_i(l_n12), .output__(_e_22804));
    assign l_n14 = _e_22804[1];
    assign r_n12 = _e_22804[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_16 (.self_i(r_n12), .other_i(l_n14), .output__(result_n30));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_17 (.self_i(result_n29), .other_i(result_n30), .output__(result_n31));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_21 (.self_i(l_n11), .output__(_e_23024));
    assign l_n15 = _e_23024[3:2];
    assign r_n13 = _e_23024[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_22 (.self_i(r_n13), .output__(_e_23090));
    assign l_n16 = _e_23090[1];
    assign result_n32 = _e_23090[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_18 (.self_i(result_n32), .other_i(l_n16), .output__(result_n33));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_23 (.self_i(l_n15), .output__(_e_23315));
    assign l_n17 = _e_23315[1];
    assign r_n14 = _e_23315[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_19 (.self_i(r_n14), .other_i(l_n17), .output__(result_n34));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_20 (.self_i(result_n33), .other_i(result_n34), .output__(result_n35));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_21 (.self_i(result_n31), .other_i(result_n35), .output__(result_n36));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_24 (.self_i(l_n10), .output__(_e_23529));
    assign l_n18 = _e_23529[7:4];
    assign r_n15 = _e_23529[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_25 (.self_i(r_n15), .output__(_e_23583));
    assign l_n19 = _e_23583[3:2];
    assign r_n16 = _e_23583[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_26 (.self_i(r_n16), .output__(_e_23650));
    assign l_n20 = _e_23650[1];
    assign r_n17 = _e_23650[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_22 (.self_i(r_n17), .other_i(l_n20), .output__(result_n37));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_27 (.self_i(l_n19), .output__(_e_23876));
    assign l_n21 = _e_23876[1];
    assign r_n18 = _e_23876[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_23 (.self_i(r_n18), .other_i(l_n21), .output__(result_n38));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_24 (.self_i(result_n37), .other_i(result_n38), .output__(result_n39));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_28 (.self_i(l_n18), .output__(_e_24094));
    assign l_n22 = _e_24094[3:2];
    assign r_n19 = _e_24094[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_29 (.self_i(r_n19), .output__(_e_24162));
    assign l_n23 = _e_24162[1];
    assign result_n40 = _e_24162[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_25 (.self_i(result_n40), .other_i(l_n23), .output__(result_n41));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_30 (.self_i(l_n22), .output__(_e_24387));
    assign l_n24 = _e_24387[1];
    assign r_n20 = _e_24387[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_26 (.self_i(r_n20), .other_i(l_n24), .output__(result_n42));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_27 (.self_i(result_n41), .other_i(result_n42), .output__(result_n43));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_28 (.self_i(result_n39), .other_i(result_n43), .output__(result_n44));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_29 (.self_i(result_n36), .other_i(result_n44), .output__(result_n45));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2269]  \concat_30 (.self_i(result_n28), .other_i(result_n45), .output__(result_n46));
    (* src = "src/bits.spade:79,5" *)
    
    \std::conv::impl#9::as_uint[2207]  \as_uint_0 (.self_i(result_n46), .output__(_e_2400));
    assign l_n25 = \result ;
    assign r_n21 = result_n1;
    assign result_n47 = l_n4;
    assign r_n22 = result_n3;
    assign l_n26 = result_n6;
    assign r_n23 = result_n7;
    assign l_n27 = result_n9;
    assign r_n24 = result_n10;
    assign l_n28 = result_n14;
    assign r_n25 = result_n15;
    assign result_n48 = l_n8;
    assign r_n26 = result_n17;
    assign l_n29 = result_n20;
    assign r_n27 = result_n21;
    assign l_n30 = result_n23;
    assign r_n28 = result_n24;
    assign result_n49 = l_n13;
    assign result_n50 = r_n11;
    assign result_n51 = l_n14;
    assign result_n52 = r_n12;
    assign result_n53 = l_n16;
    assign r_n29 = result_n32;
    assign result_n54 = l_n17;
    assign result_n55 = r_n14;
    assign result_n56 = l_n20;
    assign result_n57 = r_n17;
    assign result_n58 = l_n21;
    assign result_n59 = r_n18;
    assign result_n60 = l_n23;
    assign r_n30 = result_n40;
    assign result_n61 = l_n24;
    assign result_n62 = r_n20;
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
    logic[15:0] _e_24577;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \l ;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[7:0] \r ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[7:0] _e_24608;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_24651;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n2;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24706;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n3;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] \result ;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_24894;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n1;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n4;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n2;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n3;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25078;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25132;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n4;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic r_n6;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n5;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25321;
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
    logic[7:0] _e_25499;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] l_n6;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[3:0] r_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25542;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n7;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25596;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n8;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n9;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_25786;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n9;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n11;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n12;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n13;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[3:0] _e_25969;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] l_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic[1:0] r_n10;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_26023;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n14;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n15;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n16;
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    logic[1:0] _e_26212;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic l_n11;
    (* src = "<compiler dir>/stdlib/array.spade:172,17" *)
    logic result_n17;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[1:0] result_n18;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[3:0] result_n19;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[7:0] result_n20;
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    logic[15:0] result_n21;
    (* src = "src/bits.spade:84,5" *)
    logic[15:0] _e_2405;
    logic result_n22;
    logic result_n23;
    logic l_n12;
    logic result_n24;
    logic l_n13;
    logic result_n25;
    logic result_n26;
    logic result_n27;
    logic result_n28;
    logic r_n11;
    logic result_n29;
    logic r_n12;
    logic l_n14;
    logic r_n13;
    logic result_n30;
    logic r_n14;
    (* src = "src/bits.spade:84,5" *)
    
    \std::conv::impl#14::as_bits[2217]  \as_bits_0 (.self_i(\v ), .output__(_e_2407));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2270]  \split_at_0 (.self_i(_e_2407), .output__(_e_24577));
    assign \l  = _e_24577[15:8];
    assign \r  = _e_24577[7:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_1 (.self_i(\r ), .output__(_e_24608));
    assign l_n1 = _e_24608[7:4];
    assign r_n1 = _e_24608[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_2 (.self_i(r_n1), .output__(_e_24651));
    assign l_n2 = _e_24651[3:2];
    assign r_n2 = _e_24651[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_3 (.self_i(r_n2), .output__(_e_24706));
    assign l_n3 = _e_24706[1];
    assign r_n3 = _e_24706[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_0 (.self_i(r_n3), .other_i(l_n3), .output__(\result ));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_4 (.self_i(l_n2), .output__(_e_24894));
    assign result_n1 = _e_24894[1];
    assign r_n4 = _e_24894[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_1 (.self_i(r_n4), .other_i(result_n1), .output__(result_n2));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_2 (.self_i(\result ), .other_i(result_n2), .output__(result_n3));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_5 (.self_i(l_n1), .output__(_e_25078));
    assign l_n4 = _e_25078[3:2];
    assign r_n5 = _e_25078[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_6 (.self_i(r_n5), .output__(_e_25132));
    assign result_n4 = _e_25132[1];
    assign r_n6 = _e_25132[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_3 (.self_i(r_n6), .other_i(result_n4), .output__(result_n5));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_7 (.self_i(l_n4), .output__(_e_25321));
    assign l_n5 = _e_25321[1];
    assign r_n7 = _e_25321[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_4 (.self_i(r_n7), .other_i(l_n5), .output__(result_n6));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_5 (.self_i(result_n5), .other_i(result_n6), .output__(result_n7));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_6 (.self_i(result_n3), .other_i(result_n7), .output__(result_n8));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2286]  \split_at_8 (.self_i(\l ), .output__(_e_25499));
    assign l_n6 = _e_25499[7:4];
    assign r_n8 = _e_25499[3:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_9 (.self_i(r_n8), .output__(_e_25542));
    assign l_n7 = _e_25542[3:2];
    assign r_n9 = _e_25542[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_10 (.self_i(r_n9), .output__(_e_25596));
    assign l_n8 = _e_25596[1];
    assign result_n9 = _e_25596[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_7 (.self_i(result_n9), .other_i(l_n8), .output__(result_n10));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_11 (.self_i(l_n7), .output__(_e_25786));
    assign l_n9 = _e_25786[1];
    assign result_n11 = _e_25786[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_8 (.self_i(result_n11), .other_i(l_n9), .output__(result_n12));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_9 (.self_i(result_n10), .other_i(result_n12), .output__(result_n13));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2296]  \split_at_12 (.self_i(l_n6), .output__(_e_25969));
    assign l_n10 = _e_25969[3:2];
    assign r_n10 = _e_25969[1:0];
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_13 (.self_i(r_n10), .output__(_e_26023));
    assign result_n14 = _e_26023[1];
    assign result_n15 = _e_26023[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_10 (.self_i(result_n15), .other_i(result_n14), .output__(result_n16));
    (* src = "<compiler dir>/stdlib/array.spade:172,26" *)
    
    \std::array::impl#0::split_at[2304]  \split_at_14 (.self_i(l_n10), .output__(_e_26212));
    assign l_n11 = _e_26212[1];
    assign result_n17 = _e_26212[0];
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2306]  \concat_11 (.self_i(result_n17), .other_i(l_n11), .output__(result_n18));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2298]  \concat_12 (.self_i(result_n16), .other_i(result_n18), .output__(result_n19));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2288]  \concat_13 (.self_i(result_n13), .other_i(result_n19), .output__(result_n20));
    (* src = "<compiler dir>/stdlib/array.spade:173,13" *)
    
    \std::array::impl#0::concat[2272]  \concat_14 (.self_i(result_n8), .other_i(result_n20), .output__(result_n21));
    (* src = "src/bits.spade:84,5" *)
    
    \std::conv::impl#9::as_uint[2214]  \as_uint_0 (.self_i(result_n21), .output__(_e_2405));
    assign result_n22 = l_n3;
    assign result_n23 = r_n3;
    assign l_n12 = result_n1;
    assign result_n24 = r_n4;
    assign l_n13 = result_n4;
    assign result_n25 = r_n6;
    assign result_n26 = l_n5;
    assign result_n27 = r_n7;
    assign result_n28 = l_n8;
    assign r_n11 = result_n9;
    assign result_n29 = l_n9;
    assign r_n12 = result_n11;
    assign l_n14 = result_n14;
    assign r_n13 = result_n15;
    assign result_n30 = l_n11;
    assign r_n14 = result_n17;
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
    logic[15:0] _e_26373;
    logic[15:0] _e_26372;
    localparam[15:0] _e_2417 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26378;
    assign _e_2414 = {12'b0, \i };
    assign _e_2412 = \v  >> _e_2414;
    assign \lhs  = _e_2412;
    assign \rhs  = _e_2416;
    assign _e_26373 = \lhs  & \rhs ;
    assign _e_26372 = _e_26373;
    assign _e_26378 = _e_26372 == _e_2417;
    assign output__ = _e_26378;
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
    logic[7:0] _e_26383;
    logic[7:0] _e_26382;
    localparam[7:0] _e_2426 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2419;
    assign _e_2423 = {5'b0, \i };
    assign _e_2421 = \v  >> _e_2423;
    assign \lhs  = _e_2421;
    assign \rhs  = _e_2425;
    assign _e_26383 = \lhs  & \rhs ;
    assign _e_26382 = _e_26383;
    assign _e_2419 = _e_26382 == _e_2426;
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
    logic _e_2438;
    localparam[5:0] _e_2442 = 32;
    (* src = "src/bits.spade:108,9" *)
    logic[5:0] _e_2444;
    (* src = "src/bits.spade:105,5" *)
    logic[5:0] _e_2437;
    assign \sum  = \a  + \b ;
    assign _e_2438 = \sum  >= _e_2440;
    assign _e_2444 = \sum [5:0];
    assign _e_2437 = _e_2438 ? _e_2442 : _e_2444;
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
    localparam[31:0] _e_2463 = 32'd1179779084;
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


module \ferisc::core::addr_time  (
        output[6:0] output__
    );
    `COCOTB_CODE( ferisc::core::addr_time )
    localparam[6:0] _e_2471 = 78;
    assign output__ = _e_2471;
endmodule


module \ferisc::core::reset_execctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::reset_execctrl )
    localparam[31:0] _e_2473 = 32'd7936;
    assign output__ = _e_2473;
endmodule


module \ferisc::core::reset_shiftctrl  (
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::reset_shiftctrl )
    localparam[31:0] _e_2475 = 32'd12;
    assign output__ = _e_2475;
endmodule


module \ferisc::core::thresh  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::core::thresh )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_2480 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26392;
    localparam[5:0] _e_2482 = 32;
    logic[5:0] _e_2484;
    (* src = "src/core.spade:30,5" *)
    logic[5:0] _e_2477;
    assign _e_26392 = \field  == _e_2480;
    assign _e_2484 = {1'b0, \field };
    assign _e_2477 = _e_26392 ? _e_2482 : _e_2484;
    assign output__ = _e_2477;
endmodule


module \ferisc::core::field[2264]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2264] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:34,11" *)
    logic[31:0] _e_2488;
    (* src = "src/core.spade:34,5" *)
    logic[1:0] _e_2487;
    assign _e_2488 = \v  >> \lsb ;
    assign _e_2487 = _e_2488[1:0];
    assign output__ = _e_2487;
endmodule


module \ferisc::core::field[2226]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[2:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2226] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:34,11" *)
    logic[31:0] _e_2488;
    (* src = "src/core.spade:34,5" *)
    logic[2:0] _e_2487;
    assign _e_2488 = \v  >> \lsb ;
    assign _e_2487 = _e_2488[2:0];
    assign output__ = _e_2487;
endmodule


module \ferisc::core::field[2224]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[3:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2224] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:34,11" *)
    logic[31:0] _e_2488;
    (* src = "src/core.spade:34,5" *)
    logic[3:0] _e_2487;
    assign _e_2488 = \v  >> \lsb ;
    assign _e_2487 = _e_2488[3:0];
    assign output__ = _e_2487;
endmodule


module \ferisc::core::field[2225]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[4:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2225] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:34,11" *)
    logic[31:0] _e_2488;
    (* src = "src/core.spade:34,5" *)
    logic[4:0] _e_2487;
    assign _e_2488 = \v  >> \lsb ;
    assign _e_2487 = _e_2488[4:0];
    assign output__ = _e_2487;
endmodule


module \ferisc::core::field[2223]  (
        input[31:0] v_i,
        input[31:0] lsb_i,
        output[7:0] output__
    );
    `COCOTB_CODE( ferisc::core::field[2223] )
    logic[31:0] \v ;
    assign \v  = v_i;
    logic[31:0] \lsb ;
    assign \lsb  = lsb_i;
    (* src = "src/core.spade:34,11" *)
    logic[31:0] _e_2488;
    (* src = "src/core.spade:34,5" *)
    logic[7:0] _e_2487;
    assign _e_2488 = \v  >> \lsb ;
    assign _e_2487 = _e_2488[7:0];
    assign output__ = _e_2487;
endmodule


module \ferisc::core::crc_mask  (
        input[31:0] poly_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::crc_mask )
    logic[31:0] \poly ;
    assign \poly  = poly_i;
    localparam[31:0] _e_2496 = 32'd1;
    (* src = "src/core.spade:41,21" *)
    logic[31:0] _e_2494;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26397;
    logic[31:0] \m1 ;
    localparam[31:0] _e_2502 = 32'd2;
    (* src = "src/core.spade:42,19" *)
    logic[31:0] _e_2500;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26405;
    logic[31:0] \m2 ;
    localparam[31:0] _e_2508 = 32'd4;
    (* src = "src/core.spade:43,19" *)
    logic[31:0] _e_2506;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26413;
    logic[31:0] \m4 ;
    localparam[31:0] _e_2514 = 32'd8;
    (* src = "src/core.spade:44,19" *)
    logic[31:0] _e_2512;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26421;
    logic[31:0] \m8 ;
    localparam[31:0] _e_2520 = 32'd16;
    (* src = "src/core.spade:45,10" *)
    logic[31:0] _e_2518;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_26429;
    logic[31:0] _e_2516;
    assign _e_2494 = \poly  << _e_2496;
    assign \lhs  = \poly ;
    assign \rhs  = _e_2494;
    assign _e_26397 = \lhs  | \rhs ;
    assign \m1  = _e_26397;
    assign _e_2500 = \m1  << _e_2502;
    assign lhs_n1 = \m1 ;
    assign rhs_n1 = _e_2500;
    assign _e_26405 = lhs_n1 | rhs_n1;
    assign \m2  = _e_26405;
    assign _e_2506 = \m2  << _e_2508;
    assign lhs_n2 = \m2 ;
    assign rhs_n2 = _e_2506;
    assign _e_26413 = lhs_n2 | rhs_n2;
    assign \m4  = _e_26413;
    assign _e_2512 = \m4  << _e_2514;
    assign lhs_n3 = \m4 ;
    assign rhs_n3 = _e_2512;
    assign _e_26421 = lhs_n3 | rhs_n3;
    assign \m8  = _e_26421;
    assign _e_2518 = \m8  << _e_2520;
    assign lhs_n4 = \m8 ;
    assign rhs_n4 = _e_2518;
    assign _e_26429 = lhs_n4 | rhs_n4;
    assign _e_2516 = _e_26429;
    assign output__ = _e_2516;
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
    (* src = "src/core.spade:49,6" *)
    logic[31:0] _e_2524;
    localparam[31:0] _e_2527 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26437;
    logic[31:0] _e_2523;
    localparam[31:0] _e_2528 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2522;
    assign _e_2524 = \v  >> \b ;
    assign \lhs  = _e_2524;
    assign \rhs  = _e_2527;
    assign _e_26437 = \lhs  & \rhs ;
    assign _e_2523 = _e_26437;
    assign _e_2522 = _e_2523 == _e_2528;
    assign output__ = _e_2522;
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
    (* src = "src/core.spade:61,17" *)
    logic[15:0] _e_2531;
    localparam[31:0] _e_2535 = 32'd16;
    (* src = "src/core.spade:62,18" *)
    logic[7:0] _e_2533;
    localparam[31:0] _e_2538 = 32'd0;
    (* src = "src/core.spade:63,22" *)
    logic[7:0] _e_2536;
    localparam[31:0] _e_2541 = 32'd8;
    (* src = "src/core.spade:64,19" *)
    logic[7:0] _e_2539;
    localparam[31:0] _e_2544 = 32'd16;
    (* src = "src/core.spade:65,18" *)
    logic[3:0] _e_2542;
    localparam[31:0] _e_2547 = 32'd20;
    (* src = "src/core.spade:66,18" *)
    logic _e_2545;
    localparam[31:0] _e_2550 = 32'd21;
    (* src = "src/core.spade:67,23" *)
    logic _e_2548;
    localparam[31:0] _e_2553 = 32'd0;
    (* src = "src/core.spade:68,19" *)
    logic _e_2551;
    localparam[31:0] _e_2556 = 32'd1;
    (* src = "src/core.spade:69,19" *)
    logic _e_2554;
    localparam[31:0] _e_2559 = 32'd2;
    (* src = "src/core.spade:70,19" *)
    logic _e_2557;
    localparam[31:0] _e_2562 = 32'd3;
    (* src = "src/core.spade:71,20" *)
    logic _e_2560;
    localparam[31:0] _e_2566 = 32'd8;
    (* src = "src/core.spade:72,29" *)
    logic[4:0] _e_2564;
    (* src = "src/core.spade:72,22" *)
    logic[5:0] _e_2563;
    localparam[31:0] _e_2570 = 32'd16;
    (* src = "src/core.spade:73,29" *)
    logic[4:0] _e_2568;
    (* src = "src/core.spade:73,22" *)
    logic[5:0] _e_2567;
    localparam[31:0] _e_2573 = 32'd0;
    (* src = "src/core.spade:74,19" *)
    logic[3:0] _e_2571;
    localparam[31:0] _e_2576 = 32'd4;
    (* src = "src/core.spade:75,20" *)
    logic[4:0] _e_2574;
    localparam[31:0] _e_2579 = 32'd9;
    (* src = "src/core.spade:76,19" *)
    logic[3:0] _e_2577;
    localparam[31:0] _e_2582 = 32'd13;
    (* src = "src/core.spade:77,20" *)
    logic[2:0] _e_2580;
    localparam[31:0] _e_2585 = 32'd16;
    (* src = "src/core.spade:78,20" *)
    logic[3:0] _e_2583;
    localparam[31:0] _e_2588 = 32'd20;
    (* src = "src/core.spade:79,21" *)
    logic[2:0] _e_2586;
    localparam[31:0] _e_2591 = 32'd24;
    (* src = "src/core.spade:80,18" *)
    logic[3:0] _e_2589;
    localparam[31:0] _e_2594 = 32'd0;
    (* src = "src/core.spade:81,18" *)
    logic _e_2592;
    localparam[31:0] _e_2597 = 32'd1;
    (* src = "src/core.spade:82,18" *)
    logic _e_2595;
    localparam[31:0] _e_2600 = 32'd2;
    (* src = "src/core.spade:83,15" *)
    logic _e_2598;
    localparam[31:0] _e_2603 = 32'd3;
    (* src = "src/core.spade:84,21" *)
    logic _e_2601;
    localparam[31:0] _e_2606 = 32'd7;
    (* src = "src/core.spade:85,17" *)
    logic _e_2604;
    localparam[31:0] _e_2609 = 32'd13;
    (* src = "src/core.spade:86,21" *)
    logic _e_2607;
    localparam[31:0] _e_2612 = 32'd4;
    (* src = "src/core.spade:87,20" *)
    logic[2:0] _e_2610;
    localparam[31:0] _e_2615 = 32'd8;
    (* src = "src/core.spade:88,20" *)
    logic[4:0] _e_2613;
    (* src = "src/core.spade:92,19" *)
    logic[31:0] _e_2617;
    (* src = "src/core.spade:60,5" *)
    logic[166:0] _e_2530;
    assign _e_2531 = \clkdiv [15:0];
    (* src = "src/core.spade:62,18" *)
    
    \ferisc::core::field[2223]  \field_0 (.v_i(\clkdiv ), .lsb_i(_e_2535), .output__(_e_2533));
    (* src = "src/core.spade:63,22" *)
    
    \ferisc::core::field[2223]  \field_1 (.v_i(\execctrl ), .lsb_i(_e_2538), .output__(_e_2536));
    (* src = "src/core.spade:64,19" *)
    
    \ferisc::core::field[2223]  \field_2 (.v_i(\execctrl ), .lsb_i(_e_2541), .output__(_e_2539));
    (* src = "src/core.spade:65,18" *)
    
    \ferisc::core::field[2224]  \field_3 (.v_i(\execctrl ), .lsb_i(_e_2544), .output__(_e_2542));
    (* src = "src/core.spade:66,18" *)
    
    \ferisc::core::flag  \flag_0 (.v_i(\execctrl ), .b_i(_e_2547), .output__(_e_2545));
    (* src = "src/core.spade:67,23" *)
    
    \ferisc::core::flag  \flag_1 (.v_i(\execctrl ), .b_i(_e_2550), .output__(_e_2548));
    (* src = "src/core.spade:68,19" *)
    
    \ferisc::core::flag  \flag_2 (.v_i(\shiftctrl ), .b_i(_e_2553), .output__(_e_2551));
    (* src = "src/core.spade:69,19" *)
    
    \ferisc::core::flag  \flag_3 (.v_i(\shiftctrl ), .b_i(_e_2556), .output__(_e_2554));
    (* src = "src/core.spade:70,19" *)
    
    \ferisc::core::flag  \flag_4 (.v_i(\shiftctrl ), .b_i(_e_2559), .output__(_e_2557));
    (* src = "src/core.spade:71,20" *)
    
    \ferisc::core::flag  \flag_5 (.v_i(\shiftctrl ), .b_i(_e_2562), .output__(_e_2560));
    (* src = "src/core.spade:72,29" *)
    
    \ferisc::core::field[2225]  \field_4 (.v_i(\shiftctrl ), .lsb_i(_e_2566), .output__(_e_2564));
    (* src = "src/core.spade:72,22" *)
    
    \ferisc::core::thresh  \thresh_0 (.field_i(_e_2564), .output__(_e_2563));
    (* src = "src/core.spade:73,29" *)
    
    \ferisc::core::field[2225]  \field_5 (.v_i(\shiftctrl ), .lsb_i(_e_2570), .output__(_e_2568));
    (* src = "src/core.spade:73,22" *)
    
    \ferisc::core::thresh  \thresh_1 (.field_i(_e_2568), .output__(_e_2567));
    (* src = "src/core.spade:74,19" *)
    
    \ferisc::core::field[2224]  \field_6 (.v_i(\pinctrl ), .lsb_i(_e_2573), .output__(_e_2571));
    (* src = "src/core.spade:75,20" *)
    
    \ferisc::core::field[2225]  \field_7 (.v_i(\pinctrl ), .lsb_i(_e_2576), .output__(_e_2574));
    (* src = "src/core.spade:76,19" *)
    
    \ferisc::core::field[2224]  \field_8 (.v_i(\pinctrl ), .lsb_i(_e_2579), .output__(_e_2577));
    (* src = "src/core.spade:77,20" *)
    
    \ferisc::core::field[2226]  \field_9 (.v_i(\pinctrl ), .lsb_i(_e_2582), .output__(_e_2580));
    (* src = "src/core.spade:78,20" *)
    
    \ferisc::core::field[2224]  \field_10 (.v_i(\pinctrl ), .lsb_i(_e_2585), .output__(_e_2583));
    (* src = "src/core.spade:79,21" *)
    
    \ferisc::core::field[2226]  \field_11 (.v_i(\pinctrl ), .lsb_i(_e_2588), .output__(_e_2586));
    (* src = "src/core.spade:80,18" *)
    
    \ferisc::core::field[2224]  \field_12 (.v_i(\pinctrl ), .lsb_i(_e_2591), .output__(_e_2589));
    (* src = "src/core.spade:81,18" *)
    
    \ferisc::core::flag  \flag_6 (.v_i(\codectrl ), .b_i(_e_2594), .output__(_e_2592));
    (* src = "src/core.spade:82,18" *)
    
    \ferisc::core::flag  \flag_7 (.v_i(\codectrl ), .b_i(_e_2597), .output__(_e_2595));
    (* src = "src/core.spade:83,15" *)
    
    \ferisc::core::flag  \flag_8 (.v_i(\codectrl ), .b_i(_e_2600), .output__(_e_2598));
    (* src = "src/core.spade:84,21" *)
    
    \ferisc::core::flag  \flag_9 (.v_i(\codectrl ), .b_i(_e_2603), .output__(_e_2601));
    (* src = "src/core.spade:85,17" *)
    
    \ferisc::core::flag  \flag_10 (.v_i(\codectrl ), .b_i(_e_2606), .output__(_e_2604));
    (* src = "src/core.spade:86,21" *)
    
    \ferisc::core::flag  \flag_11 (.v_i(\codectrl ), .b_i(_e_2609), .output__(_e_2607));
    (* src = "src/core.spade:87,20" *)
    
    \ferisc::core::field[2226]  \field_13 (.v_i(\codectrl ), .lsb_i(_e_2612), .output__(_e_2610));
    (* src = "src/core.spade:88,20" *)
    
    \ferisc::core::field[2225]  \field_14 (.v_i(\codectrl ), .lsb_i(_e_2615), .output__(_e_2613));
    (* src = "src/core.spade:92,19" *)
    
    \ferisc::core::crc_mask  \crc_mask_0 (.poly_i(\crcpoly ), .output__(_e_2617));
    assign _e_2530 = {_e_2531, _e_2533, _e_2536, _e_2539, _e_2542, _e_2545, _e_2548, _e_2551, _e_2554, _e_2557, _e_2560, _e_2563, _e_2567, _e_2571, _e_2574, _e_2577, _e_2580, _e_2583, _e_2586, _e_2589, _e_2592, _e_2595, _e_2598, _e_2601, _e_2604, _e_2607, _e_2610, _e_2613, \crcpoly , _e_2617};
    assign output__ = _e_2530;
endmodule


module \ferisc::core::slot[2236]  (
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
    `COCOTB_CODE( ferisc::core::slot[2236] )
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
    localparam[6:0] _e_2624 = 48;
    localparam[6:0] _e_2627 = 2;
    (* src = "src/core.spade:138,37" *)
    logic[6:0] _e_2625;
    (* src = "src/core.spade:138,29" *)
    logic[6:0] \cfg_base ;
    localparam[31:0] _e_2632 = 32'd0;
    (* src = "src/core.spade:140,23" *)
    logic[7:0] _e_2636;
    (* src = "src/core.spade:140,12" *)
    logic _e_2634;
    localparam[31:0] _e_2641 = 32'd16777215;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26447;
    logic[31:0] _e_26446;
    (* src = "src/core.spade:140,9" *)
    logic[31:0] _e_2633;
    (* src = "src/core.spade:139,14" *)
    reg[31:0] \clkdiv ;
    (* src = "src/core.spade:141,44" *)
    logic[31:0] _e_2647;
    localparam[6:0] _e_2654 = 1;
    (* src = "src/core.spade:142,28" *)
    logic[6:0] _e_2652;
    (* src = "src/core.spade:142,23" *)
    logic[7:0] _e_2651;
    (* src = "src/core.spade:142,12" *)
    logic _e_2649;
    localparam[31:0] _e_2658 = 32'd4194303;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26455;
    logic[31:0] _e_26454;
    (* src = "src/core.spade:142,9" *)
    logic[31:0] _e_2648;
    (* src = "src/core.spade:141,14" *)
    reg[31:0] \execctrl ;
    (* src = "src/core.spade:143,45" *)
    logic[31:0] _e_2664;
    localparam[6:0] _e_2671 = 2;
    (* src = "src/core.spade:144,28" *)
    logic[6:0] _e_2669;
    (* src = "src/core.spade:144,23" *)
    logic[7:0] _e_2668;
    (* src = "src/core.spade:144,12" *)
    logic _e_2666;
    localparam[31:0] _e_2675 = 32'd2039679;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26463;
    logic[31:0] _e_2673;
    (* src = "src/core.spade:144,9" *)
    logic[31:0] _e_2665;
    (* src = "src/core.spade:143,14" *)
    reg[31:0] \shiftctrl ;
    localparam[31:0] _e_2681 = 32'd0;
    localparam[6:0] _e_2688 = 3;
    (* src = "src/core.spade:146,28" *)
    logic[6:0] _e_2686;
    (* src = "src/core.spade:146,23" *)
    logic[7:0] _e_2685;
    (* src = "src/core.spade:146,12" *)
    logic _e_2683;
    localparam[31:0] _e_2692 = 32'd260046847;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26471;
    logic[31:0] _e_26470;
    (* src = "src/core.spade:146,9" *)
    logic[31:0] _e_2682;
    (* src = "src/core.spade:145,14" *)
    reg[31:0] \pinctrl ;
    localparam[31:0] _e_2698 = 32'd0;
    localparam[6:0] _e_2704 = 72;
    (* src = "src/core.spade:149,28" *)
    logic[6:0] _e_2703;
    (* src = "src/core.spade:149,23" *)
    logic[7:0] _e_2702;
    (* src = "src/core.spade:149,12" *)
    logic _e_2700;
    localparam[31:0] _e_2709 = 32'd16383;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26479;
    logic[31:0] _e_2707;
    (* src = "src/core.spade:149,9" *)
    logic[31:0] _e_2699;
    (* src = "src/core.spade:148,14" *)
    reg[31:0] \codectrl ;
    localparam[31:0] _e_2715 = 32'd79764919;
    localparam[6:0] _e_2721 = 80;
    (* src = "src/core.spade:153,28" *)
    logic[6:0] _e_2720;
    (* src = "src/core.spade:153,23" *)
    logic[7:0] _e_2719;
    (* src = "src/core.spade:153,12" *)
    logic _e_2717;
    (* src = "src/core.spade:153,9" *)
    logic[31:0] _e_2716;
    (* src = "src/core.spade:152,14" *)
    reg[31:0] \crcpoly ;
    localparam[6:0] _e_2732 = 68;
    (* src = "src/core.spade:157,41" *)
    logic[6:0] _e_2731;
    (* src = "src/core.spade:157,36" *)
    logic[7:0] _e_2730;
    (* src = "src/core.spade:157,25" *)
    logic _e_2728;
    (* src = "src/core.spade:157,60" *)
    logic[15:0] _e_2736;
    (* src = "src/core.spade:157,55" *)
    logic[16:0] _e_2735;
    (* src = "src/core.spade:157,85" *)
    logic[16:0] _e_2739;
    (* src = "src/core.spade:157,22" *)
    logic[16:0] \exec_write ;
    (* src = "src/core.spade:158,56" *)
    logic[16:0] _e_2744;
    (* src = "src/core.spade:160,13" *)
    logic[15:0] \i ;
    logic _e_6872;
    localparam[0:0] _e_6873 = 1;
    logic _e_6874;
    (* src = "src/core.spade:160,24" *)
    logic[16:0] _e_2749;
    logic _e_6876;
    (* src = "src/core.spade:161,24" *)
    logic _e_2754;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26486;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26487;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26485;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_2753;
    (* src = "src/core.spade:161,56" *)
    logic[16:0] _e_2758;
    (* src = "src/core.spade:161,21" *)
    logic[16:0] _e_2752;
    (* src = "src/core.spade:159,9" *)
    logic[16:0] _e_2745;
    (* src = "src/core.spade:158,14" *)
    reg[16:0] \exec_pending ;
    localparam[31:0] _e_2763 = 32'd4;
    (* src = "src/core.spade:167,19" *)
    logic \tx_link ;
    localparam[31:0] _e_2767 = 32'd5;
    (* src = "src/core.spade:168,27" *)
    logic[1:0] \tx_src ;
    (* src = "src/core.spade:170,24" *)
    logic[32:0] _e_2775;
    (* src = "src/core.spade:170,47" *)
    logic[32:0] _e_2778;
    (* src = "src/core.spade:170,9" *)
    logic[32:0] _e_2772;
    localparam[6:0] _e_2784 = 40;
    (* src = "src/core.spade:171,31" *)
    logic[6:0] _e_2783;
    (* src = "src/core.spade:171,26" *)
    logic[7:0] _e_2782;
    (* src = "src/core.spade:171,15" *)
    logic _e_2780;
    (* src = "src/core.spade:172,9" *)
    logic[32:0] _e_2787;
    (* src = "src/core.spade:174,9" *)
    logic[32:0] _e_2790;
    (* src = "src/core.spade:171,12" *)
    logic[32:0] _e_2779;
    (* src = "src/core.spade:169,19" *)
    logic[32:0] \tx_push ;
    (* src = "src/core.spade:176,73" *)
    logic _e_2798;
    (* src = "src/core.spade:176,14" *)
    logic[33:0] \tx ;
    (* src = "src/core.spade:177,64" *)
    logic[32:0] _e_2806;
    (* src = "src/core.spade:177,14" *)
    logic[33:0] \rx ;
    (* src = "src/core.spade:179,15" *)
    logic[166:0] \cfg ;
    (* src = "src/core.spade:189,18" *)
    logic[31:0] _e_2831;
    (* src = "src/core.spade:190,19" *)
    logic _e_2833;
    (* src = "src/core.spade:191,18" *)
    logic _e_2835;
    (* src = "src/core.spade:180,41" *)
    logic[125:0] _e_2822;
    (* src = "src/core.spade:180,18" *)
    logic[134:0] \sm_out ;
    localparam[6:0] _e_2839 = 48;
    localparam[6:0] _e_2842 = 2;
    (* src = "src/core.spade:194,40" *)
    logic[6:0] _e_2840;
    (* src = "src/core.spade:194,32" *)
    logic[6:0] \cfg_base_rd ;
    localparam[6:0] _e_2848 = 44;
    (* src = "src/core.spade:195,28" *)
    logic[6:0] _e_2847;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26494;
    (* src = "src/core.spade:196,9" *)
    logic[31:0] _e_2851;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26496;
    localparam[6:0] _e_2864 = 1;
    (* src = "src/core.spade:199,26" *)
    logic[6:0] _e_2862;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2860;
    localparam[6:0] _e_2872 = 2;
    (* src = "src/core.spade:201,26" *)
    logic[6:0] _e_2870;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2868;
    localparam[6:0] _e_2880 = 3;
    (* src = "src/core.spade:203,26" *)
    logic[6:0] _e_2878;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2876;
    localparam[6:0] _e_2887 = 64;
    (* src = "src/core.spade:205,26" *)
    logic[6:0] _e_2886;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26504;
    (* src = "src/core.spade:206,14" *)
    logic[7:0] _e_2891;
    logic[31:0] _e_2890;
    localparam[6:0] _e_2897 = 72;
    (* src = "src/core.spade:207,26" *)
    logic[6:0] _e_2896;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26506;
    localparam[6:0] _e_2905 = 80;
    (* src = "src/core.spade:209,26" *)
    logic[6:0] _e_2904;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26508;
    localparam[31:0] _e_2910 = 32'd0;
    (* src = "src/core.spade:209,12" *)
    logic[31:0] _e_2901;
    (* src = "src/core.spade:207,12" *)
    logic[31:0] _e_2893;
    (* src = "src/core.spade:205,12" *)
    logic[31:0] _e_2883;
    (* src = "src/core.spade:203,12" *)
    logic[31:0] _e_2875;
    (* src = "src/core.spade:201,12" *)
    logic[31:0] _e_2867;
    (* src = "src/core.spade:199,12" *)
    logic[31:0] _e_2859;
    (* src = "src/core.spade:197,12" *)
    logic[31:0] _e_2853;
    (* src = "src/core.spade:195,14" *)
    logic[31:0] \rd ;
    (* src = "src/core.spade:215,5" *)
    logic[397:0] _e_2912;
    assign \n7  = {5'b0, \n };
    assign _e_2625 = \n7  << _e_2627;
    (* src = "src/core.spade:138,29" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_0 (.self_i(_e_2624), .rhs_i(_e_2625), .output__(\cfg_base ));
    assign _e_2636 = {1'd1, \cfg_base };
    (* src = "src/core.spade:140,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_2636), .output__(_e_2634));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_2641;
    assign _e_26447 = \lhs  & \rhs ;
    assign _e_26446 = _e_26447;
    assign _e_2633 = _e_2634 ? _e_26446 : \clkdiv ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \clkdiv  <= _e_2632;
        end
        else begin
            \clkdiv  <= _e_2633;
        end
    end
    (* src = "src/core.spade:141,44" *)
    
    \ferisc::core::reset_execctrl  \reset_execctrl_0 (.output__(_e_2647));
    (* src = "src/core.spade:142,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_1 (.self_i(\cfg_base ), .rhs_i(_e_2654), .output__(_e_2652));
    assign _e_2651 = {1'd1, _e_2652};
    (* src = "src/core.spade:142,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_2651), .output__(_e_2649));
    assign lhs_n1 = \wr_data ;
    assign rhs_n1 = _e_2658;
    assign _e_26455 = lhs_n1 & rhs_n1;
    assign _e_26454 = _e_26455;
    assign _e_2648 = _e_2649 ? _e_26454 : \execctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \execctrl  <= _e_2647;
        end
        else begin
            \execctrl  <= _e_2648;
        end
    end
    (* src = "src/core.spade:143,45" *)
    
    \ferisc::core::reset_shiftctrl  \reset_shiftctrl_0 (.output__(_e_2664));
    (* src = "src/core.spade:144,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_2 (.self_i(\cfg_base ), .rhs_i(_e_2671), .output__(_e_2669));
    assign _e_2668 = {1'd1, _e_2669};
    (* src = "src/core.spade:144,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_2668), .output__(_e_2666));
    assign lhs_n2 = \wr_data ;
    assign rhs_n2 = _e_2675;
    assign _e_26463 = lhs_n2 & rhs_n2;
    assign _e_2673 = _e_26463;
    assign _e_2665 = _e_2666 ? _e_2673 : \shiftctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \shiftctrl  <= _e_2664;
        end
        else begin
            \shiftctrl  <= _e_2665;
        end
    end
    (* src = "src/core.spade:146,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_3 (.self_i(\cfg_base ), .rhs_i(_e_2688), .output__(_e_2686));
    assign _e_2685 = {1'd1, _e_2686};
    (* src = "src/core.spade:146,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_3 (.self_i(\wr_addr ), .rhs_i(_e_2685), .output__(_e_2683));
    assign lhs_n3 = \wr_data ;
    assign rhs_n3 = _e_2692;
    assign _e_26471 = lhs_n3 & rhs_n3;
    assign _e_26470 = _e_26471;
    assign _e_2682 = _e_2683 ? _e_26470 : \pinctrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pinctrl  <= _e_2681;
        end
        else begin
            \pinctrl  <= _e_2682;
        end
    end
    (* src = "src/core.spade:149,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_4 (.self_i(_e_2704), .rhs_i(\n7 ), .output__(_e_2703));
    assign _e_2702 = {1'd1, _e_2703};
    (* src = "src/core.spade:149,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_4 (.self_i(\wr_addr ), .rhs_i(_e_2702), .output__(_e_2700));
    assign lhs_n4 = \wr_data ;
    assign rhs_n4 = _e_2709;
    assign _e_26479 = lhs_n4 & rhs_n4;
    assign _e_2707 = _e_26479;
    assign _e_2699 = _e_2700 ? _e_2707 : \codectrl ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \codectrl  <= _e_2698;
        end
        else begin
            \codectrl  <= _e_2699;
        end
    end
    (* src = "src/core.spade:153,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_5 (.self_i(_e_2721), .rhs_i(\n7 ), .output__(_e_2720));
    assign _e_2719 = {1'd1, _e_2720};
    (* src = "src/core.spade:153,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_5 (.self_i(\wr_addr ), .rhs_i(_e_2719), .output__(_e_2717));
    assign _e_2716 = _e_2717 ? \wr_data  : \crcpoly ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crcpoly  <= _e_2715;
        end
        else begin
            \crcpoly  <= _e_2716;
        end
    end
    (* src = "src/core.spade:157,41" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_6 (.self_i(_e_2732), .rhs_i(\n7 ), .output__(_e_2731));
    assign _e_2730 = {1'd1, _e_2731};
    (* src = "src/core.spade:157,25" *)
    
    \std::option::impl#42::eq[2230]  \eq_6 (.self_i(\wr_addr ), .rhs_i(_e_2730), .output__(_e_2728));
    assign _e_2736 = \wr_data [15:0];
    assign _e_2735 = {1'd1, _e_2736};
    assign _e_2739 = {1'd0, 16'bX};
    assign \exec_write  = _e_2728 ? _e_2735 : _e_2739;
    assign _e_2744 = {1'd0, 16'bX};
    assign \i  = \exec_write [15:0];
    assign _e_6872 = \exec_write [16] == 1'd1;
    assign _e_6874 = _e_6872 && _e_6873;
    assign _e_2749 = {1'd1, \i };
    assign _e_6876 = \exec_write [16] == 1'd0;
    assign _e_2754 = \sm_out [3];
    assign _e_26486 = {_e_2754};
    assign _e_26487 = {\restart };
    assign _e_26485 = _e_26486 | _e_26487;
    assign _e_2753 = _e_26485;
    assign _e_2758 = {1'd0, 16'bX};
    assign _e_2752 = _e_2753 ? _e_2758 : \exec_pending ;
    always_comb begin
        priority casez ({_e_6874, _e_6876})
            2'b1?: _e_2745 = _e_2749;
            2'b01: _e_2745 = _e_2752;
            2'b?: _e_2745 = 17'dx;
        endcase
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \exec_pending  <= _e_2744;
        end
        else begin
            \exec_pending  <= _e_2745;
        end
    end
    (* src = "src/core.spade:167,19" *)
    
    \ferisc::core::flag  \flag_0 (.v_i(\shiftctrl ), .b_i(_e_2763), .output__(\tx_link ));
    (* src = "src/core.spade:168,27" *)
    
    \ferisc::core::field[2264]  \field_0 (.v_i(\shiftctrl ), .lsb_i(_e_2767), .output__(\tx_src ));
    assign _e_2775 = {1'd1, \wr_data };
    assign _e_2778 = {1'd0, 32'bX};
    assign _e_2772 = \link_take  ? _e_2775 : _e_2778;
    (* src = "src/core.spade:171,31" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_7 (.self_i(_e_2784), .rhs_i(\n7 ), .output__(_e_2783));
    assign _e_2782 = {1'd1, _e_2783};
    (* src = "src/core.spade:171,15" *)
    
    \std::option::impl#42::eq[2230]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_2782), .output__(_e_2780));
    assign _e_2787 = {1'd1, \wr_data };
    assign _e_2790 = {1'd0, 32'bX};
    assign _e_2779 = _e_2780 ? _e_2787 : _e_2790;
    assign \tx_push  = \tx_link  ? _e_2772 : _e_2779;
    assign _e_2798 = \sm_out [53];
    (* src = "src/core.spade:176,14" *)
    
    \ferisc::fifo::fifo_held[2265]  \fifo_held_0 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(\tx_push ), .pop_i(_e_2798), .output__(\tx ));
    assign _e_2806 = \sm_out [52:20];
    (* src = "src/core.spade:177,14" *)
    
    \ferisc::fifo::fifo_held[2265]  \fifo_held_1 (.clk_i(\clk ), .rst_i(\rst ), .depth_i(\depth ), .flush_i(\restart ), .push_i(_e_2806), .pop_i(\rx_pop ), .output__(\rx ));
    (* src = "src/core.spade:179,15" *)
    
    \ferisc::core::decode_config  \decode_config_0 (.clkdiv_i(\clkdiv ), .execctrl_i(\execctrl ), .shiftctrl_i(\shiftctrl ), .pinctrl_i(\pinctrl ), .codectrl_i(\codectrl ), .crcpoly_i(\crcpoly ), .output__(\cfg ));
    assign _e_2831 = \tx [33:2];
    assign _e_2833 = \tx [1];
    assign _e_2835 = \rx [0];
    assign _e_2822 = {\time , \enable , \restart , \fetched , \hold , \exec_pending , \in_vec , \irq , _e_2831, _e_2833, _e_2835};
    (* src = "src/core.spade:180,18" *)
    
    \ferisc::sm::sm  \sm_0 (.clk_i(\clk ), .rst_i(\rst ), .cfg_i(\cfg ), .i_i(_e_2822), .output__(\sm_out ));
    assign _e_2840 = \n7  << _e_2842;
    (* src = "src/core.spade:194,32" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_8 (.self_i(_e_2839), .rhs_i(_e_2840), .output__(\cfg_base_rd ));
    (* src = "src/core.spade:195,28" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_9 (.self_i(_e_2848), .rhs_i(\n7 ), .output__(_e_2847));
    assign _e_26494 = \rd_addr  == _e_2847;
    (* src = "src/core.spade:196,9" *)
    
    \ferisc::core::rx_word  \rx_word_0 (.f_i(\rx ), .output__(_e_2851));
    assign _e_26496 = \rd_addr  == \cfg_base_rd ;
    (* src = "src/core.spade:199,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_10 (.self_i(\cfg_base_rd ), .rhs_i(_e_2864), .output__(_e_2862));
    assign _e_2860 = \rd_addr  == _e_2862;
    (* src = "src/core.spade:201,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_11 (.self_i(\cfg_base_rd ), .rhs_i(_e_2872), .output__(_e_2870));
    assign _e_2868 = \rd_addr  == _e_2870;
    (* src = "src/core.spade:203,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_12 (.self_i(\cfg_base_rd ), .rhs_i(_e_2880), .output__(_e_2878));
    assign _e_2876 = \rd_addr  == _e_2878;
    (* src = "src/core.spade:205,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_13 (.self_i(_e_2887), .rhs_i(\n7 ), .output__(_e_2886));
    assign _e_26504 = \rd_addr  == _e_2886;
    assign _e_2891 = \sm_out [133:126];
    assign _e_2890 = {24'b0, _e_2891};
    (* src = "src/core.spade:207,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_14 (.self_i(_e_2897), .rhs_i(\n7 ), .output__(_e_2896));
    assign _e_26506 = \rd_addr  == _e_2896;
    (* src = "src/core.spade:209,26" *)
    
    \core::ops::impl#79::wrapping_add[2204]  \wrapping_add_15 (.self_i(_e_2905), .rhs_i(\n7 ), .output__(_e_2904));
    assign _e_26508 = \rd_addr  == _e_2904;
    assign _e_2901 = _e_26508 ? \crcpoly  : _e_2910;
    assign _e_2893 = _e_26506 ? \codectrl  : _e_2901;
    assign _e_2883 = _e_26504 ? _e_2890 : _e_2893;
    assign _e_2875 = _e_2876 ? \pinctrl  : _e_2883;
    assign _e_2867 = _e_2868 ? \shiftctrl  : _e_2875;
    assign _e_2859 = _e_2860 ? \execctrl  : _e_2867;
    assign _e_2853 = _e_26496 ? \clkdiv  : _e_2859;
    assign \rd  = _e_26494 ? _e_2851 : _e_2853;
    assign _e_2912 = {\sm_out , \tx , \rx , \clkdiv , \execctrl , \shiftctrl , \pinctrl , \codectrl , \rd , \tx_link , \tx_src };
    assign output__ = _e_2912;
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
    logic[15:0] _e_26512;
    logic[15:0] _e_2928;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26519;
    logic[15:0] _e_26518;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26527;
    logic[15:0] _e_2930;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26535;
    logic[15:0] _e_26534;
    assign \bits  = \mask ;
    assign _e_26512 = ~\bits ;
    assign _e_2928 = _e_26512;
    assign \lhs  = \v ;
    assign \rhs  = _e_2928;
    assign _e_26519 = \lhs  & \rhs ;
    assign _e_26518 = _e_26519;
    assign lhs_n1 = \val ;
    assign rhs_n1 = \mask ;
    assign _e_26527 = lhs_n1 & rhs_n1;
    assign _e_2930 = _e_26527;
    assign lhs_n2 = _e_26518;
    assign rhs_n2 = _e_2930;
    assign _e_26535 = lhs_n2 | rhs_n2;
    assign _e_26534 = _e_26535;
    assign output__ = _e_26534;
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
    logic[15:0] _e_26543;
    logic[15:0] _e_2935;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26551;
    logic[15:0] _e_26550;
    logic[15:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_26558;
    logic[15:0] _e_2943;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26565;
    logic[15:0] _e_26564;
    logic[15:0] lhs_n3;
    logic[15:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_26573;
    logic[15:0] _e_2945;
    logic[15:0] lhs_n4;
    logic[15:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_26581;
    logic[15:0] _e_26580;
    (* src = "src/core.spade:234,5" *)
    logic[31:0] _e_2934;
    assign \lhs  = \lo_mask ;
    assign \rhs  = \hi_mask ;
    assign _e_26543 = \lhs  | \rhs ;
    assign _e_2935 = _e_26543;
    assign lhs_n1 = \lo_val ;
    assign rhs_n1 = \lo_mask ;
    assign _e_26551 = lhs_n1 & rhs_n1;
    assign _e_26550 = _e_26551;
    assign \bits  = \hi_mask ;
    assign _e_26558 = ~\bits ;
    assign _e_2943 = _e_26558;
    assign lhs_n2 = _e_26550;
    assign rhs_n2 = _e_2943;
    assign _e_26565 = lhs_n2 & rhs_n2;
    assign _e_26564 = _e_26565;
    assign lhs_n3 = \hi_val ;
    assign rhs_n3 = \hi_mask ;
    assign _e_26573 = lhs_n3 & rhs_n3;
    assign _e_2945 = _e_26573;
    assign lhs_n4 = _e_26564;
    assign rhs_n4 = _e_2945;
    assign _e_26581 = lhs_n4 | rhs_n4;
    assign _e_26580 = _e_26581;
    assign _e_2934 = {_e_2935, _e_26580};
    assign output__ = _e_2934;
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
    localparam[31:0] _e_2953 = 32'd1;
    (* src = "src/core.spade:238,12" *)
    logic[31:0] _e_2952;
    localparam[31:0] _e_2956 = 32'd0;
    (* src = "src/core.spade:238,5" *)
    logic[31:0] _e_2949;
    assign _e_2952 = _e_2953 << \s ;
    assign _e_2949 = \v  ? _e_2952 : _e_2956;
    assign output__ = _e_2949;
endmodule


module \ferisc::core::rx_word  (
        input[33:0] f_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::core::rx_word )
    logic[33:0] \f ;
    assign \f  = f_i;
    (* src = "src/core.spade:242,8" *)
    logic _e_2959;
    localparam[31:0] _e_2962 = 32'd0;
    (* src = "src/core.spade:242,32" *)
    logic[31:0] _e_2964;
    (* src = "src/core.spade:242,5" *)
    logic[31:0] _e_2958;
    assign _e_2959 = \f [1];
    assign _e_2964 = \f [33:2];
    assign _e_2958 = _e_2959 ? _e_2962 : _e_2964;
    assign output__ = _e_2958;
endmodule


module \ferisc::core::link_from  (
        input[397:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link_from )
    logic[397:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core.spade:247,5" *)
    logic _e_2968;
    (* src = "src/core.spade:247,18" *)
    logic[1:0] _e_2971;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_2970;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26590;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26591;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26589;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26588;
    assign _e_2968 = \s [2];
    assign _e_2971 = \s [1:0];
    assign _e_2970 = _e_2971 == \m ;
    assign _e_26590 = {_e_2968};
    assign _e_26591 = {_e_2970};
    assign _e_26589 = _e_26590 & _e_26591;
    assign _e_26588 = _e_26589;
    assign output__ = _e_26588;
endmodule


module \ferisc::core::link_room  (
        input[397:0] s_i,
        input[1:0] m_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::link_room )
    logic[397:0] \s ;
    assign \s  = s_i;
    logic[1:0] \m ;
    assign \m  = m_i;
    (* src = "src/core.spade:252,6" *)
    logic _e_2977;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26600;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26599;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26598;
    (* src = "src/core.spade:252,26" *)
    logic[33:0] _e_2982;
    (* src = "src/core.spade:252,26" *)
    logic _e_2981;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26608;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26607;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_2980;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26616;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26617;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26615;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_2975;
    (* src = "src/core.spade:252,6" *)
    
    \ferisc::core::link_from  \link_from_0 (.s_i(\s ), .m_i(\m ), .output__(_e_2977));
    assign _e_26600 = {_e_2977};
    assign _e_26599 = ~_e_26600;
    assign _e_26598 = _e_26599;
    assign _e_2982 = \s [262:229];
    assign _e_2981 = _e_2982[0];
    assign _e_26608 = {_e_2981};
    assign _e_26607 = ~_e_26608;
    assign _e_2980 = _e_26607;
    assign _e_26616 = {_e_26598};
    assign _e_26617 = {_e_2980};
    assign _e_26615 = _e_26616 | _e_26617;
    assign _e_2975 = _e_26615;
    assign output__ = _e_2975;
endmodule


module \ferisc::core::rx_link  (
        input[1:0] m_i,
        input turn_i,
        input[33:0] rx_i,
        input[397:0] s0_i,
        input[397:0] s1_i,
        input[397:0] s2_i,
        input[397:0] s3_i,
        output[1:0] output__
    );
    `COCOTB_CODE( ferisc::core::rx_link )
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
    (* src = "src/core.spade:268,18" *)
    logic _e_2988;
    (* src = "src/core.spade:268,38" *)
    logic _e_2991;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26626;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26627;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26625;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26624;
    (* src = "src/core.spade:268,58" *)
    logic _e_2994;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26636;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26637;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26635;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26634;
    (* src = "src/core.spade:268,78" *)
    logic _e_2997;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26646;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26647;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26645;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \linked ;
    (* src = "src/core.spade:269,16" *)
    logic _e_3004;
    (* src = "src/core.spade:269,36" *)
    logic _e_3007;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26656;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26657;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26655;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3003;
    (* src = "src/core.spade:269,56" *)
    logic _e_3010;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26666;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26667;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26665;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3002;
    (* src = "src/core.spade:269,76" *)
    logic _e_3013;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26676;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26677;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26675;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \room ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26686;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26687;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26685;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3021;
    (* src = "src/core.spade:270,46" *)
    logic _e_3025;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_26696;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26695;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_26694;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26704;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26705;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26703;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26702;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26714;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26715;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26713;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26712;
    (* src = "src/core.spade:270,5" *)
    logic[1:0] _e_3017;
    (* src = "src/core.spade:268,18" *)
    
    \ferisc::core::link_from  \link_from_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_2988));
    (* src = "src/core.spade:268,38" *)
    
    \ferisc::core::link_from  \link_from_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_2991));
    assign _e_26626 = {_e_2988};
    assign _e_26627 = {_e_2991};
    assign _e_26625 = _e_26626 | _e_26627;
    assign _e_26624 = _e_26625;
    (* src = "src/core.spade:268,58" *)
    
    \ferisc::core::link_from  \link_from_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_2994));
    assign _e_26636 = {_e_26624};
    assign _e_26637 = {_e_2994};
    assign _e_26635 = _e_26636 | _e_26637;
    assign _e_26634 = _e_26635;
    (* src = "src/core.spade:268,78" *)
    
    \ferisc::core::link_from  \link_from_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_2997));
    assign _e_26646 = {_e_26634};
    assign _e_26647 = {_e_2997};
    assign _e_26645 = _e_26646 | _e_26647;
    assign \linked  = _e_26645;
    (* src = "src/core.spade:269,16" *)
    
    \ferisc::core::link_room  \link_room_0 (.s_i(\s0 ), .m_i(\m ), .output__(_e_3004));
    (* src = "src/core.spade:269,36" *)
    
    \ferisc::core::link_room  \link_room_1 (.s_i(\s1 ), .m_i(\m ), .output__(_e_3007));
    assign _e_26656 = {_e_3004};
    assign _e_26657 = {_e_3007};
    assign _e_26655 = _e_26656 & _e_26657;
    assign _e_3003 = _e_26655;
    (* src = "src/core.spade:269,56" *)
    
    \ferisc::core::link_room  \link_room_2 (.s_i(\s2 ), .m_i(\m ), .output__(_e_3010));
    assign _e_26666 = {_e_3003};
    assign _e_26667 = {_e_3010};
    assign _e_26665 = _e_26666 & _e_26667;
    assign _e_3002 = _e_26665;
    (* src = "src/core.spade:269,76" *)
    
    \ferisc::core::link_room  \link_room_3 (.s_i(\s3 ), .m_i(\m ), .output__(_e_3013));
    assign _e_26676 = {_e_3002};
    assign _e_26677 = {_e_3013};
    assign _e_26675 = _e_26676 & _e_26677;
    assign \room  = _e_26675;
    assign _e_26686 = {\turn };
    assign _e_26687 = {\linked };
    assign _e_26685 = _e_26686 & _e_26687;
    assign _e_3021 = _e_26685;
    assign _e_3025 = \rx [1];
    assign _e_26696 = {_e_3025};
    assign _e_26695 = ~_e_26696;
    assign _e_26694 = _e_26695;
    assign _e_26704 = {_e_3021};
    assign _e_26705 = {_e_26694};
    assign _e_26703 = _e_26704 & _e_26705;
    assign _e_26702 = _e_26703;
    assign _e_26714 = {_e_26702};
    assign _e_26715 = {\room };
    assign _e_26713 = _e_26714 & _e_26715;
    assign _e_26712 = _e_26713;
    assign _e_3017 = {\linked , _e_26712};
    assign output__ = _e_3017;
endmodule


module \ferisc::core::tx_link_take  (
        input[397:0] s_i,
        input[1:0] l0_i,
        input[1:0] l1_i,
        input[1:0] l2_i,
        input[1:0] l3_i,
        output output__
    );
    `COCOTB_CODE( ferisc::core::tx_link_take )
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
    (* src = "src/core.spade:276,5" *)
    logic _e_3030;
    (* src = "src/core.spade:276,24" *)
    logic[1:0] \_ ;
    localparam[1:0] _e_6624 = 0;
    logic _e_6623;
    (* src = "src/core.spade:276,40" *)
    logic _e_3036;
    localparam[1:0] _e_6626 = 1;
    logic _e_6625;
    (* src = "src/core.spade:276,54" *)
    logic _e_3039;
    localparam[1:0] _e_6628 = 2;
    logic _e_6627;
    (* src = "src/core.spade:276,68" *)
    logic _e_3042;
    localparam[0:0] _e_6629 = 1;
    (* src = "src/core.spade:276,82" *)
    logic _e_3045;
    (* src = "src/core.spade:276,18" *)
    logic _e_3032;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26724;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26725;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26723;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3029;
    assign _e_3030 = \s [2];
    assign \_  = \s [1:0];
    assign _e_6623 = \_  == _e_6624;
    assign _e_3036 = \l0 [0];
    assign _e_6625 = \_  == _e_6626;
    assign _e_3039 = \l1 [0];
    assign _e_6627 = \_  == _e_6628;
    assign _e_3042 = \l2 [0];
    assign _e_3045 = \l3 [0];
    always_comb begin
        priority casez ({_e_6623, _e_6625, _e_6627, _e_6629})
            4'b1???: _e_3032 = _e_3036;
            4'b01??: _e_3032 = _e_3039;
            4'b001?: _e_3032 = _e_3042;
            4'b0001: _e_3032 = _e_3045;
            4'b?: _e_3032 = 1'dx;
        endcase
    end
    assign _e_26724 = {_e_3030};
    assign _e_26725 = {_e_3032};
    assign _e_26723 = _e_26724 & _e_26725;
    assign _e_3029 = _e_26723;
    assign output__ = _e_3029;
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
    (* src = "src/core.spade:282,8" *)
    logic _e_3049;
    (* src = "src/core.spade:282,19" *)
    logic _e_3052;
    (* src = "src/core.spade:282,5" *)
    logic _e_3048;
    assign _e_3049 = \l [1];
    assign _e_3052 = \l [0];
    assign _e_3048 = _e_3049 ? _e_3052 : \host_pop ;
    assign output__ = _e_3048;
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
    logic[31:0] _e_3060;
    (* src = "src/core.spade:286,6" *)
    logic[31:0] _e_3059;
    localparam[31:0] _e_3063 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26735;
    logic[31:0] _e_3058;
    localparam[31:0] _e_3064 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_26740;
    assign _e_3060 = {28'b0, \v };
    assign _e_3059 = _e_3060 >> \i ;
    assign \lhs  = _e_3059;
    assign \rhs  = _e_3063;
    assign _e_26735 = \lhs  & \rhs ;
    assign _e_3058 = _e_26735;
    assign _e_26740 = _e_3058 == _e_3064;
    assign output__ = _e_26740;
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
    (* src = "src/core.spade:300,17" *)
    logic[39:0] \write ;
    (* src = "src/core.spade:301,33" *)
    logic[38:0] _e_3073;
    (* src = "src/core.spade:301,38" *)
    logic[6:0] \a ;
    (* src = "src/core.spade:301,38" *)
    logic[31:0] \_ ;
    logic _e_6631;
    localparam[0:0] _e_6633 = 1;
    localparam[0:0] _e_6634 = 1;
    logic _e_6635;
    logic _e_6636;
    (* src = "src/core.spade:301,49" *)
    logic[7:0] _e_3075;
    logic _e_6638;
    (* src = "src/core.spade:301,66" *)
    logic[7:0] _e_3078;
    (* src = "src/core.spade:301,19" *)
    logic[7:0] \wr_addr ;
    (* src = "src/core.spade:302,33" *)
    logic[38:0] _e_3084;
    (* src = "src/core.spade:302,38" *)
    logic[6:0] __n1;
    (* src = "src/core.spade:302,38" *)
    logic[31:0] \d ;
    logic _e_6640;
    localparam[0:0] _e_6642 = 1;
    localparam[0:0] _e_6643 = 1;
    logic _e_6644;
    logic _e_6645;
    logic _e_6647;
    localparam[31:0] _e_3088 = 32'd0;
    (* src = "src/core.spade:302,19" *)
    logic[31:0] \wr_data ;
    localparam[31:0] _e_3093 = 32'd0;
    (* src = "src/core.spade:311,28" *)
    logic[6:0] _e_3098;
    (* src = "src/core.spade:311,23" *)
    logic[7:0] _e_3097;
    (* src = "src/core.spade:311,12" *)
    logic _e_3095;
    localparam[31:0] _e_3102 = 32'd1;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_26745;
    logic[31:0] _e_26744;
    (* src = "src/core.spade:311,9" *)
    logic[31:0] _e_3094;
    (* src = "src/core.spade:310,14" *)
    reg[31:0] \host_cfg ;
    localparam[31:0] _e_3107 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \quad ;
    (* src = "src/core.spade:314,44" *)
    logic[7:0] _e_3112;
    (* src = "src/core.spade:315,28" *)
    logic[6:0] _e_3117;
    (* src = "src/core.spade:315,23" *)
    logic[7:0] _e_3116;
    (* src = "src/core.spade:315,12" *)
    logic _e_3114;
    (* src = "src/core.spade:315,48" *)
    logic[7:0] _e_3119;
    (* src = "src/core.spade:315,9" *)
    logic[7:0] _e_3113;
    (* src = "src/core.spade:314,14" *)
    reg[7:0] \imem_page ;
    (* src = "src/core.spade:316,25" *)
    logic[2:0] \page ;
    localparam[7:0] _e_3129 = 4;
    (* src = "src/core.spade:317,36" *)
    logic[7:0] _e_3127;
    (* src = "src/core.spade:317,30" *)
    logic[3:0] \imem_mask ;
    localparam[31:0] _e_3134 = 32'd0;
    (* src = "src/core.spade:318,29" *)
    logic _e_3132;
    localparam[1:0] _e_3136 = 0;
    localparam[31:0] _e_3140 = 32'd1;
    (* src = "src/core.spade:319,17" *)
    logic _e_3138;
    localparam[1:0] _e_3142 = 1;
    localparam[31:0] _e_3146 = 32'd2;
    (* src = "src/core.spade:320,17" *)
    logic _e_3144;
    localparam[1:0] _e_3148 = 2;
    localparam[31:0] _e_3152 = 32'd3;
    (* src = "src/core.spade:321,17" *)
    logic _e_3150;
    localparam[1:0] _e_3154 = 3;
    localparam[1:0] _e_3156 = 0;
    (* src = "src/core.spade:321,14" *)
    logic[1:0] _e_3149;
    (* src = "src/core.spade:320,14" *)
    logic[1:0] _e_3143;
    (* src = "src/core.spade:319,14" *)
    logic[1:0] _e_3137;
    (* src = "src/core.spade:318,26" *)
    logic[1:0] \rd_sm ;
    (* src = "src/core.spade:323,35" *)
    logic[6:0] a_n1;
    logic _e_6649;
    localparam[0:0] _e_6650 = 1;
    logic _e_6651;
    localparam[6:0] _e_3164 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_26752;
    logic _e_6653;
    localparam[0:0] _e_3166 = 0;
    (* src = "src/core.spade:323,19" *)
    logic \imem_wr ;
    (* src = "src/core.spade:324,30" *)
    logic[7:0] _e_3169;
    (* src = "src/core.spade:324,46" *)
    logic[6:0] a_n2;
    logic _e_6655;
    localparam[0:0] _e_6656 = 1;
    logic _e_6657;
    localparam[6:0] _e_3176 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_3174;
    (* src = "src/core.spade:324,71" *)
    logic[7:0] _e_3178;
    (* src = "src/core.spade:324,88" *)
    logic[7:0] _e_3181;
    (* src = "src/core.spade:324,57" *)
    logic[7:0] _e_3173;
    logic _e_6659;
    (* src = "src/core.spade:324,104" *)
    logic[7:0] _e_3183;
    (* src = "src/core.spade:324,24" *)
    logic[7:0] \imem_rd_addr ;
    (* src = "src/core.spade:326,9" *)
    logic[6:0] a_n3;
    logic _e_6661;
    localparam[0:0] _e_6662 = 1;
    logic _e_6663;
    (* src = "src/core.spade:326,32" *)
    logic[4:0] _e_3191;
    (* src = "src/core.spade:326,20" *)
    logic[7:0] _e_3189;
    logic _e_6665;
    localparam[6:0] _e_3199 = 0;
    (* src = "src/core.spade:327,55" *)
    logic[6:0] _e_3197;
    (* src = "src/core.spade:327,29" *)
    logic[4:0] _e_3196;
    (* src = "src/core.spade:327,17" *)
    logic[7:0] _e_3194;
    (* src = "src/core.spade:325,35" *)
    logic[7:0] \host_imem_addr ;
    (* src = "src/core.spade:329,31" *)
    logic[15:0] \host_data ;
    localparam[31:0] _e_3209 = 32'd0;
    (* src = "src/core.spade:330,28" *)
    logic _e_3207;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26758;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26759;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26757;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3205;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n2;
    logic _e_26771;
    localparam[0:0] _e_26772 = 1;
    logic _e_26773;
    localparam[0:0] _e_26768 = 1;
    logic _e_26774;
    localparam[0:0] _e_26770 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3211;
    localparam[1:0] _e_3215 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3213;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26784;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26785;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26783;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3210;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26794;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26795;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26793;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use0 ;
    localparam[31:0] _e_3222 = 32'd1;
    (* src = "src/core.spade:331,28" *)
    logic _e_3220;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26804;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26805;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26803;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26802;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n3;
    logic _e_26817;
    localparam[0:0] _e_26818 = 1;
    logic _e_26819;
    localparam[0:0] _e_26814 = 1;
    logic _e_26820;
    localparam[0:0] _e_26816 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3224;
    localparam[1:0] _e_3228 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3226;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26830;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26831;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26829;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3223;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26840;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26841;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26839;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use1 ;
    localparam[31:0] _e_3235 = 32'd2;
    (* src = "src/core.spade:332,28" *)
    logic _e_3233;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26850;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26851;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26849;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26848;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n4;
    logic _e_26863;
    localparam[0:0] _e_26864 = 1;
    logic _e_26865;
    localparam[0:0] _e_26860 = 1;
    logic _e_26866;
    localparam[0:0] _e_26862 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26858;
    localparam[1:0] _e_3241 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3239;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26876;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26877;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26875;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3236;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26886;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26887;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26885;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use2 ;
    localparam[31:0] _e_3248 = 32'd3;
    (* src = "src/core.spade:333,28" *)
    logic _e_3246;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26896;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26897;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26895;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26894;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n5;
    logic _e_26909;
    localparam[0:0] _e_26910 = 1;
    logic _e_26911;
    localparam[0:0] _e_26906 = 1;
    logic _e_26912;
    localparam[0:0] _e_26908 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3250;
    localparam[1:0] _e_3254 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3252;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26922;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26923;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26921;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3249;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_26932;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_26933;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_26931;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \use3 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26942;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26943;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26941;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26940;
    (* src = "src/core.spade:334,80" *)
    logic[134:0] _e_3267;
    (* src = "src/core.spade:334,80" *)
    logic[7:0] _e_3266;
    (* src = "src/core.spade:334,46" *)
    logic[7:0] _e_3261;
    (* src = "src/core.spade:334,14" *)
    logic[15:0] \q0 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26952;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26953;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26951;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3273;
    (* src = "src/core.spade:335,80" *)
    logic[134:0] _e_3282;
    (* src = "src/core.spade:335,80" *)
    logic[7:0] _e_3281;
    (* src = "src/core.spade:335,46" *)
    logic[7:0] _e_3276;
    (* src = "src/core.spade:335,14" *)
    logic[15:0] \q1 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26962;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26963;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26961;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26960;
    (* src = "src/core.spade:336,80" *)
    logic[134:0] _e_3297;
    (* src = "src/core.spade:336,80" *)
    logic[7:0] _e_3296;
    (* src = "src/core.spade:336,46" *)
    logic[7:0] _e_3291;
    (* src = "src/core.spade:336,14" *)
    logic[15:0] \q2 ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_26972;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_26973;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_26971;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3303;
    (* src = "src/core.spade:337,80" *)
    logic[134:0] _e_3312;
    (* src = "src/core.spade:337,80" *)
    logic[7:0] _e_3311;
    (* src = "src/core.spade:337,46" *)
    logic[7:0] _e_3306;
    (* src = "src/core.spade:337,14" *)
    logic[15:0] \q3 ;
    localparam[0:0] _e_3319 = 1;
    (* src = "src/core.spade:340,14" *)
    reg \hold0 ;
    localparam[0:0] _e_3324 = 1;
    (* src = "src/core.spade:341,14" *)
    reg \hold1 ;
    localparam[0:0] _e_3329 = 1;
    (* src = "src/core.spade:342,14" *)
    reg \hold2 ;
    localparam[0:0] _e_3334 = 1;
    (* src = "src/core.spade:343,14" *)
    reg \hold3 ;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[6:0] __n6;
    logic _e_26985;
    localparam[0:0] _e_26986 = 1;
    logic _e_26987;
    localparam[0:0] _e_26982 = 1;
    logic _e_26988;
    localparam[0:0] _e_26984 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_3339;
    (* src = "src/core.spade:344,32" *)
    logic[1:0] _e_3338;
    (* src = "src/core.spade:344,14" *)
    reg[1:0] __n7;
    localparam[1:0] _e_6667 = 0;
    logic _e_6666;
    localparam[1:0] _e_6669 = 1;
    logic _e_6668;
    localparam[1:0] _e_6671 = 2;
    logic _e_6670;
    localparam[0:0] _e_6672 = 1;
    (* src = "src/core.spade:345,34" *)
    logic[15:0] \imem_rd_data ;
    localparam[31:0] _e_3359 = 32'd0;
    localparam[31:0] _e_3362 = 32'd1;
    (* src = "src/core.spade:348,48" *)
    logic[31:0] _e_3360;
    (* src = "src/core.spade:348,14" *)
    reg[31:0] \time ;
    (* src = "src/core.spade:350,38" *)
    logic[6:0] _e_3366;
    (* src = "src/core.spade:350,33" *)
    logic[7:0] _e_3365;
    (* src = "src/core.spade:350,22" *)
    logic \ctrl_write ;
    localparam[31:0] _e_3374 = 32'd4;
    (* src = "src/core.spade:351,50" *)
    logic[31:0] _e_3372;
    (* src = "src/core.spade:351,44" *)
    logic[3:0] _e_3371;
    localparam[3:0] _e_3376 = 0;
    (* src = "src/core.spade:351,28" *)
    logic[3:0] \restart ;
    localparam[3:0] _e_3381 = 0;
    (* src = "src/core.spade:353,25" *)
    logic[3:0] _e_3385;
    (* src = "src/core.spade:353,9" *)
    logic[3:0] _e_3382;
    (* src = "src/core.spade:352,14" *)
    reg[3:0] \enable ;
    (* src = "src/core.spade:357,34" *)
    logic[7:0] _e_3392;
    (* src = "src/core.spade:357,48" *)
    logic[7:0] _e_3394;
    (* src = "src/core.spade:357,18" *)
    logic[7:0] \popped ;
    localparam[1:0] _e_3400 = 0;
    localparam[1:0] _e_3404 = 1;
    (* src = "src/core.spade:370,57" *)
    logic[2:0] _e_3402;
    (* src = "src/core.spade:370,51" *)
    logic[1:0] _e_3401;
    (* src = "src/core.spade:370,14" *)
    reg[1:0] __n8;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[38:0] __n9;
    logic _e_26999;
    localparam[0:0] _e_27000 = 1;
    logic _e_27001;
    localparam[0:0] _e_26996 = 1;
    logic _e_27002;
    localparam[0:0] _e_26998 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_26994;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27010;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27009;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \link_free ;
    localparam[1:0] _e_3410 = 0;
    localparam[1:0] _e_3415 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3413;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27020;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27021;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27019;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3411;
    (* src = "src/core.spade:372,58" *)
    logic[33:0] _e_3416;
    (* src = "src/core.spade:372,14" *)
    logic[1:0] \l0 ;
    localparam[1:0] _e_3424 = 1;
    localparam[1:0] _e_3429 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3427;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27032;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27033;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27031;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3425;
    (* src = "src/core.spade:373,58" *)
    logic[33:0] _e_3430;
    (* src = "src/core.spade:373,14" *)
    logic[1:0] \l1 ;
    localparam[1:0] _e_3438 = 2;
    localparam[1:0] _e_3443 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27040;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27044;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27045;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27043;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3439;
    (* src = "src/core.spade:374,58" *)
    logic[33:0] _e_3444;
    (* src = "src/core.spade:374,14" *)
    logic[1:0] \l2 ;
    localparam[1:0] _e_3452 = 3;
    localparam[1:0] _e_3457 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3455;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27056;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27057;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27055;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27054;
    (* src = "src/core.spade:375,58" *)
    logic[33:0] _e_3458;
    (* src = "src/core.spade:375,14" *)
    logic[1:0] \l3 ;
    localparam[1:0] _e_6674 = 0;
    logic _e_6673;
    (* src = "src/core.spade:376,44" *)
    logic[33:0] _e_3469;
    (* src = "src/core.spade:376,44" *)
    logic[31:0] _e_3468;
    localparam[1:0] _e_6676 = 1;
    logic _e_6675;
    (* src = "src/core.spade:376,61" *)
    logic[33:0] _e_3473;
    (* src = "src/core.spade:376,61" *)
    logic[31:0] _e_3472;
    localparam[1:0] _e_6678 = 2;
    logic _e_6677;
    (* src = "src/core.spade:376,78" *)
    logic[33:0] _e_3477;
    (* src = "src/core.spade:376,78" *)
    logic[31:0] _e_3476;
    localparam[0:0] _e_6679 = 1;
    (* src = "src/core.spade:376,95" *)
    logic[33:0] _e_3481;
    (* src = "src/core.spade:376,95" *)
    logic[31:0] _e_3480;
    (* src = "src/core.spade:376,21" *)
    logic[31:0] \link_word ;
    (* src = "src/core.spade:377,29" *)
    logic[38:0] _e_3488;
    (* src = "src/core.spade:377,34" *)
    logic[6:0] __n10;
    (* src = "src/core.spade:377,34" *)
    logic[31:0] d_n1;
    logic _e_6681;
    localparam[0:0] _e_6683 = 1;
    localparam[0:0] _e_6684 = 1;
    logic _e_6685;
    logic _e_6686;
    logic _e_6688;
    (* src = "src/core.spade:377,15" *)
    logic[31:0] \bus ;
    localparam[3:0] _e_3496 = 8;
    localparam[1:0] _e_3498 = 0;
    localparam[6:0] _e_3506 = 44;
    (* src = "src/core.spade:378,87" *)
    logic[7:0] _e_3505;
    (* src = "src/core.spade:378,77" *)
    logic _e_3503;
    (* src = "src/core.spade:378,66" *)
    logic _e_3501;
    (* src = "src/core.spade:379,9" *)
    logic _e_3507;
    localparam[31:0] _e_3515 = 32'd0;
    (* src = "src/core.spade:380,9" *)
    logic _e_3513;
    localparam[31:0] _e_3518 = 32'd0;
    (* src = "src/core.spade:380,29" *)
    logic _e_3516;
    (* src = "src/core.spade:380,80" *)
    logic[6:0] _e_3524;
    (* src = "src/core.spade:378,14" *)
    logic[397:0] \s0 ;
    localparam[3:0] _e_3529 = 8;
    localparam[1:0] _e_3531 = 1;
    localparam[6:0] _e_3539 = 45;
    (* src = "src/core.spade:381,87" *)
    logic[7:0] _e_3538;
    (* src = "src/core.spade:381,77" *)
    logic _e_3536;
    (* src = "src/core.spade:381,66" *)
    logic _e_3534;
    (* src = "src/core.spade:382,9" *)
    logic _e_3540;
    localparam[31:0] _e_3548 = 32'd1;
    (* src = "src/core.spade:383,9" *)
    logic _e_3546;
    localparam[31:0] _e_3551 = 32'd1;
    (* src = "src/core.spade:383,29" *)
    logic _e_3549;
    (* src = "src/core.spade:383,80" *)
    logic[6:0] _e_3557;
    (* src = "src/core.spade:381,14" *)
    logic[397:0] \s1 ;
    localparam[3:0] _e_3562 = 8;
    localparam[1:0] _e_3564 = 2;
    localparam[6:0] _e_3572 = 46;
    (* src = "src/core.spade:384,87" *)
    logic[7:0] _e_3571;
    (* src = "src/core.spade:384,77" *)
    logic _e_3569;
    (* src = "src/core.spade:384,66" *)
    logic _e_3567;
    (* src = "src/core.spade:385,9" *)
    logic _e_3573;
    localparam[31:0] _e_3581 = 32'd2;
    (* src = "src/core.spade:386,9" *)
    logic _e_3579;
    localparam[31:0] _e_3584 = 32'd2;
    (* src = "src/core.spade:386,29" *)
    logic _e_3582;
    (* src = "src/core.spade:386,80" *)
    logic[6:0] _e_3590;
    (* src = "src/core.spade:384,14" *)
    logic[397:0] \s2 ;
    localparam[3:0] _e_3595 = 8;
    localparam[1:0] _e_3597 = 3;
    localparam[6:0] _e_3605 = 47;
    (* src = "src/core.spade:387,87" *)
    logic[7:0] _e_3604;
    (* src = "src/core.spade:387,77" *)
    logic _e_3602;
    (* src = "src/core.spade:387,66" *)
    logic _e_3600;
    (* src = "src/core.spade:388,9" *)
    logic _e_3606;
    localparam[31:0] _e_3614 = 32'd3;
    (* src = "src/core.spade:389,9" *)
    logic _e_3612;
    localparam[31:0] _e_3617 = 32'd3;
    (* src = "src/core.spade:389,29" *)
    logic _e_3615;
    (* src = "src/core.spade:389,80" *)
    logic[6:0] _e_3623;
    (* src = "src/core.spade:387,14" *)
    logic[397:0] \s3 ;
    (* src = "src/core.spade:392,48" *)
    logic[6:0] _e_3630;
    (* src = "src/core.spade:392,43" *)
    logic[7:0] _e_3629;
    (* src = "src/core.spade:392,32" *)
    logic _e_3627;
    (* src = "src/core.spade:392,62" *)
    logic[7:0] _e_3632;
    localparam[7:0] _e_3635 = 0;
    (* src = "src/core.spade:392,29" *)
    logic[7:0] \host_clr ;
    (* src = "src/core.spade:393,48" *)
    logic[6:0] _e_3641;
    (* src = "src/core.spade:393,43" *)
    logic[7:0] _e_3640;
    (* src = "src/core.spade:393,32" *)
    logic _e_3638;
    (* src = "src/core.spade:393,68" *)
    logic[7:0] _e_3643;
    localparam[7:0] _e_3646 = 0;
    (* src = "src/core.spade:393,29" *)
    logic[7:0] \host_set ;
    (* src = "src/core.spade:396,16" *)
    logic[134:0] _e_3654;
    (* src = "src/core.spade:396,16" *)
    logic _e_3653;
    localparam[31:0] _e_3656 = 32'd4;
    (* src = "src/core.spade:396,9" *)
    logic[31:0] _e_3652;
    (* src = "src/core.spade:396,48" *)
    logic[134:0] _e_3659;
    (* src = "src/core.spade:396,48" *)
    logic _e_3658;
    localparam[31:0] _e_3661 = 32'd5;
    (* src = "src/core.spade:396,41" *)
    logic[31:0] _e_3657;
    logic[31:0] lhs_n1;
    logic[31:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27067;
    logic[31:0] _e_3651;
    (* src = "src/core.spade:397,18" *)
    logic[134:0] _e_3664;
    (* src = "src/core.spade:397,18" *)
    logic _e_3663;
    localparam[31:0] _e_3666 = 32'd6;
    (* src = "src/core.spade:397,11" *)
    logic[31:0] _e_3662;
    logic[31:0] lhs_n2;
    logic[31:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27075;
    logic[31:0] _e_3650;
    (* src = "src/core.spade:397,50" *)
    logic[134:0] _e_3669;
    (* src = "src/core.spade:397,50" *)
    logic _e_3668;
    localparam[31:0] _e_3671 = 32'd7;
    (* src = "src/core.spade:397,43" *)
    logic[31:0] _e_3667;
    logic[31:0] lhs_n3;
    logic[31:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27083;
    logic[31:0] _e_3649;
    (* src = "src/core.spade:395,30" *)
    logic[7:0] \stuff_set ;
    (* src = "src/core.spade:399,19" *)
    logic[134:0] _e_3679;
    (* src = "src/core.spade:399,19" *)
    logic[7:0] _e_3678;
    (* src = "src/core.spade:399,35" *)
    logic[134:0] _e_3682;
    (* src = "src/core.spade:399,35" *)
    logic[7:0] _e_3681;
    logic[7:0] lhs_n4;
    logic[7:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27091;
    logic[7:0] _e_27090;
    (* src = "src/core.spade:399,51" *)
    logic[134:0] _e_3685;
    (* src = "src/core.spade:399,51" *)
    logic[7:0] _e_3684;
    logic[7:0] lhs_n5;
    logic[7:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27099;
    logic[7:0] _e_27098;
    (* src = "src/core.spade:399,67" *)
    logic[134:0] _e_3688;
    (* src = "src/core.spade:399,67" *)
    logic[7:0] _e_3687;
    logic[7:0] lhs_n6;
    logic[7:0] rhs_n6;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27107;
    logic[7:0] _e_27106;
    logic[7:0] lhs_n7;
    logic[7:0] rhs_n7;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27115;
    logic[7:0] _e_3674;
    logic[7:0] lhs_n8;
    logic[7:0] rhs_n8;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27123;
    logic[7:0] \irq_set ;
    (* src = "src/core.spade:400,19" *)
    logic[134:0] _e_3698;
    (* src = "src/core.spade:400,19" *)
    logic[7:0] _e_3697;
    (* src = "src/core.spade:400,35" *)
    logic[134:0] _e_3701;
    (* src = "src/core.spade:400,35" *)
    logic[7:0] _e_3700;
    logic[7:0] lhs_n9;
    logic[7:0] rhs_n9;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27131;
    logic[7:0] _e_3696;
    (* src = "src/core.spade:400,51" *)
    logic[134:0] _e_3704;
    (* src = "src/core.spade:400,51" *)
    logic[7:0] _e_3703;
    logic[7:0] lhs_n10;
    logic[7:0] rhs_n10;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27139;
    logic[7:0] _e_27138;
    (* src = "src/core.spade:400,67" *)
    logic[134:0] _e_3707;
    (* src = "src/core.spade:400,67" *)
    logic[7:0] _e_3706;
    logic[7:0] lhs_n11;
    logic[7:0] rhs_n11;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27147;
    logic[7:0] _e_3694;
    logic[7:0] lhs_n12;
    logic[7:0] rhs_n12;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27155;
    logic[7:0] \irq_clr ;
    localparam[7:0] _e_3714 = 0;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[7:0] _e_27162;
    logic[7:0] _e_3718;
    logic[7:0] lhs_n13;
    logic[7:0] rhs_n13;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[7:0] _e_27169;
    logic[7:0] _e_3716;
    logic[7:0] lhs_n14;
    logic[7:0] rhs_n14;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[7:0] _e_27177;
    logic[7:0] _e_3715;
    (* src = "src/core.spade:401,14" *)
    reg[7:0] \irq ;
    (* src = "src/core.spade:406,32" *)
    logic[134:0] _e_3723;
    (* src = "src/core.spade:406,32" *)
    logic[15:0] _e_3722;
    (* src = "src/core.spade:406,48" *)
    logic[134:0] _e_3726;
    (* src = "src/core.spade:406,48" *)
    logic[15:0] _e_3725;
    (* src = "src/core.spade:406,63" *)
    logic[134:0] _e_3729;
    (* src = "src/core.spade:406,63" *)
    logic[15:0] _e_3728;
    (* src = "src/core.spade:406,79" *)
    logic[134:0] _e_3732;
    (* src = "src/core.spade:406,79" *)
    logic[15:0] _e_3731;
    (* src = "src/core.spade:406,24" *)
    logic[31:0] _e_3721;
    (* src = "src/core.spade:406,9" *)
    logic[15:0] \o01m ;
    (* src = "src/core.spade:406,9" *)
    logic[15:0] \o01v ;
    (* src = "src/core.spade:407,32" *)
    logic[134:0] _e_3739;
    (* src = "src/core.spade:407,32" *)
    logic[15:0] _e_3738;
    (* src = "src/core.spade:407,48" *)
    logic[134:0] _e_3742;
    (* src = "src/core.spade:407,48" *)
    logic[15:0] _e_3741;
    (* src = "src/core.spade:407,63" *)
    logic[134:0] _e_3745;
    (* src = "src/core.spade:407,63" *)
    logic[15:0] _e_3744;
    (* src = "src/core.spade:407,79" *)
    logic[134:0] _e_3748;
    (* src = "src/core.spade:407,79" *)
    logic[15:0] _e_3747;
    (* src = "src/core.spade:407,24" *)
    logic[31:0] _e_3752;
    (* src = "src/core.spade:407,9" *)
    logic[15:0] \o23m ;
    (* src = "src/core.spade:407,9" *)
    logic[15:0] \o23v ;
    (* src = "src/core.spade:408,26" *)
    logic[31:0] _e_3753;
    (* src = "src/core.spade:408,9" *)
    logic[15:0] \out_m ;
    (* src = "src/core.spade:408,9" *)
    logic[15:0] \out_v ;
    (* src = "src/core.spade:409,32" *)
    logic[134:0] _e_3763;
    (* src = "src/core.spade:409,32" *)
    logic[15:0] _e_3762;
    (* src = "src/core.spade:409,48" *)
    logic[134:0] _e_3766;
    (* src = "src/core.spade:409,48" *)
    logic[15:0] _e_3765;
    (* src = "src/core.spade:409,63" *)
    logic[134:0] _e_3769;
    (* src = "src/core.spade:409,63" *)
    logic[15:0] _e_3768;
    (* src = "src/core.spade:409,79" *)
    logic[134:0] _e_3772;
    (* src = "src/core.spade:409,79" *)
    logic[15:0] _e_3771;
    (* src = "src/core.spade:409,24" *)
    logic[31:0] _e_3776;
    (* src = "src/core.spade:409,9" *)
    logic[15:0] \d01m ;
    (* src = "src/core.spade:409,9" *)
    logic[15:0] \d01v ;
    (* src = "src/core.spade:410,32" *)
    logic[134:0] _e_3779;
    (* src = "src/core.spade:410,32" *)
    logic[15:0] _e_3778;
    (* src = "src/core.spade:410,48" *)
    logic[134:0] _e_3782;
    (* src = "src/core.spade:410,48" *)
    logic[15:0] _e_3781;
    (* src = "src/core.spade:410,63" *)
    logic[134:0] _e_3785;
    (* src = "src/core.spade:410,63" *)
    logic[15:0] _e_3784;
    (* src = "src/core.spade:410,79" *)
    logic[134:0] _e_3788;
    (* src = "src/core.spade:410,79" *)
    logic[15:0] _e_3787;
    (* src = "src/core.spade:410,24" *)
    logic[31:0] _e_3777;
    (* src = "src/core.spade:410,9" *)
    logic[15:0] \d23m ;
    (* src = "src/core.spade:410,9" *)
    logic[15:0] \d23v ;
    (* src = "src/core.spade:411,26" *)
    logic[31:0] _e_3800;
    (* src = "src/core.spade:411,9" *)
    logic[15:0] \dir_m ;
    (* src = "src/core.spade:411,9" *)
    logic[15:0] \dir_v ;
    localparam[15:0] _e_3804 = 0;
    (* src = "src/core.spade:412,51" *)
    logic[15:0] _e_3805;
    (* src = "src/core.spade:412,14" *)
    reg[15:0] \pad_out ;
    localparam[15:0] _e_3812 = 0;
    (* src = "src/core.spade:413,51" *)
    logic[15:0] _e_3813;
    (* src = "src/core.spade:413,14" *)
    reg[15:0] \pad_dir ;
    (* src = "src/core.spade:416,13" *)
    logic[6:0] a_n4;
    localparam[6:0] _e_3826 = 44;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3824;
    (* src = "src/core.spade:417,39" *)
    logic[33:0] _e_3828;
    (* src = "src/core.spade:417,39" *)
    logic _e_3827;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27186;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27187;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27185;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3823;
    localparam[6:0] _e_3833 = 45;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27194;
    (* src = "src/core.spade:417,69" *)
    logic[33:0] _e_3835;
    (* src = "src/core.spade:417,69" *)
    logic _e_3834;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27198;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27199;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27197;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27196;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27208;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27209;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27207;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3822;
    localparam[6:0] _e_3840 = 46;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3838;
    (* src = "src/core.spade:418,26" *)
    logic[33:0] _e_3842;
    (* src = "src/core.spade:418,26" *)
    logic _e_3841;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27220;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27221;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27219;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3837;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27230;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27231;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27229;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_3821;
    localparam[6:0] _e_3847 = 47;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3845;
    (* src = "src/core.spade:418,56" *)
    logic[33:0] _e_3849;
    (* src = "src/core.spade:418,56" *)
    logic _e_3848;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27242;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27243;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27241;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3844;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27252;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27253;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27251;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \rx_empty_at_a ;
    localparam[0:0] _e_3855 = 0;
    (* src = "src/core.spade:419,54" *)
    logic _e_3857;
    (* src = "src/core.spade:419,51" *)
    logic _e_3856;
    (* src = "src/core.spade:419,14" *)
    reg \read_empty ;
    (* src = "src/core.spade:422,51" *)
    logic[7:0] _e_3871;
    (* src = "src/core.spade:423,9" *)
    logic[6:0] \r ;
    logic _e_6690;
    localparam[0:0] _e_6691 = 1;
    logic _e_6692;
    (* src = "src/core.spade:423,20" *)
    logic[7:0] _e_3868;
    logic _e_6694;
    localparam[0:0] _e_3873 = 0;
    localparam[6:0] _e_3874 = 0;
    (* src = "src/core.spade:424,17" *)
    logic[7:0] _e_3872;
    (* src = "src/core.spade:422,45" *)
    logic[7:0] _e_3877;
    (* src = "src/core.spade:422,9" *)
    logic \under ;
    (* src = "src/core.spade:422,9" *)
    logic[6:0] \read_at ;
    (* src = "src/core.spade:427,16" *)
    logic[134:0] _e_3899;
    (* src = "src/core.spade:427,16" *)
    logic _e_3898;
    localparam[31:0] _e_3901 = 32'd4;
    (* src = "src/core.spade:427,9" *)
    logic[31:0] _e_3897;
    (* src = "src/core.spade:427,43" *)
    logic[134:0] _e_3904;
    (* src = "src/core.spade:427,43" *)
    logic _e_3903;
    localparam[31:0] _e_3906 = 32'd5;
    (* src = "src/core.spade:427,36" *)
    logic[31:0] _e_3902;
    logic[31:0] lhs_n15;
    logic[31:0] rhs_n15;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27263;
    logic[31:0] _e_3896;
    (* src = "src/core.spade:427,70" *)
    logic[134:0] _e_3909;
    (* src = "src/core.spade:427,70" *)
    logic _e_3908;
    localparam[31:0] _e_3911 = 32'd6;
    (* src = "src/core.spade:427,63" *)
    logic[31:0] _e_3907;
    logic[31:0] lhs_n16;
    logic[31:0] rhs_n16;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27271;
    logic[31:0] _e_3895;
    (* src = "src/core.spade:427,97" *)
    logic[134:0] _e_3914;
    (* src = "src/core.spade:427,97" *)
    logic _e_3913;
    localparam[31:0] _e_3916 = 32'd7;
    (* src = "src/core.spade:427,90" *)
    logic[31:0] _e_3912;
    logic[31:0] lhs_n17;
    logic[31:0] rhs_n17;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27279;
    logic[31:0] _e_3894;
    localparam[6:0] _e_3922 = 44;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3920;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27288;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27289;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27287;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3918;
    localparam[31:0] _e_3923 = 32'd0;
    (* src = "src/core.spade:428,11" *)
    logic[31:0] _e_3917;
    logic[31:0] lhs_n18;
    logic[31:0] rhs_n18;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27299;
    logic[31:0] _e_3893;
    localparam[6:0] _e_3929 = 45;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27304;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27308;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27309;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27307;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3925;
    localparam[31:0] _e_3930 = 32'd1;
    (* src = "src/core.spade:428,52" *)
    logic[31:0] _e_3924;
    logic[31:0] lhs_n19;
    logic[31:0] rhs_n19;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27319;
    logic[31:0] _e_3892;
    localparam[6:0] _e_3936 = 46;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27324;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27328;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27329;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27327;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3932;
    localparam[31:0] _e_3937 = 32'd2;
    (* src = "src/core.spade:429,11" *)
    logic[31:0] _e_3931;
    logic[31:0] lhs_n20;
    logic[31:0] rhs_n20;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27339;
    logic[31:0] _e_27338;
    localparam[6:0] _e_3943 = 47;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_3941;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27348;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27349;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27347;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3939;
    localparam[31:0] _e_3944 = 32'd3;
    (* src = "src/core.spade:429,52" *)
    logic[31:0] _e_3938;
    logic[31:0] lhs_n21;
    logic[31:0] rhs_n21;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27359;
    logic[31:0] _e_27358;
    (* src = "src/core.spade:430,18" *)
    logic[134:0] _e_3947;
    (* src = "src/core.spade:430,18" *)
    logic _e_3946;
    localparam[31:0] _e_3949 = 32'd8;
    (* src = "src/core.spade:430,11" *)
    logic[31:0] _e_3945;
    logic[31:0] lhs_n22;
    logic[31:0] rhs_n22;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27367;
    logic[31:0] _e_3889;
    (* src = "src/core.spade:430,49" *)
    logic[134:0] _e_3952;
    (* src = "src/core.spade:430,49" *)
    logic _e_3951;
    localparam[31:0] _e_3954 = 32'd9;
    (* src = "src/core.spade:430,42" *)
    logic[31:0] _e_3950;
    logic[31:0] lhs_n23;
    logic[31:0] rhs_n23;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27375;
    logic[31:0] _e_27374;
    (* src = "src/core.spade:430,80" *)
    logic[134:0] _e_3957;
    (* src = "src/core.spade:430,80" *)
    logic _e_3956;
    localparam[31:0] _e_3959 = 32'd10;
    (* src = "src/core.spade:430,73" *)
    logic[31:0] _e_3955;
    logic[31:0] lhs_n24;
    logic[31:0] rhs_n24;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27383;
    logic[31:0] _e_27382;
    (* src = "src/core.spade:430,112" *)
    logic[134:0] _e_3962;
    (* src = "src/core.spade:430,112" *)
    logic _e_3961;
    localparam[31:0] _e_3964 = 32'd11;
    (* src = "src/core.spade:430,105" *)
    logic[31:0] _e_3960;
    logic[31:0] lhs_n25;
    logic[31:0] rhs_n25;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27391;
    logic[31:0] _e_27390;
    localparam[6:0] _e_3970 = 40;
    (* src = "src/core.spade:431,29" *)
    logic[7:0] _e_3969;
    (* src = "src/core.spade:431,18" *)
    logic _e_3967;
    (* src = "src/core.spade:431,43" *)
    logic[33:0] _e_3972;
    (* src = "src/core.spade:431,43" *)
    logic _e_3971;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27398;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27399;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27397;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3966;
    localparam[31:0] _e_3974 = 32'd16;
    (* src = "src/core.spade:431,11" *)
    logic[31:0] _e_3965;
    logic[31:0] lhs_n26;
    logic[31:0] rhs_n26;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27409;
    logic[31:0] _e_3885;
    localparam[6:0] _e_3980 = 41;
    (* src = "src/core.spade:431,82" *)
    logic[7:0] _e_3979;
    (* src = "src/core.spade:431,71" *)
    logic _e_3977;
    (* src = "src/core.spade:431,96" *)
    logic[33:0] _e_3982;
    (* src = "src/core.spade:431,96" *)
    logic _e_3981;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27416;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27417;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27415;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3976;
    localparam[31:0] _e_3984 = 32'd17;
    (* src = "src/core.spade:431,64" *)
    logic[31:0] _e_3975;
    logic[31:0] lhs_n27;
    logic[31:0] rhs_n27;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27427;
    logic[31:0] _e_3884;
    localparam[6:0] _e_3990 = 42;
    (* src = "src/core.spade:432,29" *)
    logic[7:0] _e_3989;
    (* src = "src/core.spade:432,18" *)
    logic _e_3987;
    (* src = "src/core.spade:432,43" *)
    logic[33:0] _e_3992;
    (* src = "src/core.spade:432,43" *)
    logic _e_3991;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27434;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27435;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27433;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27432;
    localparam[31:0] _e_3994 = 32'd18;
    (* src = "src/core.spade:432,11" *)
    logic[31:0] _e_3985;
    logic[31:0] lhs_n28;
    logic[31:0] rhs_n28;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27445;
    logic[31:0] _e_3883;
    localparam[6:0] _e_4000 = 43;
    (* src = "src/core.spade:432,82" *)
    logic[7:0] _e_3999;
    (* src = "src/core.spade:432,71" *)
    logic _e_3997;
    (* src = "src/core.spade:432,96" *)
    logic[33:0] _e_4002;
    (* src = "src/core.spade:432,96" *)
    logic _e_4001;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27452;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27453;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27451;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_3996;
    localparam[31:0] _e_4004 = 32'd19;
    (* src = "src/core.spade:432,64" *)
    logic[31:0] _e_3995;
    logic[31:0] lhs_n29;
    logic[31:0] rhs_n29;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27463;
    logic[31:0] _e_3882;
    (* src = "src/core.spade:433,18" *)
    logic[134:0] _e_4007;
    (* src = "src/core.spade:433,18" *)
    logic _e_4006;
    localparam[31:0] _e_4009 = 32'd24;
    (* src = "src/core.spade:433,11" *)
    logic[31:0] _e_4005;
    logic[31:0] lhs_n30;
    logic[31:0] rhs_n30;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27471;
    logic[31:0] _e_3881;
    (* src = "src/core.spade:433,50" *)
    logic[134:0] _e_4012;
    (* src = "src/core.spade:433,50" *)
    logic _e_4011;
    localparam[31:0] _e_4014 = 32'd25;
    (* src = "src/core.spade:433,43" *)
    logic[31:0] _e_4010;
    logic[31:0] lhs_n31;
    logic[31:0] rhs_n31;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27479;
    logic[31:0] _e_27478;
    (* src = "src/core.spade:433,82" *)
    logic[134:0] _e_4017;
    (* src = "src/core.spade:433,82" *)
    logic _e_4016;
    localparam[31:0] _e_4019 = 32'd26;
    (* src = "src/core.spade:433,75" *)
    logic[31:0] _e_4015;
    logic[31:0] lhs_n32;
    logic[31:0] rhs_n32;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27487;
    logic[31:0] _e_3879;
    (* src = "src/core.spade:433,114" *)
    logic[134:0] _e_4022;
    (* src = "src/core.spade:433,114" *)
    logic _e_4021;
    localparam[31:0] _e_4024 = 32'd27;
    (* src = "src/core.spade:433,107" *)
    logic[31:0] _e_4020;
    logic[31:0] lhs_n33;
    logic[31:0] rhs_n33;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27495;
    logic[31:0] \fdebug_set ;
    (* src = "src/core.spade:434,41" *)
    logic[6:0] _e_4030;
    (* src = "src/core.spade:434,36" *)
    logic[7:0] _e_4029;
    (* src = "src/core.spade:434,25" *)
    logic _e_4027;
    localparam[31:0] _e_4034 = 32'd0;
    (* src = "src/core.spade:434,22" *)
    logic[31:0] \fdebug_clr ;
    localparam[31:0] _e_4039 = 32'd0;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_27502;
    logic[31:0] _e_27501;
    logic[31:0] lhs_n34;
    logic[31:0] rhs_n34;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_27509;
    logic[31:0] _e_27508;
    logic[31:0] lhs_n35;
    logic[31:0] rhs_n35;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27517;
    logic[31:0] _e_27516;
    (* src = "src/core.spade:435,14" *)
    reg[31:0] \fdebug ;
    (* src = "src/core.spade:437,16" *)
    logic[33:0] _e_4063;
    (* src = "src/core.spade:437,16" *)
    logic _e_4062;
    localparam[31:0] _e_4065 = 32'd0;
    (* src = "src/core.spade:437,9" *)
    logic[31:0] _e_4061;
    (* src = "src/core.spade:437,43" *)
    logic[33:0] _e_4068;
    (* src = "src/core.spade:437,43" *)
    logic _e_4067;
    localparam[31:0] _e_4070 = 32'd1;
    (* src = "src/core.spade:437,36" *)
    logic[31:0] _e_4066;
    logic[31:0] lhs_n36;
    logic[31:0] rhs_n36;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27525;
    logic[31:0] _e_4060;
    (* src = "src/core.spade:437,70" *)
    logic[33:0] _e_4073;
    (* src = "src/core.spade:437,70" *)
    logic _e_4072;
    localparam[31:0] _e_4075 = 32'd2;
    (* src = "src/core.spade:437,63" *)
    logic[31:0] _e_4071;
    logic[31:0] lhs_n37;
    logic[31:0] rhs_n37;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27533;
    logic[31:0] _e_4059;
    (* src = "src/core.spade:437,97" *)
    logic[33:0] _e_4078;
    (* src = "src/core.spade:437,97" *)
    logic _e_4077;
    localparam[31:0] _e_4080 = 32'd3;
    (* src = "src/core.spade:437,90" *)
    logic[31:0] _e_4076;
    logic[31:0] lhs_n38;
    logic[31:0] rhs_n38;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27541;
    logic[31:0] _e_4058;
    (* src = "src/core.spade:438,18" *)
    logic[33:0] _e_4083;
    (* src = "src/core.spade:438,18" *)
    logic _e_4082;
    localparam[31:0] _e_4085 = 32'd8;
    (* src = "src/core.spade:438,11" *)
    logic[31:0] _e_4081;
    logic[31:0] lhs_n39;
    logic[31:0] rhs_n39;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27549;
    logic[31:0] _e_4057;
    (* src = "src/core.spade:438,46" *)
    logic[33:0] _e_4088;
    (* src = "src/core.spade:438,46" *)
    logic _e_4087;
    localparam[31:0] _e_4090 = 32'd9;
    (* src = "src/core.spade:438,39" *)
    logic[31:0] _e_4086;
    logic[31:0] lhs_n40;
    logic[31:0] rhs_n40;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27557;
    logic[31:0] _e_4056;
    (* src = "src/core.spade:438,74" *)
    logic[33:0] _e_4093;
    (* src = "src/core.spade:438,74" *)
    logic _e_4092;
    localparam[31:0] _e_4095 = 32'd10;
    (* src = "src/core.spade:438,67" *)
    logic[31:0] _e_4091;
    logic[31:0] lhs_n41;
    logic[31:0] rhs_n41;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27565;
    logic[31:0] _e_4055;
    (* src = "src/core.spade:438,103" *)
    logic[33:0] _e_4098;
    (* src = "src/core.spade:438,103" *)
    logic _e_4097;
    localparam[31:0] _e_4100 = 32'd11;
    (* src = "src/core.spade:438,96" *)
    logic[31:0] _e_4096;
    logic[31:0] lhs_n42;
    logic[31:0] rhs_n42;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27573;
    logic[31:0] _e_27572;
    (* src = "src/core.spade:439,18" *)
    logic[33:0] _e_4103;
    (* src = "src/core.spade:439,18" *)
    logic _e_4102;
    localparam[31:0] _e_4105 = 32'd16;
    (* src = "src/core.spade:439,11" *)
    logic[31:0] _e_4101;
    logic[31:0] lhs_n43;
    logic[31:0] rhs_n43;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27581;
    logic[31:0] _e_4053;
    (* src = "src/core.spade:439,46" *)
    logic[33:0] _e_4108;
    (* src = "src/core.spade:439,46" *)
    logic _e_4107;
    localparam[31:0] _e_4110 = 32'd17;
    (* src = "src/core.spade:439,39" *)
    logic[31:0] _e_4106;
    logic[31:0] lhs_n44;
    logic[31:0] rhs_n44;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27589;
    logic[31:0] _e_27588;
    (* src = "src/core.spade:439,74" *)
    logic[33:0] _e_4113;
    (* src = "src/core.spade:439,74" *)
    logic _e_4112;
    localparam[31:0] _e_4115 = 32'd18;
    (* src = "src/core.spade:439,67" *)
    logic[31:0] _e_4111;
    logic[31:0] lhs_n45;
    logic[31:0] rhs_n45;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27597;
    logic[31:0] _e_27596;
    (* src = "src/core.spade:439,102" *)
    logic[33:0] _e_4118;
    (* src = "src/core.spade:439,102" *)
    logic _e_4117;
    localparam[31:0] _e_4120 = 32'd19;
    (* src = "src/core.spade:439,95" *)
    logic[31:0] _e_4116;
    logic[31:0] lhs_n46;
    logic[31:0] rhs_n46;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27605;
    logic[31:0] _e_27604;
    (* src = "src/core.spade:440,18" *)
    logic[33:0] _e_4123;
    (* src = "src/core.spade:440,18" *)
    logic _e_4122;
    localparam[31:0] _e_4125 = 32'd24;
    (* src = "src/core.spade:440,11" *)
    logic[31:0] _e_4121;
    logic[31:0] lhs_n47;
    logic[31:0] rhs_n47;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27613;
    logic[31:0] _e_4049;
    (* src = "src/core.spade:440,47" *)
    logic[33:0] _e_4128;
    (* src = "src/core.spade:440,47" *)
    logic _e_4127;
    localparam[31:0] _e_4130 = 32'd25;
    (* src = "src/core.spade:440,40" *)
    logic[31:0] _e_4126;
    logic[31:0] lhs_n48;
    logic[31:0] rhs_n48;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27621;
    logic[31:0] _e_4048;
    (* src = "src/core.spade:440,76" *)
    logic[33:0] _e_4133;
    (* src = "src/core.spade:440,76" *)
    logic _e_4132;
    localparam[31:0] _e_4135 = 32'd26;
    (* src = "src/core.spade:440,69" *)
    logic[31:0] _e_4131;
    logic[31:0] lhs_n49;
    logic[31:0] rhs_n49;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27629;
    logic[31:0] _e_4047;
    (* src = "src/core.spade:440,105" *)
    logic[33:0] _e_4138;
    (* src = "src/core.spade:440,105" *)
    logic _e_4137;
    localparam[31:0] _e_4140 = 32'd27;
    (* src = "src/core.spade:440,98" *)
    logic[31:0] _e_4136;
    logic[31:0] lhs_n50;
    logic[31:0] rhs_n50;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27637;
    logic[31:0] \fstat ;
    localparam[6:0] _e_4145 = 32;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_4143;
    logic[31:0] _e_4147;
    (* src = "src/core.spade:443,20" *)
    logic[6:0] _e_4152;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27644;
    logic[31:0] _e_4154;
    (* src = "src/core.spade:445,20" *)
    logic[6:0] _e_4159;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27646;
    (* src = "src/core.spade:447,20" *)
    logic[6:0] _e_4165;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4163;
    logic[31:0] _e_4167;
    (* src = "src/core.spade:449,20" *)
    logic[6:0] _e_4172;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27650;
    (* src = "src/core.spade:450,14" *)
    logic[31:0] _e_4175;
    logic[31:0] _e_4174;
    (* src = "src/core.spade:451,20" *)
    logic[6:0] _e_4181;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4179;
    logic[31:0] _e_4183;
    (* src = "src/core.spade:453,20" *)
    logic[6:0] _e_4188;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27654;
    (* src = "src/core.spade:454,9" *)
    logic[31:0] _e_4190;
    (* src = "src/core.spade:455,20" *)
    logic[6:0] _e_4194;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27656;
    (* src = "src/core.spade:457,20" *)
    logic[6:0] _e_4200;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4198;
    logic[31:0] _e_4202;
    (* src = "src/core.spade:459,20" *)
    logic[6:0] _e_4207;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27660;
    (* src = "src/core.spade:461,20" *)
    logic[6:0] _e_4213;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4211;
    (* src = "src/core.spade:465,9" *)
    logic[31:0] _e_4220;
    (* src = "src/core.spade:465,17" *)
    logic[31:0] _e_4222;
    logic[31:0] lhs_n51;
    logic[31:0] rhs_n51;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27667;
    logic[31:0] _e_27666;
    (* src = "src/core.spade:465,25" *)
    logic[31:0] _e_4224;
    logic[31:0] lhs_n52;
    logic[31:0] rhs_n52;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27675;
    logic[31:0] _e_4218;
    (* src = "src/core.spade:465,33" *)
    logic[31:0] _e_4226;
    logic[31:0] lhs_n53;
    logic[31:0] rhs_n53;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_27683;
    logic[31:0] _e_27682;
    (* src = "src/core.spade:461,12" *)
    logic[31:0] _e_4210;
    (* src = "src/core.spade:459,12" *)
    logic[31:0] _e_4204;
    (* src = "src/core.spade:457,12" *)
    logic[31:0] _e_4197;
    (* src = "src/core.spade:455,12" *)
    logic[31:0] _e_4191;
    (* src = "src/core.spade:453,12" *)
    logic[31:0] _e_4185;
    (* src = "src/core.spade:451,12" *)
    logic[31:0] _e_4178;
    (* src = "src/core.spade:449,12" *)
    logic[31:0] _e_4169;
    (* src = "src/core.spade:447,12" *)
    logic[31:0] _e_4162;
    (* src = "src/core.spade:445,12" *)
    logic[31:0] _e_4156;
    (* src = "src/core.spade:443,12" *)
    logic[31:0] _e_4149;
    (* src = "src/core.spade:441,19" *)
    logic[31:0] \rd_data ;
    (* src = "src/core.spade:468,16" *)
    logic[67:0] \host ;
    (* src = "src/core.spade:470,45" *)
    logic[3:0] _e_4241;
    (* src = "src/core.spade:470,5" *)
    logic[36:0] _e_4238;
    logic[1:0] \link_turn ;
    logic[1:0] \rd_sel ;
    assign \write  = \host [60:21];
    assign _e_3073 = \write [38:0];
    assign \a  = _e_3073[38:32];
    assign \_  = _e_3073[31:0];
    assign _e_6631 = \write [39] == 1'd1;
    assign _e_6635 = _e_6633 && _e_6634;
    assign _e_6636 = _e_6631 && _e_6635;
    assign _e_3075 = {1'd1, \a };
    assign _e_6638 = \write [39] == 1'd0;
    assign _e_3078 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_6636, _e_6638})
            2'b1?: \wr_addr  = _e_3075;
            2'b01: \wr_addr  = _e_3078;
            2'b?: \wr_addr  = 8'dx;
        endcase
    end
    assign _e_3084 = \write [38:0];
    assign __n1 = _e_3084[38:32];
    assign \d  = _e_3084[31:0];
    assign _e_6640 = \write [39] == 1'd1;
    assign _e_6644 = _e_6642 && _e_6643;
    assign _e_6645 = _e_6640 && _e_6644;
    assign _e_6647 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_6645, _e_6647})
            2'b1?: \wr_data  = \d ;
            2'b01: \wr_data  = _e_3088;
            2'b?: \wr_data  = 32'dx;
        endcase
    end
    (* src = "src/core.spade:311,28" *)
    
    \ferisc::core::addr_host_cfg  \addr_host_cfg_0 (.output__(_e_3098));
    assign _e_3097 = {1'd1, _e_3098};
    (* src = "src/core.spade:311,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_0 (.self_i(\wr_addr ), .rhs_i(_e_3097), .output__(_e_3095));
    assign \lhs  = \wr_data ;
    assign \rhs  = _e_3102;
    assign _e_26745 = \lhs  & \rhs ;
    assign _e_26744 = _e_26745;
    assign _e_3094 = _e_3095 ? _e_26744 : \host_cfg ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \host_cfg  <= _e_3093;
        end
        else begin
            \host_cfg  <= _e_3094;
        end
    end
    assign \quad  = \host_cfg  == _e_3107;
    (* src = "src/core.spade:314,44" *)
    
    \ferisc::core::reset_imem_page  \reset_imem_page_0 (.output__(_e_3112));
    (* src = "src/core.spade:315,28" *)
    
    \ferisc::core::addr_imem_page  \addr_imem_page_0 (.output__(_e_3117));
    assign _e_3116 = {1'd1, _e_3117};
    (* src = "src/core.spade:315,12" *)
    
    \std::option::impl#42::eq[2230]  \eq_1 (.self_i(\wr_addr ), .rhs_i(_e_3116), .output__(_e_3114));
    assign _e_3119 = \wr_data [7:0];
    assign _e_3113 = _e_3114 ? _e_3119 : \imem_page ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \imem_page  <= _e_3112;
        end
        else begin
            \imem_page  <= _e_3113;
        end
    end
    assign \page  = \imem_page [2:0];
    assign _e_3127 = \imem_page  >> _e_3129;
    assign \imem_mask  = _e_3127[3:0];
    (* src = "src/core.spade:318,29" *)
    
    \ferisc::core::bit4  \bit4_0 (.v_i(\imem_mask ), .i_i(_e_3134), .output__(_e_3132));
    (* src = "src/core.spade:319,17" *)
    
    \ferisc::core::bit4  \bit4_1 (.v_i(\imem_mask ), .i_i(_e_3140), .output__(_e_3138));
    (* src = "src/core.spade:320,17" *)
    
    \ferisc::core::bit4  \bit4_2 (.v_i(\imem_mask ), .i_i(_e_3146), .output__(_e_3144));
    (* src = "src/core.spade:321,17" *)
    
    \ferisc::core::bit4  \bit4_3 (.v_i(\imem_mask ), .i_i(_e_3152), .output__(_e_3150));
    assign _e_3149 = _e_3150 ? _e_3154 : _e_3156;
    assign _e_3143 = _e_3144 ? _e_3148 : _e_3149;
    assign _e_3137 = _e_3138 ? _e_3142 : _e_3143;
    assign \rd_sm  = _e_3132 ? _e_3136 : _e_3137;
    assign a_n1 = \wr_addr [6:0];
    assign _e_6649 = \wr_addr [7] == 1'd1;
    assign _e_6651 = _e_6649 && _e_6650;
    assign _e_26752 = a_n1 < _e_3164;
    assign _e_6653 = \wr_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_6651, _e_6653})
            2'b1?: \imem_wr  = _e_26752;
            2'b01: \imem_wr  = _e_3166;
            2'b?: \imem_wr  = 1'dx;
        endcase
    end
    assign _e_3169 = \host [20:13];
    assign a_n2 = _e_3169[6:0];
    assign _e_6655 = _e_3169[7] == 1'd1;
    assign _e_6657 = _e_6655 && _e_6656;
    assign _e_3174 = a_n2 < _e_3176;
    assign _e_3178 = {1'd1, a_n2};
    assign _e_3181 = {1'd0, 7'bX};
    assign _e_3173 = _e_3174 ? _e_3178 : _e_3181;
    assign _e_6659 = _e_3169[7] == 1'd0;
    assign _e_3183 = {1'd0, 7'bX};
    always_comb begin
        priority casez ({_e_6657, _e_6659})
            2'b1?: \imem_rd_addr  = _e_3173;
            2'b01: \imem_rd_addr  = _e_3183;
            2'b?: \imem_rd_addr  = 8'dx;
        endcase
    end
    assign a_n3 = \imem_rd_addr [6:0];
    assign _e_6661 = \imem_rd_addr [7] == 1'd1;
    assign _e_6663 = _e_6661 && _e_6662;
    assign _e_3191 = a_n3[4:0];
    (* src = "src/core.spade:326,20" *)
    
    \std::num::impl#32::concat[2231]  \concat_0 (.self_i(\page ), .other_i(_e_3191), .output__(_e_3189));
    assign _e_6665 = \imem_rd_addr [7] == 1'd0;
    (* src = "src/core.spade:327,55" *)
    
    \std::option::impl#40::unwrap_or[2232]  \unwrap_or_0 (.self_i(\wr_addr ), .default_i(_e_3199), .output__(_e_3197));
    assign _e_3196 = _e_3197[4:0];
    (* src = "src/core.spade:327,17" *)
    
    \std::num::impl#32::concat[2231]  \concat_1 (.self_i(\page ), .other_i(_e_3196), .output__(_e_3194));
    always_comb begin
        priority casez ({_e_6663, _e_6665})
            2'b1?: \host_imem_addr  = _e_3189;
            2'b01: \host_imem_addr  = _e_3194;
            2'b?: \host_imem_addr  = 8'dx;
        endcase
    end
    assign \host_data  = \wr_data [15:0];
    (* src = "src/core.spade:330,28" *)
    
    \ferisc::core::bit4  \bit4_4 (.v_i(\imem_mask ), .i_i(_e_3209), .output__(_e_3207));
    assign _e_26758 = {\imem_wr };
    assign _e_26759 = {_e_3207};
    assign _e_26757 = _e_26758 & _e_26759;
    assign _e_3205 = _e_26757;
    assign __n2 = \imem_rd_addr [6:0];
    assign _e_26771 = \imem_rd_addr [7] == 1'd1;
    assign _e_26773 = _e_26771 && _e_26772;
    assign _e_26774 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26773, _e_26774})
            2'b1?: _e_3211 = _e_26768;
            2'b01: _e_3211 = _e_26770;
            2'b?: _e_3211 = 1'dx;
        endcase
    end
    assign _e_3213 = \rd_sm  == _e_3215;
    assign _e_26784 = {_e_3211};
    assign _e_26785 = {_e_3213};
    assign _e_26783 = _e_26784 & _e_26785;
    assign _e_3210 = _e_26783;
    assign _e_26794 = {_e_3205};
    assign _e_26795 = {_e_3210};
    assign _e_26793 = _e_26794 | _e_26795;
    assign \use0  = _e_26793;
    (* src = "src/core.spade:331,28" *)
    
    \ferisc::core::bit4  \bit4_5 (.v_i(\imem_mask ), .i_i(_e_3222), .output__(_e_3220));
    assign _e_26804 = {\imem_wr };
    assign _e_26805 = {_e_3220};
    assign _e_26803 = _e_26804 & _e_26805;
    assign _e_26802 = _e_26803;
    assign __n3 = \imem_rd_addr [6:0];
    assign _e_26817 = \imem_rd_addr [7] == 1'd1;
    assign _e_26819 = _e_26817 && _e_26818;
    assign _e_26820 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26819, _e_26820})
            2'b1?: _e_3224 = _e_26814;
            2'b01: _e_3224 = _e_26816;
            2'b?: _e_3224 = 1'dx;
        endcase
    end
    assign _e_3226 = \rd_sm  == _e_3228;
    assign _e_26830 = {_e_3224};
    assign _e_26831 = {_e_3226};
    assign _e_26829 = _e_26830 & _e_26831;
    assign _e_3223 = _e_26829;
    assign _e_26840 = {_e_26802};
    assign _e_26841 = {_e_3223};
    assign _e_26839 = _e_26840 | _e_26841;
    assign \use1  = _e_26839;
    (* src = "src/core.spade:332,28" *)
    
    \ferisc::core::bit4  \bit4_6 (.v_i(\imem_mask ), .i_i(_e_3235), .output__(_e_3233));
    assign _e_26850 = {\imem_wr };
    assign _e_26851 = {_e_3233};
    assign _e_26849 = _e_26850 & _e_26851;
    assign _e_26848 = _e_26849;
    assign __n4 = \imem_rd_addr [6:0];
    assign _e_26863 = \imem_rd_addr [7] == 1'd1;
    assign _e_26865 = _e_26863 && _e_26864;
    assign _e_26866 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26865, _e_26866})
            2'b1?: _e_26858 = _e_26860;
            2'b01: _e_26858 = _e_26862;
            2'b?: _e_26858 = 1'dx;
        endcase
    end
    assign _e_3239 = \rd_sm  == _e_3241;
    assign _e_26876 = {_e_26858};
    assign _e_26877 = {_e_3239};
    assign _e_26875 = _e_26876 & _e_26877;
    assign _e_3236 = _e_26875;
    assign _e_26886 = {_e_26848};
    assign _e_26887 = {_e_3236};
    assign _e_26885 = _e_26886 | _e_26887;
    assign \use2  = _e_26885;
    (* src = "src/core.spade:333,28" *)
    
    \ferisc::core::bit4  \bit4_7 (.v_i(\imem_mask ), .i_i(_e_3248), .output__(_e_3246));
    assign _e_26896 = {\imem_wr };
    assign _e_26897 = {_e_3246};
    assign _e_26895 = _e_26896 & _e_26897;
    assign _e_26894 = _e_26895;
    assign __n5 = \imem_rd_addr [6:0];
    assign _e_26909 = \imem_rd_addr [7] == 1'd1;
    assign _e_26911 = _e_26909 && _e_26910;
    assign _e_26912 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26911, _e_26912})
            2'b1?: _e_3250 = _e_26906;
            2'b01: _e_3250 = _e_26908;
            2'b?: _e_3250 = 1'dx;
        endcase
    end
    assign _e_3252 = \rd_sm  == _e_3254;
    assign _e_26922 = {_e_3250};
    assign _e_26923 = {_e_3252};
    assign _e_26921 = _e_26922 & _e_26923;
    assign _e_3249 = _e_26921;
    assign _e_26932 = {_e_26894};
    assign _e_26933 = {_e_3249};
    assign _e_26931 = _e_26932 | _e_26933;
    assign \use3  = _e_26931;
    assign _e_26942 = {\imem_wr };
    assign _e_26943 = {\use0 };
    assign _e_26941 = _e_26942 & _e_26943;
    assign _e_26940 = _e_26941;
    assign _e_3267 = \s0 [397:263];
    assign _e_3266 = _e_3267[125:118];
    assign _e_3261 = \use0  ? \host_imem_addr  : _e_3266;
    (* src = "src/core.spade:334,14" *)
    
    \ferisc::ram::imem  \imem_0 (.clk_i(\clk ), .we_i(_e_26940), .addr_i(_e_3261), .data_i(\host_data ), .output__(\q0 ));
    assign _e_26952 = {\imem_wr };
    assign _e_26953 = {\use1 };
    assign _e_26951 = _e_26952 & _e_26953;
    assign _e_3273 = _e_26951;
    assign _e_3282 = \s1 [397:263];
    assign _e_3281 = _e_3282[125:118];
    assign _e_3276 = \use1  ? \host_imem_addr  : _e_3281;
    (* src = "src/core.spade:335,14" *)
    
    \ferisc::ram::imem  \imem_1 (.clk_i(\clk ), .we_i(_e_3273), .addr_i(_e_3276), .data_i(\host_data ), .output__(\q1 ));
    assign _e_26962 = {\imem_wr };
    assign _e_26963 = {\use2 };
    assign _e_26961 = _e_26962 & _e_26963;
    assign _e_26960 = _e_26961;
    assign _e_3297 = \s2 [397:263];
    assign _e_3296 = _e_3297[125:118];
    assign _e_3291 = \use2  ? \host_imem_addr  : _e_3296;
    (* src = "src/core.spade:336,14" *)
    
    \ferisc::ram::imem  \imem_2 (.clk_i(\clk ), .we_i(_e_26960), .addr_i(_e_3291), .data_i(\host_data ), .output__(\q2 ));
    assign _e_26972 = {\imem_wr };
    assign _e_26973 = {\use3 };
    assign _e_26971 = _e_26972 & _e_26973;
    assign _e_3303 = _e_26971;
    assign _e_3312 = \s3 [397:263];
    assign _e_3311 = _e_3312[125:118];
    assign _e_3306 = \use3  ? \host_imem_addr  : _e_3311;
    (* src = "src/core.spade:337,14" *)
    
    \ferisc::ram::imem  \imem_3 (.clk_i(\clk ), .we_i(_e_3303), .addr_i(_e_3306), .data_i(\host_data ), .output__(\q3 ));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold0  <= _e_3319;
        end
        else begin
            \hold0  <= \use0 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold1  <= _e_3324;
        end
        else begin
            \hold1  <= \use1 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold2  <= _e_3329;
        end
        else begin
            \hold2  <= \use2 ;
        end
    end
    always @(posedge \clk ) begin
        if (\rst ) begin
            \hold3  <= _e_3334;
        end
        else begin
            \hold3  <= \use3 ;
        end
    end
    assign __n6 = \imem_rd_addr [6:0];
    assign _e_26985 = \imem_rd_addr [7] == 1'd1;
    assign _e_26987 = _e_26985 && _e_26986;
    assign _e_26988 = \imem_rd_addr [7] == 1'd0;
    always_comb begin
        priority casez ({_e_26987, _e_26988})
            2'b1?: _e_3339 = _e_26982;
            2'b01: _e_3339 = _e_26984;
            2'b?: _e_3339 = 1'dx;
        endcase
    end
    assign _e_3338 = _e_3339 ? \rd_sm  : __n7;
    always @(posedge \clk ) begin
        __n7 <= _e_3338;
    end
    assign _e_6666 = __n7 == _e_6667;
    assign _e_6668 = __n7 == _e_6669;
    assign _e_6670 = __n7 == _e_6671;
    always_comb begin
        priority casez ({_e_6666, _e_6668, _e_6670, _e_6672})
            4'b1???: \imem_rd_data  = \q0 ;
            4'b01??: \imem_rd_data  = \q1 ;
            4'b001?: \imem_rd_data  = \q2 ;
            4'b0001: \imem_rd_data  = \q3 ;
            4'b?: \imem_rd_data  = 16'dx;
        endcase
    end
    (* src = "src/core.spade:348,48" *)
    
    \core::ops::impl#79::wrapping_add[2234]  \wrapping_add_0 (.self_i(\time ), .rhs_i(_e_3362), .output__(_e_3360));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \time  <= _e_3359;
        end
        else begin
            \time  <= _e_3360;
        end
    end
    (* src = "src/core.spade:350,38" *)
    
    \ferisc::core::addr_ctrl  \addr_ctrl_0 (.output__(_e_3366));
    assign _e_3365 = {1'd1, _e_3366};
    (* src = "src/core.spade:350,22" *)
    
    \std::option::impl#42::eq[2230]  \eq_2 (.self_i(\wr_addr ), .rhs_i(_e_3365), .output__(\ctrl_write ));
    assign _e_3372 = \wr_data  >> _e_3374;
    assign _e_3371 = _e_3372[3:0];
    assign \restart  = \ctrl_write  ? _e_3371 : _e_3376;
    assign _e_3385 = \wr_data [3:0];
    assign _e_3382 = \ctrl_write  ? _e_3385 : \enable ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \enable  <= _e_3381;
        end
        else begin
            \enable  <= _e_3382;
        end
    end
    assign _e_3392 = {1'd0, 7'bX};
    assign _e_3394 = \host [11:4];
    assign \popped  = \read_empty  ? _e_3392 : _e_3394;
    assign _e_3402 = __n8 + _e_3404;
    assign _e_3401 = _e_3402[1:0];
    always @(posedge \clk ) begin
        if (\rst ) begin
            __n8 <= _e_3400;
        end
        else begin
            __n8 <= _e_3401;
        end
    end
    assign __n9 = \write [38:0];
    assign _e_26999 = \write [39] == 1'd1;
    assign _e_27001 = _e_26999 && _e_27000;
    assign _e_27002 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_27001, _e_27002})
            2'b1?: _e_26994 = _e_26996;
            2'b01: _e_26994 = _e_26998;
            2'b?: _e_26994 = 1'dx;
        endcase
    end
    assign _e_27010 = {_e_26994};
    assign _e_27009 = ~_e_27010;
    assign \link_free  = _e_27009;
    assign _e_3413 = __n8 == _e_3415;
    assign _e_27020 = {\link_free };
    assign _e_27021 = {_e_3413};
    assign _e_27019 = _e_27020 & _e_27021;
    assign _e_3411 = _e_27019;
    assign _e_3416 = \s0 [228:195];
    (* src = "src/core.spade:372,14" *)
    
    \ferisc::core::rx_link  \rx_link_0 (.m_i(_e_3410), .turn_i(_e_3411), .rx_i(_e_3416), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l0 ));
    assign _e_3427 = __n8 == _e_3429;
    assign _e_27032 = {\link_free };
    assign _e_27033 = {_e_3427};
    assign _e_27031 = _e_27032 & _e_27033;
    assign _e_3425 = _e_27031;
    assign _e_3430 = \s1 [228:195];
    (* src = "src/core.spade:373,14" *)
    
    \ferisc::core::rx_link  \rx_link_1 (.m_i(_e_3424), .turn_i(_e_3425), .rx_i(_e_3430), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l1 ));
    assign _e_27040 = __n8 == _e_3443;
    assign _e_27044 = {\link_free };
    assign _e_27045 = {_e_27040};
    assign _e_27043 = _e_27044 & _e_27045;
    assign _e_3439 = _e_27043;
    assign _e_3444 = \s2 [228:195];
    (* src = "src/core.spade:374,14" *)
    
    \ferisc::core::rx_link  \rx_link_2 (.m_i(_e_3438), .turn_i(_e_3439), .rx_i(_e_3444), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l2 ));
    assign _e_3455 = __n8 == _e_3457;
    assign _e_27056 = {\link_free };
    assign _e_27057 = {_e_3455};
    assign _e_27055 = _e_27056 & _e_27057;
    assign _e_27054 = _e_27055;
    assign _e_3458 = \s3 [228:195];
    (* src = "src/core.spade:375,14" *)
    
    \ferisc::core::rx_link  \rx_link_3 (.m_i(_e_3452), .turn_i(_e_27054), .rx_i(_e_3458), .s0_i(\s0 ), .s1_i(\s1 ), .s2_i(\s2 ), .s3_i(\s3 ), .output__(\l3 ));
    assign _e_6673 = __n8 == _e_6674;
    assign _e_3469 = \s0 [228:195];
    assign _e_3468 = _e_3469[33:2];
    assign _e_6675 = __n8 == _e_6676;
    assign _e_3473 = \s1 [228:195];
    assign _e_3472 = _e_3473[33:2];
    assign _e_6677 = __n8 == _e_6678;
    assign _e_3477 = \s2 [228:195];
    assign _e_3476 = _e_3477[33:2];
    assign _e_3481 = \s3 [228:195];
    assign _e_3480 = _e_3481[33:2];
    always_comb begin
        priority casez ({_e_6673, _e_6675, _e_6677, _e_6679})
            4'b1???: \link_word  = _e_3468;
            4'b01??: \link_word  = _e_3472;
            4'b001?: \link_word  = _e_3476;
            4'b0001: \link_word  = _e_3480;
            4'b?: \link_word  = 32'dx;
        endcase
    end
    assign _e_3488 = \write [38:0];
    assign __n10 = _e_3488[38:32];
    assign d_n1 = _e_3488[31:0];
    assign _e_6681 = \write [39] == 1'd1;
    assign _e_6685 = _e_6683 && _e_6684;
    assign _e_6686 = _e_6681 && _e_6685;
    assign _e_6688 = \write [39] == 1'd0;
    always_comb begin
        priority casez ({_e_6686, _e_6688})
            2'b1?: \bus  = d_n1;
            2'b01: \bus  = \link_word ;
            2'b?: \bus  = 32'dx;
        endcase
    end
    assign _e_3505 = {1'd1, _e_3506};
    (* src = "src/core.spade:378,77" *)
    
    \std::option::impl#42::eq[2230]  \eq_3 (.self_i(\popped ), .rhs_i(_e_3505), .output__(_e_3503));
    (* src = "src/core.spade:378,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_0 (.l_i(\l0 ), .host_pop_i(_e_3503), .output__(_e_3501));
    (* src = "src/core.spade:379,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_0 (.s_i(\s0 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3507));
    (* src = "src/core.spade:380,9" *)
    
    \ferisc::core::bit4  \bit4_8 (.v_i(\enable ), .i_i(_e_3515), .output__(_e_3513));
    (* src = "src/core.spade:380,29" *)
    
    \ferisc::core::bit4  \bit4_9 (.v_i(\restart ), .i_i(_e_3518), .output__(_e_3516));
    assign _e_3524 = \host [67:61];
    (* src = "src/core.spade:378,14" *)
    
    \ferisc::core::slot[2236]  \slot_0 (.clk_i(\clk ), .depth_i(_e_3496), .rst_i(\rst ), .n_i(_e_3498), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3501), .link_take_i(_e_3507), .enable_i(_e_3513), .restart_i(_e_3516), .fetched_i(\q0 ), .hold_i(\hold0 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_3524), .output__(\s0 ));
    assign _e_3538 = {1'd1, _e_3539};
    (* src = "src/core.spade:381,77" *)
    
    \std::option::impl#42::eq[2230]  \eq_4 (.self_i(\popped ), .rhs_i(_e_3538), .output__(_e_3536));
    (* src = "src/core.spade:381,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_1 (.l_i(\l1 ), .host_pop_i(_e_3536), .output__(_e_3534));
    (* src = "src/core.spade:382,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_1 (.s_i(\s1 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3540));
    (* src = "src/core.spade:383,9" *)
    
    \ferisc::core::bit4  \bit4_10 (.v_i(\enable ), .i_i(_e_3548), .output__(_e_3546));
    (* src = "src/core.spade:383,29" *)
    
    \ferisc::core::bit4  \bit4_11 (.v_i(\restart ), .i_i(_e_3551), .output__(_e_3549));
    assign _e_3557 = \host [67:61];
    (* src = "src/core.spade:381,14" *)
    
    \ferisc::core::slot[2236]  \slot_1 (.clk_i(\clk ), .depth_i(_e_3529), .rst_i(\rst ), .n_i(_e_3531), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3534), .link_take_i(_e_3540), .enable_i(_e_3546), .restart_i(_e_3549), .fetched_i(\q1 ), .hold_i(\hold1 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_3557), .output__(\s1 ));
    assign _e_3571 = {1'd1, _e_3572};
    (* src = "src/core.spade:384,77" *)
    
    \std::option::impl#42::eq[2230]  \eq_5 (.self_i(\popped ), .rhs_i(_e_3571), .output__(_e_3569));
    (* src = "src/core.spade:384,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_2 (.l_i(\l2 ), .host_pop_i(_e_3569), .output__(_e_3567));
    (* src = "src/core.spade:385,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_2 (.s_i(\s2 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3573));
    (* src = "src/core.spade:386,9" *)
    
    \ferisc::core::bit4  \bit4_12 (.v_i(\enable ), .i_i(_e_3581), .output__(_e_3579));
    (* src = "src/core.spade:386,29" *)
    
    \ferisc::core::bit4  \bit4_13 (.v_i(\restart ), .i_i(_e_3584), .output__(_e_3582));
    assign _e_3590 = \host [67:61];
    (* src = "src/core.spade:384,14" *)
    
    \ferisc::core::slot[2236]  \slot_2 (.clk_i(\clk ), .depth_i(_e_3562), .rst_i(\rst ), .n_i(_e_3564), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3567), .link_take_i(_e_3573), .enable_i(_e_3579), .restart_i(_e_3582), .fetched_i(\q2 ), .hold_i(\hold2 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_3590), .output__(\s2 ));
    assign _e_3604 = {1'd1, _e_3605};
    (* src = "src/core.spade:387,77" *)
    
    \std::option::impl#42::eq[2230]  \eq_6 (.self_i(\popped ), .rhs_i(_e_3604), .output__(_e_3602));
    (* src = "src/core.spade:387,66" *)
    
    \ferisc::core::rx_pop  \rx_pop_3 (.l_i(\l3 ), .host_pop_i(_e_3602), .output__(_e_3600));
    (* src = "src/core.spade:388,9" *)
    
    \ferisc::core::tx_link_take  \tx_link_take_3 (.s_i(\s3 ), .l0_i(\l0 ), .l1_i(\l1 ), .l2_i(\l2 ), .l3_i(\l3 ), .output__(_e_3606));
    (* src = "src/core.spade:389,9" *)
    
    \ferisc::core::bit4  \bit4_14 (.v_i(\enable ), .i_i(_e_3614), .output__(_e_3612));
    (* src = "src/core.spade:389,29" *)
    
    \ferisc::core::bit4  \bit4_15 (.v_i(\restart ), .i_i(_e_3617), .output__(_e_3615));
    assign _e_3623 = \host [67:61];
    (* src = "src/core.spade:387,14" *)
    
    \ferisc::core::slot[2236]  \slot_3 (.clk_i(\clk ), .depth_i(_e_3595), .rst_i(\rst ), .n_i(_e_3597), .wr_addr_i(\wr_addr ), .wr_data_i(\bus ), .rx_pop_i(_e_3600), .link_take_i(_e_3606), .enable_i(_e_3612), .restart_i(_e_3615), .fetched_i(\q3 ), .hold_i(\hold3 ), .in_vec_i(\in_vec ), .irq_i(\irq ), .time_i(\time ), .rd_addr_i(_e_3623), .output__(\s3 ));
    (* src = "src/core.spade:392,48" *)
    
    \ferisc::core::addr_irq  \addr_irq_0 (.output__(_e_3630));
    assign _e_3629 = {1'd1, _e_3630};
    (* src = "src/core.spade:392,32" *)
    
    \std::option::impl#42::eq[2230]  \eq_7 (.self_i(\wr_addr ), .rhs_i(_e_3629), .output__(_e_3627));
    assign _e_3632 = \wr_data [7:0];
    assign \host_clr  = _e_3627 ? _e_3632 : _e_3635;
    (* src = "src/core.spade:393,48" *)
    
    \ferisc::core::addr_irq_force  \addr_irq_force_0 (.output__(_e_3641));
    assign _e_3640 = {1'd1, _e_3641};
    (* src = "src/core.spade:393,32" *)
    
    \std::option::impl#42::eq[2230]  \eq_8 (.self_i(\wr_addr ), .rhs_i(_e_3640), .output__(_e_3638));
    assign _e_3643 = \wr_data [7:0];
    assign \host_set  = _e_3638 ? _e_3643 : _e_3646;
    assign _e_3654 = \s0 [397:263];
    assign _e_3653 = _e_3654[2];
    (* src = "src/core.spade:396,9" *)
    
    \ferisc::core::bit_at  \bit_at_0 (.v_i(_e_3653), .s_i(_e_3656), .output__(_e_3652));
    assign _e_3659 = \s1 [397:263];
    assign _e_3658 = _e_3659[2];
    (* src = "src/core.spade:396,41" *)
    
    \ferisc::core::bit_at  \bit_at_1 (.v_i(_e_3658), .s_i(_e_3661), .output__(_e_3657));
    assign lhs_n1 = _e_3652;
    assign rhs_n1 = _e_3657;
    assign _e_27067 = lhs_n1 | rhs_n1;
    assign _e_3651 = _e_27067;
    assign _e_3664 = \s2 [397:263];
    assign _e_3663 = _e_3664[2];
    (* src = "src/core.spade:397,11" *)
    
    \ferisc::core::bit_at  \bit_at_2 (.v_i(_e_3663), .s_i(_e_3666), .output__(_e_3662));
    assign lhs_n2 = _e_3651;
    assign rhs_n2 = _e_3662;
    assign _e_27075 = lhs_n2 | rhs_n2;
    assign _e_3650 = _e_27075;
    assign _e_3669 = \s3 [397:263];
    assign _e_3668 = _e_3669[2];
    (* src = "src/core.spade:397,43" *)
    
    \ferisc::core::bit_at  \bit_at_3 (.v_i(_e_3668), .s_i(_e_3671), .output__(_e_3667));
    assign lhs_n3 = _e_3650;
    assign rhs_n3 = _e_3667;
    assign _e_27083 = lhs_n3 | rhs_n3;
    assign _e_3649 = _e_27083;
    assign \stuff_set  = _e_3649[7:0];
    assign _e_3679 = \s0 [397:263];
    assign _e_3678 = _e_3679[19:12];
    assign _e_3682 = \s1 [397:263];
    assign _e_3681 = _e_3682[19:12];
    assign lhs_n4 = _e_3678;
    assign rhs_n4 = _e_3681;
    assign _e_27091 = lhs_n4 | rhs_n4;
    assign _e_27090 = _e_27091;
    assign _e_3685 = \s2 [397:263];
    assign _e_3684 = _e_3685[19:12];
    assign lhs_n5 = _e_27090;
    assign rhs_n5 = _e_3684;
    assign _e_27099 = lhs_n5 | rhs_n5;
    assign _e_27098 = _e_27099;
    assign _e_3688 = \s3 [397:263];
    assign _e_3687 = _e_3688[19:12];
    assign lhs_n6 = _e_27098;
    assign rhs_n6 = _e_3687;
    assign _e_27107 = lhs_n6 | rhs_n6;
    assign _e_27106 = _e_27107;
    assign lhs_n7 = _e_27106;
    assign rhs_n7 = \host_set ;
    assign _e_27115 = lhs_n7 | rhs_n7;
    assign _e_3674 = _e_27115;
    assign lhs_n8 = _e_3674;
    assign rhs_n8 = \stuff_set ;
    assign _e_27123 = lhs_n8 | rhs_n8;
    assign \irq_set  = _e_27123;
    assign _e_3698 = \s0 [397:263];
    assign _e_3697 = _e_3698[11:4];
    assign _e_3701 = \s1 [397:263];
    assign _e_3700 = _e_3701[11:4];
    assign lhs_n9 = _e_3697;
    assign rhs_n9 = _e_3700;
    assign _e_27131 = lhs_n9 | rhs_n9;
    assign _e_3696 = _e_27131;
    assign _e_3704 = \s2 [397:263];
    assign _e_3703 = _e_3704[11:4];
    assign lhs_n10 = _e_3696;
    assign rhs_n10 = _e_3703;
    assign _e_27139 = lhs_n10 | rhs_n10;
    assign _e_27138 = _e_27139;
    assign _e_3707 = \s3 [397:263];
    assign _e_3706 = _e_3707[11:4];
    assign lhs_n11 = _e_27138;
    assign rhs_n11 = _e_3706;
    assign _e_27147 = lhs_n11 | rhs_n11;
    assign _e_3694 = _e_27147;
    assign lhs_n12 = _e_3694;
    assign rhs_n12 = \host_clr ;
    assign _e_27155 = lhs_n12 | rhs_n12;
    assign \irq_clr  = _e_27155;
    assign \bits  = \irq_clr ;
    assign _e_27162 = ~\bits ;
    assign _e_3718 = _e_27162;
    assign lhs_n13 = \irq ;
    assign rhs_n13 = _e_3718;
    assign _e_27169 = lhs_n13 & rhs_n13;
    assign _e_3716 = _e_27169;
    assign lhs_n14 = _e_3716;
    assign rhs_n14 = \irq_set ;
    assign _e_27177 = lhs_n14 | rhs_n14;
    assign _e_3715 = _e_27177;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \irq  <= _e_3714;
        end
        else begin
            \irq  <= _e_3715;
        end
    end
    assign _e_3723 = \s0 [397:263];
    assign _e_3722 = _e_3723[117:102];
    assign _e_3726 = \s0 [397:263];
    assign _e_3725 = _e_3726[101:86];
    assign _e_3729 = \s1 [397:263];
    assign _e_3728 = _e_3729[117:102];
    assign _e_3732 = \s1 [397:263];
    assign _e_3731 = _e_3732[101:86];
    (* src = "src/core.spade:406,24" *)
    
    \ferisc::core::combine  \combine_0 (.lo_mask_i(_e_3722), .lo_val_i(_e_3725), .hi_mask_i(_e_3728), .hi_val_i(_e_3731), .output__(_e_3721));
    assign \o01m  = _e_3721[31:16];
    assign \o01v  = _e_3721[15:0];
    assign _e_3739 = \s2 [397:263];
    assign _e_3738 = _e_3739[117:102];
    assign _e_3742 = \s2 [397:263];
    assign _e_3741 = _e_3742[101:86];
    assign _e_3745 = \s3 [397:263];
    assign _e_3744 = _e_3745[117:102];
    assign _e_3748 = \s3 [397:263];
    assign _e_3747 = _e_3748[101:86];
    (* src = "src/core.spade:407,24" *)
    
    \ferisc::core::combine  \combine_1 (.lo_mask_i(_e_3738), .lo_val_i(_e_3741), .hi_mask_i(_e_3744), .hi_val_i(_e_3747), .output__(_e_3752));
    assign \o23m  = _e_3752[31:16];
    assign \o23v  = _e_3752[15:0];
    (* src = "src/core.spade:408,26" *)
    
    \ferisc::core::combine  \combine_2 (.lo_mask_i(\o01m ), .lo_val_i(\o01v ), .hi_mask_i(\o23m ), .hi_val_i(\o23v ), .output__(_e_3753));
    assign \out_m  = _e_3753[31:16];
    assign \out_v  = _e_3753[15:0];
    assign _e_3763 = \s0 [397:263];
    assign _e_3762 = _e_3763[85:70];
    assign _e_3766 = \s0 [397:263];
    assign _e_3765 = _e_3766[69:54];
    assign _e_3769 = \s1 [397:263];
    assign _e_3768 = _e_3769[85:70];
    assign _e_3772 = \s1 [397:263];
    assign _e_3771 = _e_3772[69:54];
    (* src = "src/core.spade:409,24" *)
    
    \ferisc::core::combine  \combine_3 (.lo_mask_i(_e_3762), .lo_val_i(_e_3765), .hi_mask_i(_e_3768), .hi_val_i(_e_3771), .output__(_e_3776));
    assign \d01m  = _e_3776[31:16];
    assign \d01v  = _e_3776[15:0];
    assign _e_3779 = \s2 [397:263];
    assign _e_3778 = _e_3779[85:70];
    assign _e_3782 = \s2 [397:263];
    assign _e_3781 = _e_3782[69:54];
    assign _e_3785 = \s3 [397:263];
    assign _e_3784 = _e_3785[85:70];
    assign _e_3788 = \s3 [397:263];
    assign _e_3787 = _e_3788[69:54];
    (* src = "src/core.spade:410,24" *)
    
    \ferisc::core::combine  \combine_4 (.lo_mask_i(_e_3778), .lo_val_i(_e_3781), .hi_mask_i(_e_3784), .hi_val_i(_e_3787), .output__(_e_3777));
    assign \d23m  = _e_3777[31:16];
    assign \d23v  = _e_3777[15:0];
    (* src = "src/core.spade:411,26" *)
    
    \ferisc::core::combine  \combine_5 (.lo_mask_i(\d01m ), .lo_val_i(\d01v ), .hi_mask_i(\d23m ), .hi_val_i(\d23v ), .output__(_e_3800));
    assign \dir_m  = _e_3800[31:16];
    assign \dir_v  = _e_3800[15:0];
    (* src = "src/core.spade:412,51" *)
    
    \ferisc::core::merge  \merge_0 (.v_i(\pad_out ), .mask_i(\out_m ), .val_i(\out_v ), .output__(_e_3805));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_out  <= _e_3804;
        end
        else begin
            \pad_out  <= _e_3805;
        end
    end
    (* src = "src/core.spade:413,51" *)
    
    \ferisc::core::merge  \merge_1 (.v_i(\pad_dir ), .mask_i(\dir_m ), .val_i(\dir_v ), .output__(_e_3813));
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pad_dir  <= _e_3812;
        end
        else begin
            \pad_dir  <= _e_3813;
        end
    end
    assign a_n4 = \host [67:61];
    assign _e_3824 = a_n4 == _e_3826;
    assign _e_3828 = \s0 [228:195];
    assign _e_3827 = _e_3828[1];
    assign _e_27186 = {_e_3824};
    assign _e_27187 = {_e_3827};
    assign _e_27185 = _e_27186 & _e_27187;
    assign _e_3823 = _e_27185;
    assign _e_27194 = a_n4 == _e_3833;
    assign _e_3835 = \s1 [228:195];
    assign _e_3834 = _e_3835[1];
    assign _e_27198 = {_e_27194};
    assign _e_27199 = {_e_3834};
    assign _e_27197 = _e_27198 & _e_27199;
    assign _e_27196 = _e_27197;
    assign _e_27208 = {_e_3823};
    assign _e_27209 = {_e_27196};
    assign _e_27207 = _e_27208 | _e_27209;
    assign _e_3822 = _e_27207;
    assign _e_3838 = a_n4 == _e_3840;
    assign _e_3842 = \s2 [228:195];
    assign _e_3841 = _e_3842[1];
    assign _e_27220 = {_e_3838};
    assign _e_27221 = {_e_3841};
    assign _e_27219 = _e_27220 & _e_27221;
    assign _e_3837 = _e_27219;
    assign _e_27230 = {_e_3822};
    assign _e_27231 = {_e_3837};
    assign _e_27229 = _e_27230 | _e_27231;
    assign _e_3821 = _e_27229;
    assign _e_3845 = a_n4 == _e_3847;
    assign _e_3849 = \s3 [228:195];
    assign _e_3848 = _e_3849[1];
    assign _e_27242 = {_e_3845};
    assign _e_27243 = {_e_3848};
    assign _e_27241 = _e_27242 & _e_27243;
    assign _e_3844 = _e_27241;
    assign _e_27252 = {_e_3821};
    assign _e_27253 = {_e_3844};
    assign _e_27251 = _e_27252 | _e_27253;
    assign \rx_empty_at_a  = _e_27251;
    assign _e_3857 = \host [12];
    assign _e_3856 = _e_3857 ? \rx_empty_at_a  : \read_empty ;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \read_empty  <= _e_3855;
        end
        else begin
            \read_empty  <= _e_3856;
        end
    end
    assign _e_3871 = \host [11:4];
    assign \r  = _e_3871[6:0];
    assign _e_6690 = _e_3871[7] == 1'd1;
    assign _e_6692 = _e_6690 && _e_6691;
    assign _e_3868 = {\read_empty , \r };
    assign _e_6694 = _e_3871[7] == 1'd0;
    assign _e_3872 = {_e_3873, _e_3874};
    always_comb begin
        priority casez ({_e_6692, _e_6694})
            2'b1?: _e_3877 = _e_3868;
            2'b01: _e_3877 = _e_3872;
            2'b?: _e_3877 = 8'dx;
        endcase
    end
    assign \under  = _e_3877[7];
    assign \read_at  = _e_3877[6:0];
    assign _e_3899 = \s0 [397:263];
    assign _e_3898 = _e_3899[134];
    (* src = "src/core.spade:427,9" *)
    
    \ferisc::core::bit_at  \bit_at_4 (.v_i(_e_3898), .s_i(_e_3901), .output__(_e_3897));
    assign _e_3904 = \s1 [397:263];
    assign _e_3903 = _e_3904[134];
    (* src = "src/core.spade:427,36" *)
    
    \ferisc::core::bit_at  \bit_at_5 (.v_i(_e_3903), .s_i(_e_3906), .output__(_e_3902));
    assign lhs_n15 = _e_3897;
    assign rhs_n15 = _e_3902;
    assign _e_27263 = lhs_n15 | rhs_n15;
    assign _e_3896 = _e_27263;
    assign _e_3909 = \s2 [397:263];
    assign _e_3908 = _e_3909[134];
    (* src = "src/core.spade:427,63" *)
    
    \ferisc::core::bit_at  \bit_at_6 (.v_i(_e_3908), .s_i(_e_3911), .output__(_e_3907));
    assign lhs_n16 = _e_3896;
    assign rhs_n16 = _e_3907;
    assign _e_27271 = lhs_n16 | rhs_n16;
    assign _e_3895 = _e_27271;
    assign _e_3914 = \s3 [397:263];
    assign _e_3913 = _e_3914[134];
    (* src = "src/core.spade:427,90" *)
    
    \ferisc::core::bit_at  \bit_at_7 (.v_i(_e_3913), .s_i(_e_3916), .output__(_e_3912));
    assign lhs_n17 = _e_3895;
    assign rhs_n17 = _e_3912;
    assign _e_27279 = lhs_n17 | rhs_n17;
    assign _e_3894 = _e_27279;
    assign _e_3920 = \read_at  == _e_3922;
    assign _e_27288 = {\under };
    assign _e_27289 = {_e_3920};
    assign _e_27287 = _e_27288 & _e_27289;
    assign _e_3918 = _e_27287;
    (* src = "src/core.spade:428,11" *)
    
    \ferisc::core::bit_at  \bit_at_8 (.v_i(_e_3918), .s_i(_e_3923), .output__(_e_3917));
    assign lhs_n18 = _e_3894;
    assign rhs_n18 = _e_3917;
    assign _e_27299 = lhs_n18 | rhs_n18;
    assign _e_3893 = _e_27299;
    assign _e_27304 = \read_at  == _e_3929;
    assign _e_27308 = {\under };
    assign _e_27309 = {_e_27304};
    assign _e_27307 = _e_27308 & _e_27309;
    assign _e_3925 = _e_27307;
    (* src = "src/core.spade:428,52" *)
    
    \ferisc::core::bit_at  \bit_at_9 (.v_i(_e_3925), .s_i(_e_3930), .output__(_e_3924));
    assign lhs_n19 = _e_3893;
    assign rhs_n19 = _e_3924;
    assign _e_27319 = lhs_n19 | rhs_n19;
    assign _e_3892 = _e_27319;
    assign _e_27324 = \read_at  == _e_3936;
    assign _e_27328 = {\under };
    assign _e_27329 = {_e_27324};
    assign _e_27327 = _e_27328 & _e_27329;
    assign _e_3932 = _e_27327;
    (* src = "src/core.spade:429,11" *)
    
    \ferisc::core::bit_at  \bit_at_10 (.v_i(_e_3932), .s_i(_e_3937), .output__(_e_3931));
    assign lhs_n20 = _e_3892;
    assign rhs_n20 = _e_3931;
    assign _e_27339 = lhs_n20 | rhs_n20;
    assign _e_27338 = _e_27339;
    assign _e_3941 = \read_at  == _e_3943;
    assign _e_27348 = {\under };
    assign _e_27349 = {_e_3941};
    assign _e_27347 = _e_27348 & _e_27349;
    assign _e_3939 = _e_27347;
    (* src = "src/core.spade:429,52" *)
    
    \ferisc::core::bit_at  \bit_at_11 (.v_i(_e_3939), .s_i(_e_3944), .output__(_e_3938));
    assign lhs_n21 = _e_27338;
    assign rhs_n21 = _e_3938;
    assign _e_27359 = lhs_n21 | rhs_n21;
    assign _e_27358 = _e_27359;
    assign _e_3947 = \s0 [397:263];
    assign _e_3946 = _e_3947[1];
    (* src = "src/core.spade:430,11" *)
    
    \ferisc::core::bit_at  \bit_at_12 (.v_i(_e_3946), .s_i(_e_3949), .output__(_e_3945));
    assign lhs_n22 = _e_27358;
    assign rhs_n22 = _e_3945;
    assign _e_27367 = lhs_n22 | rhs_n22;
    assign _e_3889 = _e_27367;
    assign _e_3952 = \s1 [397:263];
    assign _e_3951 = _e_3952[1];
    (* src = "src/core.spade:430,42" *)
    
    \ferisc::core::bit_at  \bit_at_13 (.v_i(_e_3951), .s_i(_e_3954), .output__(_e_3950));
    assign lhs_n23 = _e_3889;
    assign rhs_n23 = _e_3950;
    assign _e_27375 = lhs_n23 | rhs_n23;
    assign _e_27374 = _e_27375;
    assign _e_3957 = \s2 [397:263];
    assign _e_3956 = _e_3957[1];
    (* src = "src/core.spade:430,73" *)
    
    \ferisc::core::bit_at  \bit_at_14 (.v_i(_e_3956), .s_i(_e_3959), .output__(_e_3955));
    assign lhs_n24 = _e_27374;
    assign rhs_n24 = _e_3955;
    assign _e_27383 = lhs_n24 | rhs_n24;
    assign _e_27382 = _e_27383;
    assign _e_3962 = \s3 [397:263];
    assign _e_3961 = _e_3962[1];
    (* src = "src/core.spade:430,105" *)
    
    \ferisc::core::bit_at  \bit_at_15 (.v_i(_e_3961), .s_i(_e_3964), .output__(_e_3960));
    assign lhs_n25 = _e_27382;
    assign rhs_n25 = _e_3960;
    assign _e_27391 = lhs_n25 | rhs_n25;
    assign _e_27390 = _e_27391;
    assign _e_3969 = {1'd1, _e_3970};
    (* src = "src/core.spade:431,18" *)
    
    \std::option::impl#42::eq[2230]  \eq_9 (.self_i(\wr_addr ), .rhs_i(_e_3969), .output__(_e_3967));
    assign _e_3972 = \s0 [262:229];
    assign _e_3971 = _e_3972[0];
    assign _e_27398 = {_e_3967};
    assign _e_27399 = {_e_3971};
    assign _e_27397 = _e_27398 & _e_27399;
    assign _e_3966 = _e_27397;
    (* src = "src/core.spade:431,11" *)
    
    \ferisc::core::bit_at  \bit_at_16 (.v_i(_e_3966), .s_i(_e_3974), .output__(_e_3965));
    assign lhs_n26 = _e_27390;
    assign rhs_n26 = _e_3965;
    assign _e_27409 = lhs_n26 | rhs_n26;
    assign _e_3885 = _e_27409;
    assign _e_3979 = {1'd1, _e_3980};
    (* src = "src/core.spade:431,71" *)
    
    \std::option::impl#42::eq[2230]  \eq_10 (.self_i(\wr_addr ), .rhs_i(_e_3979), .output__(_e_3977));
    assign _e_3982 = \s1 [262:229];
    assign _e_3981 = _e_3982[0];
    assign _e_27416 = {_e_3977};
    assign _e_27417 = {_e_3981};
    assign _e_27415 = _e_27416 & _e_27417;
    assign _e_3976 = _e_27415;
    (* src = "src/core.spade:431,64" *)
    
    \ferisc::core::bit_at  \bit_at_17 (.v_i(_e_3976), .s_i(_e_3984), .output__(_e_3975));
    assign lhs_n27 = _e_3885;
    assign rhs_n27 = _e_3975;
    assign _e_27427 = lhs_n27 | rhs_n27;
    assign _e_3884 = _e_27427;
    assign _e_3989 = {1'd1, _e_3990};
    (* src = "src/core.spade:432,18" *)
    
    \std::option::impl#42::eq[2230]  \eq_11 (.self_i(\wr_addr ), .rhs_i(_e_3989), .output__(_e_3987));
    assign _e_3992 = \s2 [262:229];
    assign _e_3991 = _e_3992[0];
    assign _e_27434 = {_e_3987};
    assign _e_27435 = {_e_3991};
    assign _e_27433 = _e_27434 & _e_27435;
    assign _e_27432 = _e_27433;
    (* src = "src/core.spade:432,11" *)
    
    \ferisc::core::bit_at  \bit_at_18 (.v_i(_e_27432), .s_i(_e_3994), .output__(_e_3985));
    assign lhs_n28 = _e_3884;
    assign rhs_n28 = _e_3985;
    assign _e_27445 = lhs_n28 | rhs_n28;
    assign _e_3883 = _e_27445;
    assign _e_3999 = {1'd1, _e_4000};
    (* src = "src/core.spade:432,71" *)
    
    \std::option::impl#42::eq[2230]  \eq_12 (.self_i(\wr_addr ), .rhs_i(_e_3999), .output__(_e_3997));
    assign _e_4002 = \s3 [262:229];
    assign _e_4001 = _e_4002[0];
    assign _e_27452 = {_e_3997};
    assign _e_27453 = {_e_4001};
    assign _e_27451 = _e_27452 & _e_27453;
    assign _e_3996 = _e_27451;
    (* src = "src/core.spade:432,64" *)
    
    \ferisc::core::bit_at  \bit_at_19 (.v_i(_e_3996), .s_i(_e_4004), .output__(_e_3995));
    assign lhs_n29 = _e_3883;
    assign rhs_n29 = _e_3995;
    assign _e_27463 = lhs_n29 | rhs_n29;
    assign _e_3882 = _e_27463;
    assign _e_4007 = \s0 [397:263];
    assign _e_4006 = _e_4007[0];
    (* src = "src/core.spade:433,11" *)
    
    \ferisc::core::bit_at  \bit_at_20 (.v_i(_e_4006), .s_i(_e_4009), .output__(_e_4005));
    assign lhs_n30 = _e_3882;
    assign rhs_n30 = _e_4005;
    assign _e_27471 = lhs_n30 | rhs_n30;
    assign _e_3881 = _e_27471;
    assign _e_4012 = \s1 [397:263];
    assign _e_4011 = _e_4012[0];
    (* src = "src/core.spade:433,43" *)
    
    \ferisc::core::bit_at  \bit_at_21 (.v_i(_e_4011), .s_i(_e_4014), .output__(_e_4010));
    assign lhs_n31 = _e_3881;
    assign rhs_n31 = _e_4010;
    assign _e_27479 = lhs_n31 | rhs_n31;
    assign _e_27478 = _e_27479;
    assign _e_4017 = \s2 [397:263];
    assign _e_4016 = _e_4017[0];
    (* src = "src/core.spade:433,75" *)
    
    \ferisc::core::bit_at  \bit_at_22 (.v_i(_e_4016), .s_i(_e_4019), .output__(_e_4015));
    assign lhs_n32 = _e_27478;
    assign rhs_n32 = _e_4015;
    assign _e_27487 = lhs_n32 | rhs_n32;
    assign _e_3879 = _e_27487;
    assign _e_4022 = \s3 [397:263];
    assign _e_4021 = _e_4022[0];
    (* src = "src/core.spade:433,107" *)
    
    \ferisc::core::bit_at  \bit_at_23 (.v_i(_e_4021), .s_i(_e_4024), .output__(_e_4020));
    assign lhs_n33 = _e_3879;
    assign rhs_n33 = _e_4020;
    assign _e_27495 = lhs_n33 | rhs_n33;
    assign \fdebug_set  = _e_27495;
    (* src = "src/core.spade:434,41" *)
    
    \ferisc::core::addr_fdebug  \addr_fdebug_0 (.output__(_e_4030));
    assign _e_4029 = {1'd1, _e_4030};
    (* src = "src/core.spade:434,25" *)
    
    \std::option::impl#42::eq[2230]  \eq_13 (.self_i(\wr_addr ), .rhs_i(_e_4029), .output__(_e_4027));
    assign \fdebug_clr  = _e_4027 ? \wr_data  : _e_4034;
    assign bits_n1 = \fdebug_clr ;
    assign _e_27502 = ~bits_n1;
    assign _e_27501 = _e_27502;
    assign lhs_n34 = \fdebug ;
    assign rhs_n34 = _e_27501;
    assign _e_27509 = lhs_n34 & rhs_n34;
    assign _e_27508 = _e_27509;
    assign lhs_n35 = _e_27508;
    assign rhs_n35 = \fdebug_set ;
    assign _e_27517 = lhs_n35 | rhs_n35;
    assign _e_27516 = _e_27517;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \fdebug  <= _e_4039;
        end
        else begin
            \fdebug  <= _e_27516;
        end
    end
    assign _e_4063 = \s0 [228:195];
    assign _e_4062 = _e_4063[0];
    (* src = "src/core.spade:437,9" *)
    
    \ferisc::core::bit_at  \bit_at_24 (.v_i(_e_4062), .s_i(_e_4065), .output__(_e_4061));
    assign _e_4068 = \s1 [228:195];
    assign _e_4067 = _e_4068[0];
    (* src = "src/core.spade:437,36" *)
    
    \ferisc::core::bit_at  \bit_at_25 (.v_i(_e_4067), .s_i(_e_4070), .output__(_e_4066));
    assign lhs_n36 = _e_4061;
    assign rhs_n36 = _e_4066;
    assign _e_27525 = lhs_n36 | rhs_n36;
    assign _e_4060 = _e_27525;
    assign _e_4073 = \s2 [228:195];
    assign _e_4072 = _e_4073[0];
    (* src = "src/core.spade:437,63" *)
    
    \ferisc::core::bit_at  \bit_at_26 (.v_i(_e_4072), .s_i(_e_4075), .output__(_e_4071));
    assign lhs_n37 = _e_4060;
    assign rhs_n37 = _e_4071;
    assign _e_27533 = lhs_n37 | rhs_n37;
    assign _e_4059 = _e_27533;
    assign _e_4078 = \s3 [228:195];
    assign _e_4077 = _e_4078[0];
    (* src = "src/core.spade:437,90" *)
    
    \ferisc::core::bit_at  \bit_at_27 (.v_i(_e_4077), .s_i(_e_4080), .output__(_e_4076));
    assign lhs_n38 = _e_4059;
    assign rhs_n38 = _e_4076;
    assign _e_27541 = lhs_n38 | rhs_n38;
    assign _e_4058 = _e_27541;
    assign _e_4083 = \s0 [228:195];
    assign _e_4082 = _e_4083[1];
    (* src = "src/core.spade:438,11" *)
    
    \ferisc::core::bit_at  \bit_at_28 (.v_i(_e_4082), .s_i(_e_4085), .output__(_e_4081));
    assign lhs_n39 = _e_4058;
    assign rhs_n39 = _e_4081;
    assign _e_27549 = lhs_n39 | rhs_n39;
    assign _e_4057 = _e_27549;
    assign _e_4088 = \s1 [228:195];
    assign _e_4087 = _e_4088[1];
    (* src = "src/core.spade:438,39" *)
    
    \ferisc::core::bit_at  \bit_at_29 (.v_i(_e_4087), .s_i(_e_4090), .output__(_e_4086));
    assign lhs_n40 = _e_4057;
    assign rhs_n40 = _e_4086;
    assign _e_27557 = lhs_n40 | rhs_n40;
    assign _e_4056 = _e_27557;
    assign _e_4093 = \s2 [228:195];
    assign _e_4092 = _e_4093[1];
    (* src = "src/core.spade:438,67" *)
    
    \ferisc::core::bit_at  \bit_at_30 (.v_i(_e_4092), .s_i(_e_4095), .output__(_e_4091));
    assign lhs_n41 = _e_4056;
    assign rhs_n41 = _e_4091;
    assign _e_27565 = lhs_n41 | rhs_n41;
    assign _e_4055 = _e_27565;
    assign _e_4098 = \s3 [228:195];
    assign _e_4097 = _e_4098[1];
    (* src = "src/core.spade:438,96" *)
    
    \ferisc::core::bit_at  \bit_at_31 (.v_i(_e_4097), .s_i(_e_4100), .output__(_e_4096));
    assign lhs_n42 = _e_4055;
    assign rhs_n42 = _e_4096;
    assign _e_27573 = lhs_n42 | rhs_n42;
    assign _e_27572 = _e_27573;
    assign _e_4103 = \s0 [262:229];
    assign _e_4102 = _e_4103[0];
    (* src = "src/core.spade:439,11" *)
    
    \ferisc::core::bit_at  \bit_at_32 (.v_i(_e_4102), .s_i(_e_4105), .output__(_e_4101));
    assign lhs_n43 = _e_27572;
    assign rhs_n43 = _e_4101;
    assign _e_27581 = lhs_n43 | rhs_n43;
    assign _e_4053 = _e_27581;
    assign _e_4108 = \s1 [262:229];
    assign _e_4107 = _e_4108[0];
    (* src = "src/core.spade:439,39" *)
    
    \ferisc::core::bit_at  \bit_at_33 (.v_i(_e_4107), .s_i(_e_4110), .output__(_e_4106));
    assign lhs_n44 = _e_4053;
    assign rhs_n44 = _e_4106;
    assign _e_27589 = lhs_n44 | rhs_n44;
    assign _e_27588 = _e_27589;
    assign _e_4113 = \s2 [262:229];
    assign _e_4112 = _e_4113[0];
    (* src = "src/core.spade:439,67" *)
    
    \ferisc::core::bit_at  \bit_at_34 (.v_i(_e_4112), .s_i(_e_4115), .output__(_e_4111));
    assign lhs_n45 = _e_27588;
    assign rhs_n45 = _e_4111;
    assign _e_27597 = lhs_n45 | rhs_n45;
    assign _e_27596 = _e_27597;
    assign _e_4118 = \s3 [262:229];
    assign _e_4117 = _e_4118[0];
    (* src = "src/core.spade:439,95" *)
    
    \ferisc::core::bit_at  \bit_at_35 (.v_i(_e_4117), .s_i(_e_4120), .output__(_e_4116));
    assign lhs_n46 = _e_27596;
    assign rhs_n46 = _e_4116;
    assign _e_27605 = lhs_n46 | rhs_n46;
    assign _e_27604 = _e_27605;
    assign _e_4123 = \s0 [262:229];
    assign _e_4122 = _e_4123[1];
    (* src = "src/core.spade:440,11" *)
    
    \ferisc::core::bit_at  \bit_at_36 (.v_i(_e_4122), .s_i(_e_4125), .output__(_e_4121));
    assign lhs_n47 = _e_27604;
    assign rhs_n47 = _e_4121;
    assign _e_27613 = lhs_n47 | rhs_n47;
    assign _e_4049 = _e_27613;
    assign _e_4128 = \s1 [262:229];
    assign _e_4127 = _e_4128[1];
    (* src = "src/core.spade:440,40" *)
    
    \ferisc::core::bit_at  \bit_at_37 (.v_i(_e_4127), .s_i(_e_4130), .output__(_e_4126));
    assign lhs_n48 = _e_4049;
    assign rhs_n48 = _e_4126;
    assign _e_27621 = lhs_n48 | rhs_n48;
    assign _e_4048 = _e_27621;
    assign _e_4133 = \s2 [262:229];
    assign _e_4132 = _e_4133[1];
    (* src = "src/core.spade:440,69" *)
    
    \ferisc::core::bit_at  \bit_at_38 (.v_i(_e_4132), .s_i(_e_4135), .output__(_e_4131));
    assign lhs_n49 = _e_4048;
    assign rhs_n49 = _e_4131;
    assign _e_27629 = lhs_n49 | rhs_n49;
    assign _e_4047 = _e_27629;
    assign _e_4138 = \s3 [262:229];
    assign _e_4137 = _e_4138[1];
    (* src = "src/core.spade:440,98" *)
    
    \ferisc::core::bit_at  \bit_at_39 (.v_i(_e_4137), .s_i(_e_4140), .output__(_e_4136));
    assign lhs_n50 = _e_4047;
    assign rhs_n50 = _e_4136;
    assign _e_27637 = lhs_n50 | rhs_n50;
    assign \fstat  = _e_27637;
    assign _e_4143 = a_n4 < _e_4145;
    assign _e_4147 = {16'b0, \imem_rd_data };
    (* src = "src/core.spade:443,20" *)
    
    \ferisc::core::addr_ctrl  \addr_ctrl_1 (.output__(_e_4152));
    assign _e_27644 = a_n4 == _e_4152;
    assign _e_4154 = {28'b0, \enable };
    (* src = "src/core.spade:445,20" *)
    
    \ferisc::core::addr_fstat  \addr_fstat_0 (.output__(_e_4159));
    assign _e_27646 = a_n4 == _e_4159;
    (* src = "src/core.spade:447,20" *)
    
    \ferisc::core::addr_irq  \addr_irq_1 (.output__(_e_4165));
    assign _e_4163 = a_n4 == _e_4165;
    assign _e_4167 = {24'b0, \irq };
    (* src = "src/core.spade:449,20" *)
    
    \ferisc::core::addr_padout  \addr_padout_0 (.output__(_e_4172));
    assign _e_27650 = a_n4 == _e_4172;
    (* src = "src/core.spade:450,14" *)
    
    \std::num::impl#32::concat[2209]  \concat_2 (.self_i(\pad_dir ), .other_i(\pad_out ), .output__(_e_4175));
    assign _e_4174 = _e_4175;
    (* src = "src/core.spade:451,20" *)
    
    \ferisc::core::addr_padin  \addr_padin_0 (.output__(_e_4181));
    assign _e_4179 = a_n4 == _e_4181;
    assign _e_4183 = {16'b0, \in_vec };
    (* src = "src/core.spade:453,20" *)
    
    \ferisc::core::addr_id  \addr_id_0 (.output__(_e_4188));
    assign _e_27654 = a_n4 == _e_4188;
    (* src = "src/core.spade:454,9" *)
    
    \ferisc::core::id_value  \id_value_0 (.output__(_e_4190));
    (* src = "src/core.spade:455,20" *)
    
    \ferisc::core::addr_fdebug  \addr_fdebug_1 (.output__(_e_4194));
    assign _e_27656 = a_n4 == _e_4194;
    (* src = "src/core.spade:457,20" *)
    
    \ferisc::core::addr_imem_page  \addr_imem_page_1 (.output__(_e_4200));
    assign _e_4198 = a_n4 == _e_4200;
    assign _e_4202 = {24'b0, \imem_page };
    (* src = "src/core.spade:459,20" *)
    
    \ferisc::core::addr_host_cfg  \addr_host_cfg_1 (.output__(_e_4207));
    assign _e_27660 = a_n4 == _e_4207;
    (* src = "src/core.spade:461,20" *)
    
    \ferisc::core::addr_time  \addr_time_0 (.output__(_e_4213));
    assign _e_4211 = a_n4 == _e_4213;
    assign _e_4220 = \s0 [34:3];
    assign _e_4222 = \s1 [34:3];
    assign lhs_n51 = _e_4220;
    assign rhs_n51 = _e_4222;
    assign _e_27667 = lhs_n51 | rhs_n51;
    assign _e_27666 = _e_27667;
    assign _e_4224 = \s2 [34:3];
    assign lhs_n52 = _e_27666;
    assign rhs_n52 = _e_4224;
    assign _e_27675 = lhs_n52 | rhs_n52;
    assign _e_4218 = _e_27675;
    assign _e_4226 = \s3 [34:3];
    assign lhs_n53 = _e_4218;
    assign rhs_n53 = _e_4226;
    assign _e_27683 = lhs_n53 | rhs_n53;
    assign _e_27682 = _e_27683;
    assign _e_4210 = _e_4211 ? \time  : _e_27682;
    assign _e_4204 = _e_27660 ? \host_cfg  : _e_4210;
    assign _e_4197 = _e_4198 ? _e_4202 : _e_4204;
    assign _e_4191 = _e_27656 ? \fdebug  : _e_4197;
    assign _e_4185 = _e_27654 ? _e_4190 : _e_4191;
    assign _e_4178 = _e_4179 ? _e_4183 : _e_4185;
    assign _e_4169 = _e_27650 ? _e_4174 : _e_4178;
    assign _e_4162 = _e_4163 ? _e_4167 : _e_4169;
    assign _e_4156 = _e_27646 ? \fstat  : _e_4162;
    assign _e_4149 = _e_27644 ? _e_4154 : _e_4156;
    assign \rd_data  = _e_4143 ? _e_4147 : _e_4149;
    (* src = "src/core.spade:468,16" *)
    
    \ferisc::host::host_spi  \host_spi_0 (.clk_i(\clk ), .rst_i(\rst ), .sck_i(\host_sck ), .csn_i(\host_csn ), .din_i(\host_din ), .quad_i(\quad ), .rd_data_i(\rd_data ), .output__(\host ));
    assign _e_4241 = \host [3:0];
    assign _e_4238 = {\pad_out , \pad_dir , _e_4241, \quad };
    assign \link_turn  = __n8;
    assign \rd_sel  = __n7;
    assign output__ = _e_4238;
endmodule


module \ferisc::ram::latch_ram[2276]  (
        input clk_i,
        input we_i,
        input[2:0] addr_i,
        input odd_next_i,
        input[31:0] data_i,
        output[255:0] output__
    );
    `COCOTB_CODE( ferisc::ram::latch_ram[2276] )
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
    logic[255:0] _e_27690;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27691_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27689;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] _e_27689_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[255:0] \q_mut ;
    (* src = "src/ram.spade:30,10" *)
    logic[255:0] _e_4255;
    
    assign _e_27690 = _e_27691_mut;
    assign _e_27689 = {_e_27690};
    assign {_e_27691_mut} = _e_27689_mut;
    assign _e_27689_mut[255:0] = \q_mut ;
    (* src = "src/ram.spade:29,13" *)
    
    ferisc_latch_ram#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_latch_ram_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .odd_next(\odd_next ), .data(\data ), .q(\q_mut ));
    assign _e_4255 = \q_mut ;
    assign output__ = _e_4255;
endmodule


module \ferisc::ram::read_port[2277]  (
        input[255:0] words_i,
        input[2:0] addr_i,
        output[31:0] output__
    );
    `COCOTB_CODE( ferisc::ram::read_port[2277] )
    logic[255:0] \words ;
    assign \words  = words_i;
    logic[2:0] \addr ;
    assign \addr  = addr_i;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27696;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27697_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27695;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] _e_27695_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[31:0] \q_mut ;
    (* src = "src/ram.spade:49,10" *)
    logic[31:0] _e_4265;
    
    assign _e_27696 = _e_27697_mut;
    assign _e_27695 = {_e_27696};
    assign {_e_27697_mut} = _e_27695_mut;
    assign _e_27695_mut[31:0] = \q_mut ;
    (* src = "src/ram.spade:48,13" *)
    
    ferisc_read_port#(.WORDS(8), .AW(3), .WIDTH(32)) \ferisc_read_port_0 (.words(\words ), .addr(\addr ), .q(\q_mut ));
    assign _e_4265 = \q_mut ;
    assign output__ = _e_4265;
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
    logic[15:0] _e_27702;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27703_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27701;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] _e_27701_mut;
    (* src = "<compiler dir>/stdlib/ports.spade:9,5" *)
    logic[15:0] \q_mut ;
    (* src = "src/ram.spade:61,10" *)
    logic[15:0] _e_4277;
    
    assign _e_27702 = _e_27703_mut;
    assign _e_27701 = {_e_27702};
    assign {_e_27703_mut} = _e_27701_mut;
    assign _e_27701_mut[15:0] = \q_mut ;
    (* src = "src/ram.spade:60,13" *)
    
    ferisc_imem \ferisc_imem_0 (.clk(\clk ), .we(\we ), .addr(\addr ), .data(\data ), .q(\q_mut ));
    assign _e_4277 = \q_mut ;
    assign output__ = _e_4277;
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
    logic _e_6695;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_6696_mut;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_4283;
    (* src = "src/fpga.spade:17,34" *)
    logic _e_4283_mut;
    (* src = "src/fpga.spade:17,9" *)
    logic \clk_200 ;
    (* src = "src/fpga.spade:17,9" *)
    logic \clk_200_out_mut ;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6697;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_6698_mut;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_4284;
    (* src = "src/fpga.spade:18,32" *)
    logic _e_4284_mut;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked ;
    (* src = "src/fpga.spade:18,9" *)
    logic \locked_out_mut ;
    localparam[0:0] _e_4294 = 0;
    (* src = "src/fpga.spade:22,18" *)
    reg \locked_meta ;
    localparam[0:0] _e_4298 = 0;
    (* src = "src/fpga.spade:23,18" *)
    reg \locked_sync ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27708;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27707;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic \rst ;
    localparam[15:0] _e_4306 = 0;
    localparam[3:0] _e_4312 = 1;
    localparam[3:0] _e_4314 = 0;
    (* src = "src/fpga.spade:26,69" *)
    logic[3:0] _e_4309;
    (* src = "src/fpga.spade:26,16" *)
    logic[36:0] \pads ;
    (* src = "src/fpga.spade:27,20" *)
    logic[3:0] _e_4319;
    localparam[3:0] _e_4321 = 1;
    logic[3:0] \lhs ;
    logic[3:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[3:0] _e_27717;
    logic[3:0] _e_4318;
    localparam[3:0] _e_4322 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4317;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_4326;
    localparam[15:0] _e_4328 = 8;
    (* src = "src/fpga.spade:28,34" *)
    logic[15:0] _e_4325;
    (* src = "src/fpga.spade:28,28" *)
    logic[3:0] _e_4324;
    localparam[5:0] _e_4330 = 0;
    
    assign _e_6695 = _e_6696_mut;
    assign _e_4283 = {_e_6695};
    assign {_e_6696_mut} = _e_4283_mut;
    assign \clk_200  = _e_4283;
    assign _e_4283_mut = \clk_200_out_mut ;
    
    assign _e_6697 = _e_6698_mut;
    assign _e_4284 = {_e_6697};
    assign {_e_6698_mut} = _e_4284_mut;
    assign \locked  = _e_4284;
    assign _e_4284_mut = \locked_out_mut ;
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
    assign _e_27708 = {\locked_sync };
    assign _e_27707 = ~_e_27708;
    assign \rst  = _e_27707;
    assign _e_4309 = \ja_mosi  ? _e_4312 : _e_4314;
    (* src = "src/fpga.spade:26,16" *)
    
    \ferisc::core::ferisc_core  \ferisc_core_0 (.clk_i(\clk_200 ), .rst_i(\rst ), .in_vec_i(_e_4306), .host_sck_i(\ja_sck ), .host_csn_i(\ja_csn ), .host_din_i(_e_4309), .output__(\pads ));
    assign _e_4319 = \pads [4:1];
    assign \lhs  = _e_4319;
    assign \rhs  = _e_4321;
    assign _e_27717 = \lhs  & \rhs ;
    assign _e_4318 = _e_27717;
    assign _e_4317 = _e_4318 == _e_4322;
    assign \ja_miso_mut  = _e_4317;
    assign _e_4326 = \pads [36:21];
    assign _e_4325 = _e_4326 >> _e_4328;
    assign _e_4324 = _e_4325[3:0];
    assign \leds_4bits_tri_o_mut  = _e_4324;
    assign \rgbleds_6bits_tri_o_mut  = _e_4330;
    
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
    localparam[15:0] _e_4335 = 13;
    (* src = "src/sm.spade:110,31" *)
    logic[15:0] _e_4333;
    (* src = "src/sm.spade:110,25" *)
    logic[2:0] \code ;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27724;
    assign _e_4333 = \instr  >> _e_4335;
    assign \code  = _e_4333[2:0];
    assign _e_27724 = \code  == \op ;
    assign output__ = _e_27724;
endmodule


module \ferisc::sm::count_of  (
        input[4:0] field_i,
        output[5:0] output__
    );
    `COCOTB_CODE( ferisc::sm::count_of )
    logic[4:0] \field ;
    assign \field  = field_i;
    localparam[4:0] _e_4344 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4342;
    localparam[5:0] _e_4346 = 32;
    logic[5:0] _e_4348;
    (* src = "src/sm.spade:116,5" *)
    logic[5:0] _e_4341;
    assign _e_4342 = \field  == _e_4344;
    assign _e_4348 = {1'b0, \field };
    assign _e_4341 = _e_4342 ? _e_4346 : _e_4348;
    assign output__ = _e_4341;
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
    localparam[31:0] _e_4355 = 32'd31;
    (* src = "src/sm.spade:122,21" *)
    logic[31:0] _e_4353;
    localparam[31:0] _e_4356 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4352;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic \feedback ;
    localparam[31:0] _e_4361 = 32'd1;
    (* src = "src/sm.spade:123,19" *)
    logic[31:0] \shifted ;
    logic[31:0] \lhs ;
    logic[31:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:417,34" *)
    logic[31:0] _e_27735;
    logic[31:0] _e_4366;
    (* src = "src/sm.spade:124,5" *)
    logic[31:0] _e_4363;
    assign _e_4353 = \crc  >> _e_4355;
    assign _e_4352 = _e_4353 == _e_4356;
    assign \feedback  = _e_4352 != \d ;
    assign \shifted  = \crc  << _e_4361;
    assign \lhs  = \shifted ;
    assign \rhs  = \poly ;
    assign _e_27735 = \lhs  ^ \rhs ;
    assign _e_4366 = _e_27735;
    assign _e_4363 = \feedback  ? _e_4366 : \shifted ;
    assign output__ = _e_4363;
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
    (* src = "src/sm.spade:129,19" *)
    logic _e_4373;
    (* src = "src/sm.spade:129,31" *)
    logic[16:0] _e_4376;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] \_ ;
    logic _e_27745;
    localparam[0:0] _e_27746 = 1;
    logic _e_27747;
    localparam[0:0] _e_27742 = 1;
    logic _e_27748;
    localparam[0:0] _e_27744 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_4375;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27756;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27757;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27755;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \running ;
    localparam[16:0] _e_4381 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \tick ;
    logic[7:0] _e_4384;
    (* src = "src/sm.spade:137,51" *)
    logic[7:0] _e_4387;
    logic[7:0] _e_4386;
    (* src = "src/sm.spade:137,29" *)
    logic[8:0] \frac_sum ;
    localparam[8:0] _e_4393 = 8;
    (* src = "src/sm.spade:138,37" *)
    logic[8:0] _e_4391;
    logic[16:0] \frac_carry ;
    localparam[16:0] _e_4398 = 0;
    (* src = "src/sm.spade:140,12" *)
    logic _e_4400;
    localparam[16:0] _e_4403 = 0;
    (* src = "src/sm.spade:142,19" *)
    logic _e_4405;
    (* src = "src/sm.spade:145,34" *)
    logic[15:0] _e_4415;
    logic[16:0] _e_4414;
    (* src = "src/sm.spade:145,19" *)
    logic[17:0] _e_4413;
    (* src = "src/sm.spade:145,13" *)
    logic[16:0] _e_4412;
    localparam[16:0] _e_4421 = 1;
    (* src = "src/sm.spade:147,13" *)
    logic[16:0] _e_4419;
    (* src = "src/sm.spade:144,16" *)
    logic[16:0] _e_4409;
    (* src = "src/sm.spade:142,16" *)
    logic[16:0] _e_4404;
    (* src = "src/sm.spade:140,9" *)
    logic[16:0] _e_4399;
    (* src = "src/sm.spade:139,14" *)
    reg[16:0] \div_counter ;
    localparam[7:0] _e_4425 = 0;
    (* src = "src/sm.spade:150,12" *)
    logic _e_4427;
    localparam[7:0] _e_4430 = 0;
    (* src = "src/sm.spade:150,38" *)
    logic _e_4433;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27768;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27767;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4435;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27776;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27777;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27775;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27774;
    (* src = "src/sm.spade:150,74" *)
    logic[7:0] _e_4440;
    (* src = "src/sm.spade:150,35" *)
    logic[7:0] _e_4431;
    (* src = "src/sm.spade:150,9" *)
    logic[7:0] _e_4426;
    (* src = "src/sm.spade:149,14" *)
    reg[7:0] \div_frac ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27786;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27787;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27785;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27784;
    (* src = "src/sm.spade:152,36" *)
    logic _e_4448;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27796;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27795;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4447;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27804;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27805;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27803;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4443;
    (* src = "src/sm.spade:152,50" *)
    logic _e_4451;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27814;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27813;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27812;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27822;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27823;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27821;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \step ;
    localparam[4:0] _e_4456 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \in_delay ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27834;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27833;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4460;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27842;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27843;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27841;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \issue ;
    (* src = "src/sm.spade:160,23" *)
    logic[16:0] _e_4464;
    (* src = "src/sm.spade:161,9" *)
    logic[15:0] \f ;
    logic _e_6700;
    localparam[0:0] _e_6701 = 1;
    logic _e_6702;
    logic _e_6704;
    (* src = "src/sm.spade:162,17" *)
    logic[15:0] _e_4470;
    (* src = "src/sm.spade:160,17" *)
    logic[15:0] \instr ;
    localparam[15:0] _e_4476 = 13;
    (* src = "src/sm.spade:164,29" *)
    logic[15:0] _e_4474;
    (* src = "src/sm.spade:164,23" *)
    logic[2:0] __n1;
    localparam[15:0] _e_4481 = 8;
    (* src = "src/sm.spade:165,29" *)
    logic[15:0] _e_4479;
    (* src = "src/sm.spade:165,23" *)
    logic[4:0] \sd ;
    localparam[15:0] _e_4486 = 5;
    (* src = "src/sm.spade:166,30" *)
    logic[15:0] _e_4484;
    (* src = "src/sm.spade:166,24" *)
    logic[2:0] \dst ;
    (* src = "src/sm.spade:167,24" *)
    logic[4:0] \lo5 ;
    localparam[15:0] _e_4495 = 7;
    (* src = "src/sm.spade:168,17" *)
    logic[15:0] _e_4493;
    localparam[15:0] _e_4496 = 1;
    logic[15:0] \lhs ;
    logic[15:0] \rhs ;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27853;
    logic[15:0] _e_4492;
    localparam[15:0] _e_4497 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \bit7 ;
    localparam[15:0] _e_4503 = 6;
    (* src = "src/sm.spade:169,17" *)
    logic[15:0] _e_4501;
    localparam[15:0] _e_4504 = 1;
    logic[15:0] lhs_n1;
    logic[15:0] rhs_n1;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27863;
    logic[15:0] _e_4500;
    localparam[15:0] _e_4505 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \bit6 ;
    localparam[15:0] _e_4511 = 5;
    (* src = "src/sm.spade:170,17" *)
    logic[15:0] _e_4509;
    localparam[15:0] _e_4512 = 1;
    logic[15:0] lhs_n2;
    logic[15:0] rhs_n2;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_27873;
    logic[15:0] _e_27872;
    localparam[15:0] _e_4513 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \bit5 ;
    (* src = "src/sm.spade:172,33" *)
    logic[2:0] _e_4517;
    localparam[2:0] _e_4519 = 5;
    (* src = "<compiler dir>/core/ops.spade:464,9" *)
    logic _e_4516;
    localparam[2:0] _e_4521 = 5;
    (* src = "src/sm.spade:172,69" *)
    logic[2:0] _e_4523;
    (* src = "src/sm.spade:172,30" *)
    logic[2:0] \side_bits ;
    localparam[2:0] _e_4527 = 5;
    (* src = "src/sm.spade:173,31" *)
    logic[2:0] \delay_bits ;
    logic[5:0] _e_4532;
    logic[5:0] _e_4534;
    (* src = "src/sm.spade:174,35" *)
    logic[5:0] _e_4531;
    (* src = "src/sm.spade:174,29" *)
    logic[4:0] \side_val ;
    logic[5:0] _e_4541;
    (* src = "src/sm.spade:175,41" *)
    logic[31:0] _e_4540;
    (* src = "src/sm.spade:175,35" *)
    logic[4:0] _e_4539;
    logic[4:0] lhs_n3;
    logic[4:0] rhs_n3;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_27885;
    logic[4:0] \delay_val ;
    (* src = "src/sm.spade:177,15" *)
    logic[5:0] \cnt ;
    (* src = "src/sm.spade:178,20" *)
    logic[31:0] \cnt_mask ;
    (* src = "src/sm.spade:179,41" *)
    logic[15:0] _e_4552;
    (* src = "src/sm.spade:179,51" *)
    logic[3:0] _e_4554;
    (* src = "src/sm.spade:179,34" *)
    logic[15:0] _e_4551;
    logic[31:0] \in_pins ;
    (* src = "src/sm.spade:180,38" *)
    logic[5:0] _e_4559;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic \osr_exhausted ;
    (* src = "src/sm.spade:181,31" *)
    logic _e_4563;
    localparam[31:0] _e_4566 = 32'd4294967295;
    localparam[31:0] _e_4568 = 32'd0;
    (* src = "src/sm.spade:181,28" *)
    logic[31:0] \status ;
    (* src = "src/sm.spade:190,21" *)
    logic _e_4572;
    localparam[2:0] _e_4576 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4574;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27896;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27897;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27895;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4571;
    localparam[2:0] _e_4579 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4577;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27908;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27909;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27907;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_out ;
    (* src = "src/sm.spade:191,20" *)
    logic _e_4583;
    localparam[2:0] _e_4587 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4585;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27920;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27921;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27919;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4582;
    localparam[2:0] _e_4590 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4588;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27932;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27933;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27931;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_in ;
    (* src = "src/sm.spade:192,22" *)
    logic _e_4595;
    (* src = "src/sm.spade:192,37" *)
    logic _e_4597;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27942;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27943;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27941;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4594;
    localparam[2:0] _e_4601 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4599;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27954;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27955;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27953;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4593;
    localparam[2:0] _e_4604 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_27962;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_27966;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_27967;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_27965;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \coded_set ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27976;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27977;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27975;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_4607;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_27986;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_27987;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_27985;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \coded ;
    (* src = "src/sm.spade:194,17" *)
    logic \manch ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_27996;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27995;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_27994;
    (* src = "src/sm.spade:195,31" *)
    logic[2:0] _e_4620;
    localparam[2:0] _e_4622 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_4619;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28006;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28007;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28005;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28004;
    (* src = "src/sm.spade:195,62" *)
    logic[2:0] _e_4625;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_4623;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28018;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28019;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28017;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \stuff_due ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28028;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28027;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4633;
    (* src = "src/sm.spade:196,30" *)
    logic _e_4630;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28036;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28037;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28035;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \manch_due ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28046;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28047;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28045;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \extra_due ;
    localparam[4:0] _e_4644 = 0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic \pace_wait ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28058;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28059;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28057;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4648;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28068;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28067;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28066;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28076;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28077;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28075;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4647;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28086;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28087;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28085;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \slot ;
    (* src = "src/sm.spade:200,50" *)
    logic _e_4659;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28096;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28097;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28095;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4657;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28106;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28107;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28105;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_drives ;
    (* src = "src/sm.spade:201,49" *)
    logic _e_4666;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28116;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28117;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28115;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28114;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28126;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28127;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28125;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \slot_checks ;
    localparam[31:0] _e_4672 = 32'd1;
    logic[31:0] lhs_n4;
    logic[31:0] rhs_n4;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28137;
    logic[31:0] _e_4670;
    localparam[31:0] _e_4673 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \sample ;
    (* src = "src/sm.spade:205,25" *)
    logic _e_4676;
    (* src = "src/sm.spade:205,42" *)
    logic _e_4680;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28146;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28145;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4682;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28154;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28155;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28153;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4679;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28164;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28163;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28162;
    (* src = "src/sm.spade:205,22" *)
    logic \stuff_line ;
    (* src = "src/sm.spade:208,22" *)
    logic \extra_line ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28172;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28173;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28171;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28170;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28182;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28181;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28180;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28190;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28191;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28189;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28188;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_4703;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28202;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28203;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28201;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28200;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28212;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28213;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28211;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4710;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28222;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28221;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4713;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28230;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28231;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28229;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28228;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28240;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28239;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4715;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28248;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28249;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28247;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28246;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28258;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28259;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28257;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4707;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_4718;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28270;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28271;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28269;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4706;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28280;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28281;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28279;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \stuff_err ;
    (* src = "src/sm.spade:212,24" *)
    logic _e_4726;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28290;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28291;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28289;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28288;
    (* src = "src/sm.spade:212,39" *)
    logic _e_4728;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28300;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28301;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28299;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28298;
    (* src = "<compiler dir>/core/ops.spade:34,9" *)
    logic _e_4730;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28312;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28313;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28311;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \edge ;
    localparam[31:0] _e_4736 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \x_zero ;
    (* src = "src/sm.spade:216,35" *)
    logic[3:0] _e_4739;
    (* src = "src/sm.spade:216,29" *)
    logic[2:0] \jmp_flag ;
    localparam[2:0] _e_6706 = 0;
    logic _e_6705;
    localparam[0:0] _e_4745 = 1;
    localparam[2:0] _e_6708 = 1;
    logic _e_6707;
    localparam[2:0] _e_6710 = 2;
    logic _e_6709;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28324;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28323;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4749;
    localparam[2:0] _e_6712 = 3;
    logic _e_6711;
    localparam[31:0] _e_4754 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4752;
    localparam[2:0] _e_6714 = 4;
    logic _e_6713;
    localparam[31:0] _e_4758 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_28332;
    localparam[2:0] _e_6716 = 5;
    logic _e_6715;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_4760;
    localparam[2:0] _e_6718 = 6;
    logic _e_6717;
    (* src = "src/sm.spade:224,17" *)
    logic _e_4765;
    (* src = "src/sm.spade:224,36" *)
    logic[7:0] _e_4769;
    (* src = "src/sm.spade:224,31" *)
    logic _e_4768;
    (* src = "src/sm.spade:224,68" *)
    logic[15:0] _e_4774;
    (* src = "src/sm.spade:224,78" *)
    logic[3:0] _e_4776;
    (* src = "src/sm.spade:224,62" *)
    logic _e_4773;
    (* src = "src/sm.spade:224,14" *)
    logic _e_4764;
    localparam[0:0] _e_6719 = 1;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28338;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28337;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28336;
    (* src = "src/sm.spade:217,21" *)
    logic \jmp_taken ;
    (* src = "src/sm.spade:229,32" *)
    logic[3:0] \wait_index4 ;
    (* src = "src/sm.spade:230,32" *)
    logic[2:0] \wait_index3 ;
    localparam[15:0] _e_4791 = 5;
    (* src = "src/sm.spade:231,35" *)
    logic[15:0] _e_4789;
    (* src = "src/sm.spade:231,29" *)
    logic[1:0] __n2;
    (* src = "src/sm.spade:235,26" *)
    logic[31:0] _e_4794;
    (* src = "src/sm.spade:235,26" *)
    logic[31:0] \since_deadline ;
    localparam[31:0] _e_4801 = 32'd31;
    (* src = "src/sm.spade:236,24" *)
    logic[31:0] _e_4799;
    localparam[31:0] _e_4802 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \time_reached ;
    localparam[1:0] _e_6721 = 0;
    logic _e_6720;
    (* src = "src/sm.spade:238,20" *)
    logic[15:0] _e_4808;
    (* src = "src/sm.spade:238,14" *)
    logic _e_4807;
    localparam[1:0] _e_6723 = 1;
    logic _e_6722;
    (* src = "src/sm.spade:239,27" *)
    logic[15:0] _e_4814;
    (* src = "src/sm.spade:239,37" *)
    logic[3:0] _e_4816;
    (* src = "src/sm.spade:239,20" *)
    logic[15:0] _e_4813;
    (* src = "src/sm.spade:239,14" *)
    logic _e_4812;
    localparam[1:0] _e_6725 = 2;
    logic _e_6724;
    (* src = "src/sm.spade:240,19" *)
    logic[7:0] _e_4821;
    (* src = "src/sm.spade:240,14" *)
    logic _e_4820;
    localparam[0:0] _e_6726 = 1;
    (* src = "src/sm.spade:237,22" *)
    logic \wait_level ;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic \wait_ok ;
    (* src = "src/sm.spade:246,37" *)
    logic[15:0] _e_4833;
    logic[15:0] _e_4832;
    (* src = "src/sm.spade:246,55" *)
    logic[7:0] _e_4837;
    localparam[7:0] _e_4839 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4836;
    localparam[15:0] _e_4841 = 0;
    localparam[15:0] _e_4843 = 1;
    (* src = "src/sm.spade:246,51" *)
    logic[15:0] _e_4835;
    (* src = "src/sm.spade:246,32" *)
    logic[16:0] \step_slack ;
    localparam[2:0] _e_4853 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4851;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28354;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28355;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28353;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28352;
    localparam[1:0] _e_4856 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4854;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28366;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28367;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28365;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28364;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28376;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28377;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28375;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4847;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28386;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28387;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28385;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_4846;
    logic[31:0] _e_4861;
    (* src = "<compiler dir>/core/ops.spade:464,9" *)
    logic _e_4859;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28398;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28399;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28397;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \late ;
    (* src = "src/sm.spade:253,24" *)
    logic _e_4865;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28408;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28409;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28407;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_expired ;
    (* src = "src/sm.spade:256,46" *)
    logic _e_4874;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28416;
    (* src = "src/sm.spade:256,43" *)
    logic _e_4873;
    (* src = "src/sm.spade:256,18" *)
    logic \rx_bit ;
    localparam[2:0] _e_6728 = 0;
    logic _e_6727;
    localparam[31:0] _e_4892 = 32'd1;
    localparam[31:0] _e_4894 = 32'd0;
    (* src = "src/sm.spade:258,28" *)
    logic[31:0] _e_4889;
    (* src = "src/sm.spade:258,14" *)
    logic[31:0] _e_4886;
    localparam[2:0] _e_6730 = 1;
    logic _e_6729;
    localparam[2:0] _e_6732 = 2;
    logic _e_6731;
    localparam[2:0] _e_6734 = 6;
    logic _e_6733;
    localparam[2:0] _e_6736 = 7;
    logic _e_6735;
    localparam[0:0] _e_6737 = 1;
    localparam[31:0] _e_4906 = 32'd0;
    (* src = "src/sm.spade:257,18" *)
    logic[31:0] \in_src ;
    logic[31:0] lhs_n5;
    logic[31:0] rhs_n5;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28421;
    logic[31:0] \in_data ;
    (* src = "src/sm.spade:266,20" *)
    logic[5:0] \in_count ;
    (* src = "src/sm.spade:269,46" *)
    logic[5:0] _e_4919;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_4917;
    localparam[5:0] _e_4922 = 0;
    (* src = "src/sm.spade:269,77" *)
    logic[5:0] _e_4925;
    (* src = "src/sm.spade:269,77" *)
    logic[5:0] _e_4924;
    (* src = "src/sm.spade:269,30" *)
    logic[5:0] \push_need ;
    (* src = "src/sm.spade:270,23" *)
    logic _e_4930;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_28428;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28432;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28433;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28431;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \in_autopush ;
    (* src = "src/sm.spade:271,35" *)
    logic _e_4938;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28442;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28443;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28441;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \in_stall ;
    (* src = "src/sm.spade:274,22" *)
    logic _e_4942;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28452;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28453;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28451;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \out_refill ;
    (* src = "src/sm.spade:275,35" *)
    logic _e_4948;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28462;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28463;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28461;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \out_stall ;
    (* src = "src/sm.spade:276,35" *)
    logic[31:0] _e_4954;
    (* src = "src/sm.spade:276,19" *)
    logic[31:0] \osr_src ;
    localparam[5:0] _e_4962 = 0;
    (* src = "src/sm.spade:277,25" *)
    logic[5:0] \osr_count_src ;
    (* src = "src/sm.spade:279,21" *)
    logic _e_4967;
    localparam[31:0] _e_4973 = 32'd1;
    logic[31:0] lhs_n6;
    logic[31:0] rhs_n6;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28473;
    logic[31:0] _e_4971;
    localparam[31:0] _e_4974 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28478;
    localparam[31:0] _e_4979 = 32'd31;
    (* src = "src/sm.spade:279,71" *)
    logic[31:0] _e_4977;
    localparam[31:0] _e_4980 = 32'd1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_4976;
    (* src = "src/sm.spade:279,18" *)
    logic \tx_bit ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28484;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28483;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_4985;
    (* src = "src/sm.spade:280,48" *)
    logic _e_4988;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_28490;
    (* src = "src/sm.spade:280,45" *)
    logic _e_4987;
    (* src = "src/sm.spade:280,19" *)
    logic \tx_line ;
    localparam[2:0] _e_4999 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic \is_in ;
    (* src = "src/sm.spade:287,32" *)
    logic _e_5004;
    (* src = "src/sm.spade:287,54" *)
    logic _e_5007;
    (* src = "src/sm.spade:287,21" *)
    logic \rot_right ;
    (* src = "src/sm.spade:289,12" *)
    logic _e_5014;
    logic[31:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28496;
    logic[31:0] _e_5020;
    logic[31:0] lhs_n7;
    logic[31:0] rhs_n7;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28503;
    logic[31:0] _e_5018;
    logic[31:0] lhs_n8;
    logic[31:0] rhs_n8;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28511;
    logic[31:0] _e_28510;
    (* src = "src/sm.spade:289,9" *)
    logic[31:0] _e_5013;
    (* src = "src/sm.spade:291,12" *)
    logic _e_5027;
    logic[31:0] bits_n1;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28518;
    logic[31:0] _e_5032;
    logic[31:0] lhs_n9;
    logic[31:0] rhs_n9;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28525;
    logic[31:0] _e_28524;
    (* src = "src/sm.spade:291,9" *)
    logic[31:0] _e_5026;
    (* src = "src/sm.spade:288,19" *)
    logic[31:0] \rot_src ;
    localparam[4:0] _e_5043 = 0;
    (* src = "src/sm.spade:293,59" *)
    logic[4:0] _e_5042;
    (* src = "src/sm.spade:293,31" *)
    logic[4:0] \rot_amount ;
    (* src = "src/sm.spade:294,15" *)
    logic[31:0] \rot ;
    (* src = "src/sm.spade:296,21" *)
    logic _e_5051;
    logic[31:0] bits_n2;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28532;
    logic[31:0] _e_28531;
    logic[31:0] lhs_n10;
    logic[31:0] rhs_n10;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28539;
    logic[31:0] _e_5057;
    logic[31:0] lhs_n11;
    logic[31:0] rhs_n11;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[31:0] _e_28547;
    logic[31:0] _e_28546;
    (* src = "src/sm.spade:296,18" *)
    logic[31:0] \in_isr ;
    (* src = "src/sm.spade:300,23" *)
    logic _e_5064;
    logic[31:0] lhs_n12;
    logic[31:0] rhs_n12;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28555;
    logic[31:0] _e_5067;
    (* src = "src/sm.spade:300,67" *)
    logic[31:0] _e_5072;
    logic[31:0] lhs_n13;
    logic[31:0] rhs_n13;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28563;
    logic[31:0] _e_28562;
    (* src = "src/sm.spade:300,20" *)
    logic[31:0] \out_data ;
    (* src = "src/sm.spade:301,22" *)
    logic _e_5078;
    logic[31:0] bits_n3;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28570;
    logic[31:0] _e_28569;
    logic[31:0] lhs_n14;
    logic[31:0] rhs_n14;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_28577;
    logic[31:0] _e_28576;
    (* src = "src/sm.spade:301,19" *)
    logic[31:0] \out_osr ;
    (* src = "src/sm.spade:302,21" *)
    logic[5:0] \out_count ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28584;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28583;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28582;
    (* src = "src/sm.spade:306,41" *)
    logic[5:0] _e_5099;
    (* src = "<compiler dir>/core/ops.spade:469,9" *)
    logic _e_28590;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28594;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28595;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28593;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \push_go ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28604;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28603;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5103;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28612;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28613;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28611;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \pull_go ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28622;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28623;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28621;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5111;
    (* src = "src/sm.spade:308,52" *)
    logic _e_5114;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28632;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28633;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28631;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28630;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28642;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28643;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28641;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28640;
    (* src = "src/sm.spade:308,91" *)
    logic _e_5121;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28652;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28653;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28651;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5117;
    (* src = "src/sm.spade:308,20" *)
    logic \pp_stall ;
    (* src = "src/sm.spade:313,33" *)
    logic _e_5125;
    (* src = "src/sm.spade:313,49" *)
    logic[31:0] _e_5128;
    (* src = "src/sm.spade:313,30" *)
    logic[31:0] \crc_view ;
    (* src = "src/sm.spade:314,32" *)
    logic[2:0] \mov_src_sel ;
    localparam[15:0] _e_5139 = 3;
    (* src = "src/sm.spade:315,33" *)
    logic[15:0] _e_5137;
    (* src = "src/sm.spade:315,27" *)
    logic[1:0] __n3;
    localparam[1:0] _e_5144 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28660;
    (* src = "src/sm.spade:317,39" *)
    logic[31:0] _e_5146;
    localparam[31:0] _e_5149 = 32'd0;
    (* src = "src/sm.spade:317,20" *)
    logic[31:0] \mov_null ;
    localparam[2:0] _e_6739 = 0;
    logic _e_6738;
    localparam[2:0] _e_6741 = 1;
    logic _e_6740;
    localparam[2:0] _e_6743 = 2;
    logic _e_6742;
    localparam[2:0] _e_6745 = 4;
    logic _e_6744;
    localparam[2:0] _e_6747 = 5;
    logic _e_6746;
    localparam[2:0] _e_6749 = 6;
    logic _e_6748;
    localparam[2:0] _e_6751 = 7;
    logic _e_6750;
    localparam[0:0] _e_6752 = 1;
    (* src = "src/sm.spade:318,19" *)
    logic[31:0] \mov_raw ;
    localparam[1:0] _e_6754 = 1;
    logic _e_6753;
    logic[31:0] bits_n4;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[31:0] _e_28664;
    logic[31:0] _e_28663;
    localparam[1:0] _e_6756 = 2;
    logic _e_6755;
    (* src = "src/sm.spade:330,14" *)
    logic[31:0] _e_5176;
    localparam[0:0] _e_6757 = 1;
    (* src = "src/sm.spade:328,19" *)
    logic[31:0] \mov_val ;
    localparam[2:0] _e_6759 = 1;
    logic _e_6758;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28670;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28669;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5185;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28678;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28677;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5187;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28686;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28687;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28685;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5184;
    localparam[2:0] _e_6761 = 2;
    logic _e_6760;
    localparam[2:0] _e_6763 = 3;
    logic _e_6762;
    localparam[2:0] _e_6765 = 4;
    logic _e_6764;
    localparam[0:0] _e_6766 = 1;
    localparam[0:0] _e_5196 = 0;
    (* src = "src/sm.spade:335,20" *)
    logic \op_stall ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28696;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28697;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28695;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28694;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28706;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28707;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28705;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28704;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28716;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28717;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28715;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \stall ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28726;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28725;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28724;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28734;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28735;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28733;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \complete ;
    localparam[7:0] _e_5216 = 5;
    (* src = "src/sm.spade:353,31" *)
    logic[7:0] _e_5214;
    (* src = "src/sm.spade:353,25" *)
    logic[2:0] \page ;
    (* src = "src/sm.spade:354,21" *)
    logic[16:0] _e_28745;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n4;
    logic _e_28747;
    localparam[0:0] _e_28748 = 1;
    logic _e_28749;
    localparam[0:0] _e_28744 = 1;
    logic _e_28750;
    localparam[0:0] _e_28746 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_5219;
    (* src = "src/sm.spade:354,61" *)
    logic[7:0] _e_5227;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28756;
    (* src = "src/sm.spade:354,76" *)
    logic[7:0] _e_5230;
    localparam[7:0] _e_5235 = 1;
    (* src = "src/sm.spade:354,101" *)
    logic[7:0] _e_5233;
    (* src = "src/sm.spade:354,52" *)
    logic[7:0] _e_5224;
    (* src = "src/sm.spade:354,18" *)
    logic[7:0] \pc_seq ;
    (* src = "src/sm.spade:355,31" *)
    logic[7:0] \jmp_target ;
    (* src = "src/sm.spade:356,31" *)
    logic[7:0] \out_target ;
    (* src = "src/sm.spade:357,31" *)
    logic[7:0] \mov_target ;
    localparam[2:0] _e_5250 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28758;
    localparam[2:0] _e_5253 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5251;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28764;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28765;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28763;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_out ;
    localparam[2:0] _e_5258 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5256;
    localparam[2:0] _e_5261 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28774;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28778;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28779;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28777;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_mov ;
    localparam[2:0] _e_5266 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5264;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28790;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28791;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28789;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \take_jmp ;
    (* src = "src/sm.spade:365,12" *)
    logic[7:0] _e_5277;
    (* src = "src/sm.spade:363,12" *)
    logic[7:0] _e_5273;
    (* src = "src/sm.spade:361,19" *)
    logic[7:0] \pc_next ;
    localparam[31:0] _e_5286 = 32'd1;
    (* src = "src/sm.spade:374,17" *)
    logic[31:0] \x_dec ;
    localparam[31:0] _e_5290 = 32'd1;
    (* src = "src/sm.spade:375,17" *)
    logic[31:0] \y_dec ;
    logic[31:0] \set_val ;
    localparam[2:0] _e_6768 = 0;
    logic _e_6767;
    localparam[2:0] _e_5302 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5300;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28802;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28801;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5303;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28810;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28811;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28809;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5299;
    (* src = "src/sm.spade:378,14" *)
    logic[31:0] _e_5298;
    localparam[2:0] _e_6770 = 3;
    logic _e_6769;
    localparam[2:0] _e_5313 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28818;
    (* src = "src/sm.spade:379,14" *)
    logic[31:0] _e_5310;
    localparam[2:0] _e_6772 = 5;
    logic _e_6771;
    localparam[2:0] _e_5322 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28820;
    (* src = "src/sm.spade:380,14" *)
    logic[31:0] _e_5319;
    localparam[2:0] _e_6774 = 7;
    logic _e_6773;
    localparam[2:0] _e_5331 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28822;
    (* src = "src/sm.spade:381,14" *)
    logic[31:0] _e_5328;
    localparam[0:0] _e_6775 = 1;
    (* src = "src/sm.spade:377,18" *)
    logic[31:0] \x_next ;
    localparam[2:0] _e_6777 = 0;
    logic _e_6776;
    localparam[2:0] _e_5346 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5344;
    localparam[31:0] _e_5349 = 32'd0;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_5347;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28830;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28831;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28829;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28828;
    (* src = "src/sm.spade:385,14" *)
    logic[31:0] _e_5342;
    localparam[2:0] _e_6779 = 3;
    logic _e_6778;
    localparam[2:0] _e_5358 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28838;
    (* src = "src/sm.spade:386,14" *)
    logic[31:0] _e_5355;
    localparam[2:0] _e_6781 = 5;
    logic _e_6780;
    localparam[2:0] _e_5367 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28840;
    (* src = "src/sm.spade:387,14" *)
    logic[31:0] _e_5364;
    localparam[2:0] _e_6783 = 7;
    logic _e_6782;
    localparam[2:0] _e_5376 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5374;
    (* src = "src/sm.spade:388,14" *)
    logic[31:0] _e_5373;
    localparam[0:0] _e_6784 = 1;
    (* src = "src/sm.spade:384,18" *)
    logic[31:0] \y_next ;
    localparam[2:0] _e_6786 = 2;
    logic _e_6785;
    localparam[31:0] _e_5391 = 32'd0;
    localparam[5:0] _e_5392 = 0;
    (* src = "src/sm.spade:395,43" *)
    logic[32:0] _e_5393;
    (* src = "src/sm.spade:395,31" *)
    logic[70:0] _e_5390;
    (* src = "src/sm.spade:395,85" *)
    logic[32:0] _e_5399;
    (* src = "src/sm.spade:395,66" *)
    logic[70:0] _e_5396;
    (* src = "src/sm.spade:395,14" *)
    logic[70:0] _e_5387;
    localparam[2:0] _e_6788 = 3;
    logic _e_6787;
    localparam[2:0] _e_5404 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28844;
    (* src = "src/sm.spade:396,46" *)
    logic[32:0] _e_5409;
    (* src = "src/sm.spade:396,30" *)
    logic[70:0] _e_5406;
    (* src = "src/sm.spade:396,78" *)
    logic[32:0] _e_5414;
    (* src = "src/sm.spade:396,61" *)
    logic[70:0] _e_5411;
    (* src = "src/sm.spade:396,14" *)
    logic[70:0] _e_5401;
    localparam[2:0] _e_6790 = 4;
    logic _e_6789;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28848;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28847;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5418;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28856;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28857;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28855;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5417;
    localparam[31:0] _e_5423 = 32'd0;
    localparam[5:0] _e_5424 = 0;
    (* src = "src/sm.spade:398,32" *)
    logic _e_5426;
    (* src = "src/sm.spade:398,44" *)
    logic[32:0] _e_5429;
    (* src = "src/sm.spade:398,58" *)
    logic[32:0] _e_5431;
    (* src = "src/sm.spade:398,29" *)
    logic[32:0] _e_5425;
    (* src = "src/sm.spade:398,17" *)
    logic[70:0] _e_5422;
    (* src = "src/sm.spade:400,34" *)
    logic[32:0] _e_5437;
    (* src = "src/sm.spade:400,17" *)
    logic[70:0] _e_5434;
    (* src = "src/sm.spade:397,14" *)
    logic[70:0] _e_5416;
    localparam[2:0] _e_6792 = 5;
    logic _e_6791;
    localparam[2:0] _e_5442 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28864;
    localparam[5:0] _e_5446 = 0;
    (* src = "src/sm.spade:402,45" *)
    logic[32:0] _e_5447;
    (* src = "src/sm.spade:402,30" *)
    logic[70:0] _e_5444;
    (* src = "src/sm.spade:402,77" *)
    logic[32:0] _e_5452;
    (* src = "src/sm.spade:402,60" *)
    logic[70:0] _e_5449;
    (* src = "src/sm.spade:402,14" *)
    logic[70:0] _e_5439;
    localparam[0:0] _e_6793 = 1;
    (* src = "src/sm.spade:403,31" *)
    logic[32:0] _e_5457;
    (* src = "src/sm.spade:403,14" *)
    logic[70:0] _e_5454;
    (* src = "src/sm.spade:394,58" *)
    logic[70:0] \isr_upd ;
    localparam[2:0] _e_6795 = 3;
    logic _e_6794;
    (* src = "src/sm.spade:407,14" *)
    logic[38:0] _e_5462;
    localparam[2:0] _e_6797 = 4;
    logic _e_6796;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28868;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28869;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28867;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5468;
    (* src = "src/sm.spade:409,20" *)
    logic _e_5473;
    localparam[5:0] _e_5478 = 0;
    localparam[0:0] _e_5479 = 0;
    (* src = "src/sm.spade:409,33" *)
    logic[38:0] _e_5476;
    (* src = "src/sm.spade:409,59" *)
    logic[31:0] _e_5482;
    localparam[5:0] _e_5484 = 0;
    localparam[0:0] _e_5485 = 1;
    (* src = "src/sm.spade:409,58" *)
    logic[38:0] _e_5481;
    (* src = "src/sm.spade:409,17" *)
    logic[38:0] _e_5472;
    localparam[0:0] _e_5490 = 0;
    (* src = "src/sm.spade:411,17" *)
    logic[38:0] _e_5487;
    (* src = "src/sm.spade:408,14" *)
    logic[38:0] _e_5467;
    localparam[2:0] _e_6799 = 5;
    logic _e_6798;
    localparam[2:0] _e_5495 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5493;
    localparam[5:0] _e_5499 = 0;
    localparam[0:0] _e_5500 = 0;
    (* src = "src/sm.spade:413,30" *)
    logic[38:0] _e_5497;
    localparam[0:0] _e_5505 = 0;
    (* src = "src/sm.spade:413,61" *)
    logic[38:0] _e_5502;
    (* src = "src/sm.spade:413,14" *)
    logic[38:0] _e_5492;
    localparam[0:0] _e_6800 = 1;
    localparam[0:0] _e_5510 = 0;
    (* src = "src/sm.spade:414,14" *)
    logic[38:0] _e_5507;
    (* src = "src/sm.spade:406,46" *)
    logic[38:0] \osr_upd ;
    (* src = "src/sm.spade:422,48" *)
    logic _e_5517;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28880;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28881;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28879;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5515;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28890;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28891;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28889;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5514;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28900;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28901;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28899;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \code_pins ;
    (* src = "src/sm.spade:423,21" *)
    logic \code_line ;
    localparam[2:0] _e_5531 = 7;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_28908;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28912;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28911;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28910;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28920;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28921;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28919;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \is_set ;
    (* src = "src/sm.spade:425,32" *)
    logic[3:0] _e_5536;
    (* src = "src/sm.spade:425,51" *)
    logic[2:0] _e_5539;
    logic[4:0] _e_5538;
    (* src = "src/sm.spade:425,21" *)
    logic[15:0] \set_group ;
    (* src = "src/sm.spade:426,32" *)
    logic[3:0] _e_5543;
    (* src = "src/sm.spade:426,46" *)
    logic[4:0] _e_5545;
    (* src = "src/sm.spade:426,21" *)
    logic[15:0] \out_group ;
    (* src = "src/sm.spade:427,21" *)
    logic[15:0] \pin_group ;
    localparam[15:0] _e_5559 = 1;
    localparam[15:0] _e_5561 = 2;
    (* src = "src/sm.spade:430,28" *)
    logic[15:0] _e_5556;
    (* src = "src/sm.spade:430,65" *)
    logic[3:0] _e_5562;
    (* src = "src/sm.spade:430,21" *)
    logic[15:0] \code_vals ;
    logic[15:0] _e_5566;
    (* src = "src/sm.spade:431,38" *)
    logic[3:0] _e_5568;
    (* src = "src/sm.spade:431,20" *)
    logic[15:0] \set_vals ;
    (* src = "src/sm.spade:432,27" *)
    logic[15:0] _e_5572;
    (* src = "src/sm.spade:432,43" *)
    logic[3:0] _e_5574;
    (* src = "src/sm.spade:432,20" *)
    logic[15:0] \mov_vals ;
    (* src = "src/sm.spade:433,27" *)
    logic[15:0] _e_5578;
    (* src = "src/sm.spade:433,44" *)
    logic[3:0] _e_5580;
    (* src = "src/sm.spade:433,20" *)
    logic[15:0] \out_vals ;
    localparam[2:0] _e_5594 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5592;
    (* src = "src/sm.spade:438,12" *)
    logic[15:0] _e_5591;
    (* src = "src/sm.spade:436,12" *)
    logic[15:0] _e_5587;
    (* src = "src/sm.spade:434,20" *)
    logic[15:0] \pin_vals ;
    (* src = "src/sm.spade:444,33" *)
    logic[3:0] _e_5601;
    logic[4:0] _e_5603;
    (* src = "src/sm.spade:444,22" *)
    logic[15:0] \side_group ;
    logic[15:0] _e_5607;
    (* src = "src/sm.spade:445,44" *)
    logic[3:0] _e_5609;
    (* src = "src/sm.spade:445,21" *)
    logic[15:0] \side_vals ;
    localparam[2:0] _e_6802 = 3;
    logic _e_6801;
    localparam[0:0] _e_5615 = 1;
    localparam[2:0] _e_6804 = 5;
    logic _e_6803;
    localparam[2:0] _e_5619 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5617;
    localparam[2:0] _e_6806 = 7;
    logic _e_6805;
    localparam[0:0] _e_5621 = 1;
    localparam[0:0] _e_6807 = 1;
    localparam[0:0] _e_5623 = 0;
    (* src = "src/sm.spade:448,22" *)
    logic \pin_dst_ok ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28934;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28935;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28933;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28932;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_28944;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_28945;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_28943;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5629;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_28954;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_28955;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_28953;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic \pin_write ;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_28964;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28963;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_28962;
    localparam[15:0] _e_5638 = 0;
    localparam[15:0] _e_5639 = 0;
    localparam[15:0] _e_5640 = 0;
    localparam[15:0] _e_5641 = 0;
    (* src = "src/sm.spade:456,9" *)
    logic[63:0] _e_5637;
    localparam[2:0] _e_6809 = 0;
    logic _e_6808;
    localparam[15:0] _e_5649 = 0;
    localparam[15:0] _e_5650 = 0;
    (* src = "src/sm.spade:459,18" *)
    logic[63:0] _e_5646;
    localparam[2:0] _e_6811 = 4;
    logic _e_6810;
    localparam[15:0] _e_5653 = 0;
    localparam[15:0] _e_5654 = 0;
    (* src = "src/sm.spade:460,18" *)
    logic[63:0] _e_5652;
    localparam[0:0] _e_6812 = 1;
    localparam[15:0] _e_5659 = 0;
    localparam[15:0] _e_5660 = 0;
    localparam[15:0] _e_5661 = 0;
    localparam[15:0] _e_5662 = 0;
    (* src = "src/sm.spade:461,18" *)
    logic[63:0] _e_5658;
    (* src = "src/sm.spade:458,9" *)
    logic[63:0] _e_5643;
    (* src = "src/sm.spade:455,61" *)
    logic[63:0] \pin_upd ;
    (* src = "src/sm.spade:464,9" *)
    logic[15:0] \instr_out_mask ;
    (* src = "src/sm.spade:464,9" *)
    logic[15:0] \instr_out_val ;
    (* src = "src/sm.spade:464,9" *)
    logic[15:0] \dir_mask ;
    (* src = "src/sm.spade:464,9" *)
    logic[15:0] \dir_val ;
    localparam[15:0] _e_5675 = 0;
    (* src = "src/sm.spade:465,21" *)
    logic[15:0] \side_mask ;
    logic[15:0] lhs_n15;
    logic[15:0] rhs_n15;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_28973;
    logic[15:0] \out_mask ;
    logic[15:0] bits_n5;
    (* src = "<compiler dir>/core/ops.spade:285,34" *)
    logic[15:0] _e_28980;
    logic[15:0] _e_28979;
    logic[15:0] lhs_n16;
    logic[15:0] rhs_n16;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28987;
    logic[15:0] _e_28986;
    logic[15:0] lhs_n17;
    logic[15:0] rhs_n17;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_28995;
    logic[15:0] _e_28994;
    logic[15:0] lhs_n18;
    logic[15:0] rhs_n18;
    (* src = "<compiler dir>/core/ops.spade:373,34" *)
    logic[15:0] _e_29003;
    logic[15:0] _e_29002;
    logic[15:0] lhs_n19;
    logic[15:0] rhs_n19;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[15:0] _e_29011;
    logic[15:0] \out_val ;
    (* src = "src/sm.spade:470,30" *)
    logic[2:0] \irq_index ;
    localparam[2:0] _e_5701 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29016;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29020;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29021;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29019;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5697;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29030;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29029;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5702;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29038;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29039;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29037;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29036;
    (* src = "src/sm.spade:471,55" *)
    logic[7:0] _e_5705;
    localparam[7:0] _e_5708 = 0;
    (* src = "src/sm.spade:471,19" *)
    logic[7:0] \irq_set ;
    localparam[2:0] _e_5716 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5714;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29050;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29051;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29049;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5712;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29060;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29061;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29059;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5711;
    (* src = "src/sm.spade:473,9" *)
    logic[7:0] _e_5719;
    localparam[2:0] _e_5729 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5727;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29072;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29073;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29071;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5725;
    localparam[1:0] _e_5732 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29080;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29084;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29085;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29083;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5724;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29094;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29095;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29093;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_5723;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29104;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29103;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5734;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29112;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29113;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29111;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29110;
    (* src = "src/sm.spade:475,9" *)
    logic[7:0] _e_5737;
    localparam[2:0] _e_5747 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29120;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29124;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29125;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29123;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29122;
    localparam[2:0] _e_5750 = 6;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5748;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29136;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29137;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29135;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29134;
    (* src = "src/sm.spade:476,54" *)
    logic _e_5751;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29146;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29147;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29145;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29144;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29156;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29157;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29155;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29154;
    (* src = "src/sm.spade:477,9" *)
    logic[7:0] _e_5755;
    localparam[7:0] _e_5758 = 0;
    (* src = "src/sm.spade:476,12" *)
    logic[7:0] _e_5739;
    (* src = "src/sm.spade:474,12" *)
    logic[7:0] _e_5721;
    (* src = "src/sm.spade:472,19" *)
    logic[7:0] \irq_clr ;
    (* src = "src/sm.spade:483,9" *)
    logic[31:0] \isr_n ;
    (* src = "src/sm.spade:483,9" *)
    logic[5:0] \isr_count_n ;
    (* src = "src/sm.spade:483,9" *)
    logic[32:0] \rx_word ;
    (* src = "src/sm.spade:484,9" *)
    logic[31:0] \osr_n ;
    (* src = "src/sm.spade:484,9" *)
    logic[5:0] \osr_count_n ;
    (* src = "src/sm.spade:484,9" *)
    logic \popped ;
    (* src = "src/sm.spade:486,25" *)
    logic _e_5771;
    localparam[7:0] _e_5774 = 0;
    (* src = "src/sm.spade:486,48" *)
    logic[7:0] _e_5775;
    (* src = "src/sm.spade:486,22" *)
    logic[7:0] \fetch_addr ;
    localparam[7:0] _e_5785 = 0;
    (* src = "src/sm.spade:487,14" *)
    reg[7:0] \pc ;
    localparam[2:0] _e_5794 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5792;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29168;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29169;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29167;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29166;
    (* src = "src/sm.spade:489,44" *)
    logic _e_5795;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29178;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29179;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29177;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29176;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29188;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29187;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_5797;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29196;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29197;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29195;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29194;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29206;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29205;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29204;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29214;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29215;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29213;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \wait_count ;
    localparam[31:0] _e_5805 = 32'd0;
    (* src = "src/sm.spade:491,12" *)
    logic _e_5807;
    localparam[31:0] _e_5810 = 32'd0;
    (* src = "src/sm.spade:491,64" *)
    logic[31:0] _e_5815;
    (* src = "src/sm.spade:491,36" *)
    logic[31:0] _e_5811;
    (* src = "src/sm.spade:491,9" *)
    logic[31:0] _e_5806;
    (* src = "src/sm.spade:490,14" *)
    reg[31:0] \x ;
    localparam[31:0] _e_5824 = 32'd0;
    (* src = "src/sm.spade:493,12" *)
    logic _e_5826;
    localparam[31:0] _e_5829 = 32'd0;
    (* src = "src/sm.spade:493,36" *)
    logic[31:0] _e_5830;
    (* src = "src/sm.spade:493,9" *)
    logic[31:0] _e_5825;
    (* src = "src/sm.spade:492,14" *)
    reg[31:0] \y ;
    localparam[31:0] _e_5839 = 32'd0;
    (* src = "src/sm.spade:495,12" *)
    logic _e_5841;
    localparam[31:0] _e_5844 = 32'd0;
    (* src = "src/sm.spade:495,36" *)
    logic[31:0] _e_5845;
    (* src = "src/sm.spade:495,9" *)
    logic[31:0] _e_5840;
    (* src = "src/sm.spade:494,14" *)
    reg[31:0] \isr ;
    localparam[5:0] _e_5854 = 0;
    (* src = "src/sm.spade:497,12" *)
    logic _e_5856;
    localparam[5:0] _e_5859 = 0;
    (* src = "src/sm.spade:497,35" *)
    logic[5:0] _e_5860;
    (* src = "src/sm.spade:497,9" *)
    logic[5:0] _e_5855;
    (* src = "src/sm.spade:496,14" *)
    reg[5:0] \isr_count ;
    localparam[31:0] _e_5869 = 32'd0;
    (* src = "src/sm.spade:499,12" *)
    logic _e_5871;
    localparam[31:0] _e_5874 = 32'd0;
    (* src = "src/sm.spade:499,36" *)
    logic[31:0] _e_5875;
    (* src = "src/sm.spade:499,9" *)
    logic[31:0] _e_5870;
    (* src = "src/sm.spade:498,14" *)
    reg[31:0] \osr ;
    localparam[5:0] _e_5884 = 32;
    (* src = "src/sm.spade:501,12" *)
    logic _e_5886;
    localparam[5:0] _e_5889 = 32;
    (* src = "src/sm.spade:501,36" *)
    logic[5:0] _e_5890;
    (* src = "src/sm.spade:501,9" *)
    logic[5:0] _e_5885;
    (* src = "src/sm.spade:500,14" *)
    reg[5:0] \osr_count ;
    localparam[4:0] _e_5899 = 0;
    (* src = "src/sm.spade:503,12" *)
    logic _e_5901;
    localparam[4:0] _e_5904 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29224;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29225;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29223;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29222;
    localparam[4:0] _e_5912 = 1;
    (* src = "src/sm.spade:506,13" *)
    logic[4:0] _e_5910;
    (* src = "src/sm.spade:507,16" *)
    logic[4:0] _e_5913;
    (* src = "src/sm.spade:505,16" *)
    logic[4:0] _e_5905;
    (* src = "src/sm.spade:503,9" *)
    logic[4:0] _e_5900;
    (* src = "src/sm.spade:502,14" *)
    reg[4:0] \delay ;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29234;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29235;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29233;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_5921;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29244;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29245;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29243;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \code_done ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29254;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29255;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29253;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic \set_done ;
    (* src = "src/sm.spade:516,20" *)
    logic \code_bit ;
    (* src = "src/sm.spade:517,22" *)
    logic \code_level ;
    localparam[2:0] _e_5946 = 1;
    (* src = "src/sm.spade:518,34" *)
    logic[3:0] _e_5944;
    (* src = "src/sm.spade:518,28" *)
    logic[2:0] \run_inc ;
    (* src = "src/sm.spade:519,32" *)
    logic _e_5949;
    localparam[2:0] _e_5957 = 0;
    (* src = "src/sm.spade:520,9" *)
    logic[2:0] _e_5952;
    (* src = "<compiler dir>/core/ops.spade:29,9" *)
    logic _e_5960;
    localparam[2:0] _e_5966 = 1;
    (* src = "src/sm.spade:522,9" *)
    logic[2:0] _e_5959;
    (* src = "src/sm.spade:519,29" *)
    logic[2:0] \run_data ;
    (* src = "src/sm.spade:524,37" *)
    logic _e_5969;
    (* src = "src/sm.spade:524,53" *)
    logic[31:0] _e_5972;
    (* src = "src/sm.spade:524,34" *)
    logic[31:0] \crc_load_raw ;
    (* src = "src/sm.spade:525,35" *)
    logic[31:0] _e_5979;
    logic[31:0] lhs_n20;
    logic[31:0] rhs_n20;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[31:0] _e_29267;
    logic[31:0] \crc_load ;
    localparam[31:0] _e_5985 = 32'd0;
    (* src = "src/sm.spade:527,12" *)
    logic _e_5987;
    localparam[31:0] _e_5990 = 32'd0;
    localparam[2:0] _e_5997 = 5;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_5995;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29276;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29277;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29275;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29274;
    localparam[2:0] _e_6000 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_29284;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29288;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29289;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29287;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29286;
    (* src = "src/sm.spade:532,27" *)
    logic[31:0] _e_6008;
    (* src = "src/sm.spade:532,13" *)
    logic[31:0] _e_6006;
    (* src = "src/sm.spade:531,16" *)
    logic[31:0] _e_6003;
    (* src = "src/sm.spade:529,16" *)
    logic[31:0] _e_5991;
    (* src = "src/sm.spade:527,9" *)
    logic[31:0] _e_5986;
    (* src = "src/sm.spade:526,14" *)
    reg[31:0] \crc ;
    localparam[2:0] _e_6016 = 0;
    (* src = "src/sm.spade:537,12" *)
    logic _e_6019;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29298;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29299;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29297;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6018;
    localparam[2:0] _e_6023 = 0;
    (* src = "src/sm.spade:540,16" *)
    logic _e_6028;
    localparam[2:0] _e_6031 = 0;
    localparam[2:0] _e_6033 = 1;
    (* src = "src/sm.spade:540,13" *)
    logic[2:0] _e_6027;
    (* src = "src/sm.spade:541,16" *)
    logic[2:0] _e_6034;
    (* src = "src/sm.spade:539,16" *)
    logic[2:0] _e_6024;
    (* src = "src/sm.spade:537,9" *)
    logic[2:0] _e_6017;
    (* src = "src/sm.spade:536,14" *)
    reg[2:0] \run ;
    localparam[0:0] _e_6043 = 0;
    (* src = "src/sm.spade:547,12" *)
    logic _e_6045;
    localparam[0:0] _e_6048 = 0;
    (* src = "src/sm.spade:550,13" *)
    logic _e_6052;
    localparam[4:0] _e_6064 = 1;
    logic[4:0] lhs_n21;
    logic[4:0] rhs_n21;
    (* src = "<compiler dir>/core/ops.spade:329,34" *)
    logic[4:0] _e_29309;
    logic[4:0] _e_29308;
    localparam[4:0] _e_6065 = 1;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6061;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29318;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29319;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29317;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29316;
    (* src = "src/sm.spade:555,13" *)
    logic _e_6069;
    (* src = "src/sm.spade:553,16" *)
    logic _e_6066;
    (* src = "src/sm.spade:551,16" *)
    logic _e_6058;
    (* src = "src/sm.spade:549,16" *)
    logic _e_6049;
    (* src = "src/sm.spade:547,9" *)
    logic _e_6044;
    (* src = "src/sm.spade:546,14" *)
    reg \level ;
    localparam[0:0] _e_6082 = 0;
    (* src = "src/sm.spade:561,12" *)
    logic _e_6085;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29328;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29329;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29327;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_6084;
    localparam[0:0] _e_6089 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29338;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29339;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29337;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6091;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29348;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29347;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29346;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29356;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29357;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29355;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6098;
    (* src = "src/sm.spade:565,16" *)
    logic _e_6097;
    (* src = "src/sm.spade:563,16" *)
    logic _e_6090;
    (* src = "src/sm.spade:561,9" *)
    logic _e_6083;
    (* src = "src/sm.spade:560,14" *)
    reg \half ;
    localparam[0:0] _e_6108 = 0;
    (* src = "src/sm.spade:571,12" *)
    logic _e_6110;
    localparam[0:0] _e_6113 = 0;
    (* src = "src/sm.spade:571,37" *)
    logic _e_6114;
    (* src = "src/sm.spade:571,9" *)
    logic _e_6109;
    (* src = "src/sm.spade:570,14" *)
    reg \last ;
    (* src = "src/sm.spade:580,35" *)
    logic[4:0] _e_6122;
    localparam[4:0] _e_6124 = 0;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6121;
    localparam[4:0] _e_6126 = 0;
    (* src = "src/sm.spade:580,72" *)
    logic[4:0] _e_6130;
    localparam[4:0] _e_6132 = 1;
    (* src = "src/sm.spade:580,71" *)
    logic[4:0] _e_6129;
    localparam[4:0] _e_6133 = 1;
    (* src = "src/sm.spade:580,71" *)
    logic[4:0] _e_6128;
    (* src = "src/sm.spade:580,32" *)
    logic[4:0] \half_period ;
    (* src = "src/sm.spade:581,45" *)
    logic[4:0] _e_6139;
    localparam[4:0] _e_6141 = 31;
    (* src = "<compiler dir>/core/ops.spade:58,9" *)
    logic _e_6138;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29370;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29371;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29369;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6136;
    (* src = "src/sm.spade:581,75" *)
    logic[4:0] _e_6145;
    localparam[4:0] _e_6147 = 1;
    (* src = "src/sm.spade:581,75" *)
    logic[5:0] _e_6144;
    (* src = "src/sm.spade:581,69" *)
    logic[4:0] _e_6143;
    (* src = "src/sm.spade:581,105" *)
    logic[4:0] _e_6149;
    (* src = "src/sm.spade:581,34" *)
    logic[4:0] \period_nudged ;
    localparam[4:0] _e_6155 = 0;
    (* src = "src/sm.spade:583,12" *)
    logic _e_6157;
    localparam[4:0] _e_6160 = 0;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29380;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29381;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29379;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29378;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29390;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29391;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29389;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29388;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29400;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29401;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29399;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29398;
    localparam[4:0] _e_6180 = 1;
    (* src = "src/sm.spade:590,13" *)
    logic[4:0] _e_6178;
    (* src = "src/sm.spade:589,16" *)
    logic[4:0] _e_6173;
    (* src = "src/sm.spade:587,16" *)
    logic[4:0] _e_6169;
    (* src = "src/sm.spade:585,16" *)
    logic[4:0] _e_6161;
    (* src = "src/sm.spade:583,9" *)
    logic[4:0] _e_6156;
    (* src = "src/sm.spade:582,14" *)
    reg[4:0] \pace ;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29410;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29411;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29409;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6191;
    (* src = "src/sm.spade:604,49" *)
    logic[32:0] _e_6199;
    (* src = "src/sm.spade:604,18" *)
    logic[32:0] _e_6194;
    (* src = "src/sm.spade:607,34" *)
    logic[16:0] _e_29421;
    (* src = "<compiler dir>/stdlib/option.spade:74,13" *)
    logic[15:0] __n5;
    logic _e_29423;
    localparam[0:0] _e_29424 = 1;
    logic _e_29425;
    localparam[0:0] _e_29420 = 1;
    logic _e_29426;
    localparam[0:0] _e_29422 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:73,9" *)
    logic _e_6204;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29434;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29435;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29433;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6202;
    localparam[2:0] _e_6214 = 2;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6212;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29446;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29447;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29445;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29444;
    localparam[2:0] _e_6221 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6219;
    (* src = "<compiler dir>/core/ops.spade:255,29" *)
    logic _e_29458;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29457;
    (* src = "<compiler dir>/core/ops.spade:255,9" *)
    logic _e_29456;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29466;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29467;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29465;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6218;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29476;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29477;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29475;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29474;
    (* src = "src/sm.spade:609,93" *)
    logic _e_6225;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29486;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29487;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29485;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6216;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29496;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29497;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29495;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29494;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29506;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29507;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29505;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6208;
    localparam[2:0] _e_6233 = 3;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6231;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29518;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29519;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29517;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6230;
    localparam[2:0] _e_6241 = 4;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_6239;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29530;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29531;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29529;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6238;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29540;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29541;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29539;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6237;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29550;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29551;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29549;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6236;
    (* src = "src/sm.spade:610,101" *)
    logic _e_6245;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29560;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29561;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29559;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29558;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29570;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29571;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29569;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29568;
    (* src = "<compiler dir>/core/ops.spade:297,29" *)
    logic _e_29580;
    (* src = "<compiler dir>/core/ops.spade:297,37" *)
    logic _e_29581;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_29579;
    (* src = "<compiler dir>/core/ops.spade:297,9" *)
    logic _e_6227;
    (* src = "src/sm.spade:595,5" *)
    logic[134:0] _e_6183;
    logic[2:0] __n6;
    logic[2:0] __n7;
    logic[2:0] __n8;
    logic[2:0] __n9;
    logic[2:0] __n10;
    logic[2:0] \op ;
    logic[2:0] __n11;
    logic[2:0] __n12;
    logic[2:0] \hi3 ;
    logic[2:0] __n13;
    logic \is_pull ;
    logic[1:0] \wait_src ;
    logic[2:0] __n14;
    logic[1:0] \mov_op ;
    assign _e_4373 = \i [93];
    assign _e_4376 = \i [74:58];
    assign \_  = _e_4376[15:0];
    assign _e_27745 = _e_4376[16] == 1'd1;
    assign _e_27747 = _e_27745 && _e_27746;
    assign _e_27748 = _e_4376[16] == 1'd0;
    always_comb begin
        priority casez ({_e_27747, _e_27748})
            2'b1?: _e_4375 = _e_27742;
            2'b01: _e_4375 = _e_27744;
            2'b?: _e_4375 = 1'dx;
        endcase
    end
    assign _e_27756 = {_e_4373};
    assign _e_27757 = {_e_4375};
    assign _e_27755 = _e_27756 | _e_27757;
    assign \running  = _e_27755;
    assign \tick  = \div_counter  == _e_4381;
    assign _e_4384 = \div_frac ;
    assign _e_4387 = \cfg [150:143];
    assign _e_4386 = _e_4387;
    assign \frac_sum  = _e_4384 + _e_4386;
    assign _e_4391 = \frac_sum  >> _e_4393;
    assign \frac_carry  = {8'b0, _e_4391};
    assign _e_4400 = \i [92];
    assign _e_4405 = \i [75];
    assign _e_4415 = \cfg [166:151];
    assign _e_4414 = {1'b0, _e_4415};
    assign _e_4413 = _e_4414 + \frac_carry ;
    assign _e_4412 = _e_4413[16:0];
    (* src = "src/sm.spade:147,13" *)
    
    \core::ops::impl#81::wrapping_sub[2248]  \wrapping_sub_0 (.self_i(\div_counter ), .rhs_i(_e_4421), .output__(_e_4419));
    assign _e_4409 = \tick  ? _e_4412 : _e_4419;
    assign _e_4404 = _e_4405 ? \div_counter  : _e_4409;
    assign _e_4399 = _e_4400 ? _e_4403 : _e_4404;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_counter  <= _e_4398;
        end
        else begin
            \div_counter  <= _e_4399;
        end
    end
    assign _e_4427 = \i [92];
    assign _e_4433 = \i [75];
    assign _e_27768 = {\tick };
    assign _e_27767 = ~_e_27768;
    assign _e_4435 = _e_27767;
    assign _e_27776 = {_e_4433};
    assign _e_27777 = {_e_4435};
    assign _e_27775 = _e_27776 | _e_27777;
    assign _e_27774 = _e_27775;
    assign _e_4440 = \frac_sum [7:0];
    assign _e_4431 = _e_27774 ? \div_frac  : _e_4440;
    assign _e_4426 = _e_4427 ? _e_4430 : _e_4431;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \div_frac  <= _e_4425;
        end
        else begin
            \div_frac  <= _e_4426;
        end
    end
    assign _e_27786 = {\tick };
    assign _e_27787 = {\running };
    assign _e_27785 = _e_27786 & _e_27787;
    assign _e_27784 = _e_27785;
    assign _e_4448 = \i [92];
    assign _e_27796 = {_e_4448};
    assign _e_27795 = ~_e_27796;
    assign _e_4447 = _e_27795;
    assign _e_27804 = {_e_27784};
    assign _e_27805 = {_e_4447};
    assign _e_27803 = _e_27804 & _e_27805;
    assign _e_4443 = _e_27803;
    assign _e_4451 = \i [75];
    assign _e_27814 = {_e_4451};
    assign _e_27813 = ~_e_27814;
    assign _e_27812 = _e_27813;
    assign _e_27822 = {_e_4443};
    assign _e_27823 = {_e_27812};
    assign _e_27821 = _e_27822 & _e_27823;
    assign \step  = _e_27821;
    assign \in_delay  = \delay  != _e_4456;
    assign _e_27834 = {\in_delay };
    assign _e_27833 = ~_e_27834;
    assign _e_4460 = _e_27833;
    assign _e_27842 = {\step };
    assign _e_27843 = {_e_4460};
    assign _e_27841 = _e_27842 & _e_27843;
    assign \issue  = _e_27841;
    assign _e_4464 = \i [74:58];
    assign \f  = _e_4464[15:0];
    assign _e_6700 = _e_4464[16] == 1'd1;
    assign _e_6702 = _e_6700 && _e_6701;
    assign _e_6704 = _e_4464[16] == 1'd0;
    assign _e_4470 = \i [91:76];
    always_comb begin
        priority casez ({_e_6702, _e_6704})
            2'b1?: \instr  = \f ;
            2'b01: \instr  = _e_4470;
            2'b?: \instr  = 16'dx;
        endcase
    end
    assign _e_4474 = \instr  >> _e_4476;
    assign __n1 = _e_4474[2:0];
    assign _e_4479 = \instr  >> _e_4481;
    assign \sd  = _e_4479[4:0];
    assign _e_4484 = \instr  >> _e_4486;
    assign \dst  = _e_4484[2:0];
    assign \lo5  = \instr [4:0];
    assign _e_4493 = \instr  >> _e_4495;
    assign \lhs  = _e_4493;
    assign \rhs  = _e_4496;
    assign _e_27853 = \lhs  & \rhs ;
    assign _e_4492 = _e_27853;
    assign \bit7  = _e_4492 == _e_4497;
    assign _e_4501 = \instr  >> _e_4503;
    assign lhs_n1 = _e_4501;
    assign rhs_n1 = _e_4504;
    assign _e_27863 = lhs_n1 & rhs_n1;
    assign _e_4500 = _e_27863;
    assign \bit6  = _e_4500 == _e_4505;
    assign _e_4509 = \instr  >> _e_4511;
    assign lhs_n2 = _e_4509;
    assign rhs_n2 = _e_4512;
    assign _e_27873 = lhs_n2 & rhs_n2;
    assign _e_27872 = _e_27873;
    assign \bit5  = _e_27872 == _e_4513;
    assign _e_4517 = \cfg [84:82];
    assign _e_4516 = _e_4517 > _e_4519;
    assign _e_4523 = \cfg [84:82];
    assign \side_bits  = _e_4516 ? _e_4521 : _e_4523;
    (* src = "src/sm.spade:173,31" *)
    
    \core::ops::impl#81::wrapping_sub[2251]  \wrapping_sub_1 (.self_i(_e_4527), .rhs_i(\side_bits ), .output__(\delay_bits ));
    assign _e_4532 = {1'b0, \sd };
    assign _e_4534 = {3'b0, \delay_bits };
    assign _e_4531 = _e_4532 >> _e_4534;
    assign \side_val  = _e_4531[4:0];
    assign _e_4541 = {3'b0, \delay_bits };
    (* src = "src/sm.spade:175,41" *)
    
    \ferisc::bits::low_mask32  \low_mask32_0 (.n_i(_e_4541), .output__(_e_4540));
    assign _e_4539 = _e_4540[4:0];
    assign lhs_n3 = \sd ;
    assign rhs_n3 = _e_4539;
    assign _e_27885 = lhs_n3 & rhs_n3;
    assign \delay_val  = _e_27885;
    (* src = "src/sm.spade:177,15" *)
    
    \ferisc::sm::count_of  \count_of_0 (.field_i(\lo5 ), .output__(\cnt ));
    (* src = "src/sm.spade:178,20" *)
    
    \ferisc::bits::count_mask32  \count_mask32_0 (.field_i(\lo5 ), .output__(\cnt_mask ));
    assign _e_4552 = \i [57:42];
    assign _e_4554 = \cfg [81:78];
    (* src = "src/sm.spade:179,34" *)
    
    \ferisc::bits::rotr16  \rotr16_0 (.v_i(_e_4552), .s_i(_e_4554), .output__(_e_4551));
    assign \in_pins  = {16'b0, _e_4551};
    assign _e_4559 = \cfg [110:105];
    assign \osr_exhausted  = \osr_count  >= _e_4559;
    assign _e_4563 = \i [1];
    assign \status  = _e_4563 ? _e_4566 : _e_4568;
    assign _e_4572 = \cfg [77];
    assign _e_4574 = __n1 == _e_4576;
    assign _e_27896 = {_e_4572};
    assign _e_27897 = {_e_4574};
    assign _e_27895 = _e_27896 & _e_27897;
    assign _e_4571 = _e_27895;
    assign _e_4577 = \dst  == _e_4579;
    assign _e_27908 = {_e_4571};
    assign _e_27909 = {_e_4577};
    assign _e_27907 = _e_27908 & _e_27909;
    assign \coded_out  = _e_27907;
    assign _e_4583 = \cfg [76];
    assign _e_4585 = __n1 == _e_4587;
    assign _e_27920 = {_e_4583};
    assign _e_27921 = {_e_4585};
    assign _e_27919 = _e_27920 & _e_27921;
    assign _e_4582 = _e_27919;
    assign _e_4588 = \dst  == _e_4590;
    assign _e_27932 = {_e_4582};
    assign _e_27933 = {_e_4588};
    assign _e_27931 = _e_27932 & _e_27933;
    assign \coded_in  = _e_27931;
    assign _e_4595 = \cfg [77];
    assign _e_4597 = \cfg [76];
    assign _e_27942 = {_e_4595};
    assign _e_27943 = {_e_4597};
    assign _e_27941 = _e_27942 | _e_27943;
    assign _e_4594 = _e_27941;
    assign _e_4599 = __n1 == _e_4601;
    assign _e_27954 = {_e_4594};
    assign _e_27955 = {_e_4599};
    assign _e_27953 = _e_27954 & _e_27955;
    assign _e_4593 = _e_27953;
    assign _e_27962 = \dst  == _e_4604;
    assign _e_27966 = {_e_4593};
    assign _e_27967 = {_e_27962};
    assign _e_27965 = _e_27966 & _e_27967;
    assign \coded_set  = _e_27965;
    assign _e_27976 = {\coded_out };
    assign _e_27977 = {\coded_in };
    assign _e_27975 = _e_27976 | _e_27977;
    assign _e_4607 = _e_27975;
    assign _e_27986 = {_e_4607};
    assign _e_27987 = {\coded_set };
    assign _e_27985 = _e_27986 | _e_27987;
    assign \coded  = _e_27985;
    assign \manch  = \cfg [72];
    assign _e_27996 = {\manch };
    assign _e_27995 = ~_e_27996;
    assign _e_27994 = _e_27995;
    assign _e_4620 = \cfg [71:69];
    assign _e_4619 = _e_4620 != _e_4622;
    assign _e_28006 = {_e_27994};
    assign _e_28007 = {_e_4619};
    assign _e_28005 = _e_28006 & _e_28007;
    assign _e_28004 = _e_28005;
    assign _e_4625 = \cfg [71:69];
    assign _e_4623 = \run  >= _e_4625;
    assign _e_28018 = {_e_28004};
    assign _e_28019 = {_e_4623};
    assign _e_28017 = _e_28018 & _e_28019;
    assign \stuff_due  = _e_28017;
    assign _e_28028 = {\half };
    assign _e_28027 = ~_e_28028;
    assign _e_4633 = _e_28027;
    assign _e_4630 = \coded_in  ? _e_4633 : \half ;
    assign _e_28036 = {\manch };
    assign _e_28037 = {_e_4630};
    assign _e_28035 = _e_28036 & _e_28037;
    assign \manch_due  = _e_28035;
    assign _e_28046 = {\stuff_due };
    assign _e_28047 = {\manch_due };
    assign _e_28045 = _e_28046 | _e_28047;
    assign \extra_due  = _e_28045;
    assign \pace_wait  = \pace  != _e_4644;
    assign _e_28058 = {\issue };
    assign _e_28059 = {\coded };
    assign _e_28057 = _e_28058 & _e_28059;
    assign _e_4648 = _e_28057;
    assign _e_28068 = {\pace_wait };
    assign _e_28067 = ~_e_28068;
    assign _e_28066 = _e_28067;
    assign _e_28076 = {_e_4648};
    assign _e_28077 = {_e_28066};
    assign _e_28075 = _e_28076 & _e_28077;
    assign _e_4647 = _e_28075;
    assign _e_28086 = {_e_4647};
    assign _e_28087 = {\extra_due };
    assign _e_28085 = _e_28086 & _e_28087;
    assign \slot  = _e_28085;
    assign _e_4659 = \cfg [77];
    assign _e_28096 = {\coded_set };
    assign _e_28097 = {_e_4659};
    assign _e_28095 = _e_28096 & _e_28097;
    assign _e_4657 = _e_28095;
    assign _e_28106 = {\coded_out };
    assign _e_28107 = {_e_4657};
    assign _e_28105 = _e_28106 | _e_28107;
    assign \slot_drives  = _e_28105;
    assign _e_4666 = \cfg [76];
    assign _e_28116 = {\coded_set };
    assign _e_28117 = {_e_4666};
    assign _e_28115 = _e_28116 & _e_28117;
    assign _e_28114 = _e_28115;
    assign _e_28126 = {\coded_in };
    assign _e_28127 = {_e_28114};
    assign _e_28125 = _e_28126 | _e_28127;
    assign \slot_checks  = _e_28125;
    assign lhs_n4 = \in_pins ;
    assign rhs_n4 = _e_4672;
    assign _e_28137 = lhs_n4 & rhs_n4;
    assign _e_4670 = _e_28137;
    assign \sample  = _e_4670 == _e_4673;
    assign _e_4676 = \cfg [74];
    assign _e_4680 = \cfg [75];
    assign _e_28146 = {\level };
    assign _e_28145 = ~_e_28146;
    assign _e_4682 = _e_28145;
    assign _e_28154 = {_e_4680};
    assign _e_28155 = {_e_4682};
    assign _e_28153 = _e_28154 & _e_28155;
    assign _e_4679 = _e_28153;
    assign _e_28164 = {\level };
    assign _e_28163 = ~_e_28164;
    assign _e_28162 = _e_28163;
    assign \stuff_line  = _e_4676 ? _e_4679 : _e_28162;
    assign \extra_line  = \manch  ? \level  : \stuff_line ;
    assign _e_28172 = {\slot };
    assign _e_28173 = {\slot_checks };
    assign _e_28171 = _e_28172 & _e_28173;
    assign _e_28170 = _e_28171;
    assign _e_28182 = {\manch };
    assign _e_28181 = ~_e_28182;
    assign _e_28180 = _e_28181;
    assign _e_28190 = {_e_28170};
    assign _e_28191 = {_e_28180};
    assign _e_28189 = _e_28190 & _e_28191;
    assign _e_28188 = _e_28189;
    assign _e_4703 = \sample  != \stuff_line ;
    assign _e_28202 = {_e_28188};
    assign _e_28203 = {_e_4703};
    assign _e_28201 = _e_28202 & _e_28203;
    assign _e_28200 = _e_28201;
    assign _e_28212 = {\issue };
    assign _e_28213 = {\coded_in };
    assign _e_28211 = _e_28212 & _e_28213;
    assign _e_4710 = _e_28211;
    assign _e_28222 = {\pace_wait };
    assign _e_28221 = ~_e_28222;
    assign _e_4713 = _e_28221;
    assign _e_28230 = {_e_4710};
    assign _e_28231 = {_e_4713};
    assign _e_28229 = _e_28230 & _e_28231;
    assign _e_28228 = _e_28229;
    assign _e_28240 = {\extra_due };
    assign _e_28239 = ~_e_28240;
    assign _e_4715 = _e_28239;
    assign _e_28248 = {_e_28228};
    assign _e_28249 = {_e_4715};
    assign _e_28247 = _e_28248 & _e_28249;
    assign _e_28246 = _e_28247;
    assign _e_28258 = {_e_28246};
    assign _e_28259 = {\manch };
    assign _e_28257 = _e_28258 & _e_28259;
    assign _e_4707 = _e_28257;
    assign _e_4718 = \sample  == \level ;
    assign _e_28270 = {_e_4707};
    assign _e_28271 = {_e_4718};
    assign _e_28269 = _e_28270 & _e_28271;
    assign _e_4706 = _e_28269;
    assign _e_28280 = {_e_28200};
    assign _e_28281 = {_e_4706};
    assign _e_28279 = _e_28280 | _e_28281;
    assign \stuff_err  = _e_28279;
    assign _e_4726 = \cfg [76];
    assign _e_28290 = {\step };
    assign _e_28291 = {_e_4726};
    assign _e_28289 = _e_28290 & _e_28291;
    assign _e_28288 = _e_28289;
    assign _e_4728 = \cfg [73];
    assign _e_28300 = {_e_28288};
    assign _e_28301 = {_e_4728};
    assign _e_28299 = _e_28300 & _e_28301;
    assign _e_28298 = _e_28299;
    assign _e_4730 = \sample  != \last ;
    assign _e_28312 = {_e_28298};
    assign _e_28313 = {_e_4730};
    assign _e_28311 = _e_28312 & _e_28313;
    assign \edge  = _e_28311;
    assign \x_zero  = \x  == _e_4736;
    assign _e_4739 = \cfg [126:123];
    assign \jmp_flag  = _e_4739[2:0];
    assign _e_6705 = \dst  == _e_6706;
    assign _e_6707 = \dst  == _e_6708;
    assign _e_6709 = \dst  == _e_6710;
    assign _e_28324 = {\x_zero };
    assign _e_28323 = ~_e_28324;
    assign _e_4749 = _e_28323;
    assign _e_6711 = \dst  == _e_6712;
    assign _e_4752 = \y  == _e_4754;
    assign _e_6713 = \dst  == _e_6714;
    assign _e_28332 = \y  != _e_4758;
    assign _e_6715 = \dst  == _e_6716;
    assign _e_4760 = \x  != \y ;
    assign _e_6717 = \dst  == _e_6718;
    assign _e_4765 = \cfg [122];
    assign _e_4769 = \i [41:34];
    (* src = "src/sm.spade:224,31" *)
    
    \ferisc::bits::bit8  \bit8_0 (.v_i(_e_4769), .i_i(\jmp_flag ), .output__(_e_4768));
    assign _e_4774 = \i [57:42];
    assign _e_4776 = \cfg [126:123];
    (* src = "src/sm.spade:224,62" *)
    
    \ferisc::bits::bit16  \bit16_0 (.v_i(_e_4774), .i_i(_e_4776), .output__(_e_4773));
    assign _e_4764 = _e_4765 ? _e_4768 : _e_4773;
    assign _e_28338 = {\osr_exhausted };
    assign _e_28337 = ~_e_28338;
    assign _e_28336 = _e_28337;
    always_comb begin
        priority casez ({_e_6705, _e_6707, _e_6709, _e_6711, _e_6713, _e_6715, _e_6717, _e_6719})
            8'b1???????: \jmp_taken  = _e_4745;
            8'b01??????: \jmp_taken  = \x_zero ;
            8'b001?????: \jmp_taken  = _e_4749;
            8'b0001????: \jmp_taken  = _e_4752;
            8'b00001???: \jmp_taken  = _e_28332;
            8'b000001??: \jmp_taken  = _e_4760;
            8'b0000001?: \jmp_taken  = _e_4764;
            8'b00000001: \jmp_taken  = _e_28336;
            8'b?: \jmp_taken  = 1'dx;
        endcase
    end
    assign \wait_index4  = \lo5 [3:0];
    assign \wait_index3  = \lo5 [2:0];
    assign _e_4789 = \instr  >> _e_4791;
    assign __n2 = _e_4789[1:0];
    assign _e_4794 = \i [125:94];
    (* src = "src/sm.spade:235,26" *)
    
    \core::ops::impl#81::wrapping_sub[2255]  \wrapping_sub_2 (.self_i(_e_4794), .rhs_i(\y ), .output__(\since_deadline ));
    assign _e_4799 = \since_deadline  >> _e_4801;
    assign \time_reached  = _e_4799 == _e_4802;
    assign _e_6720 = __n2 == _e_6721;
    assign _e_4808 = \i [57:42];
    (* src = "src/sm.spade:238,14" *)
    
    \ferisc::bits::bit16  \bit16_1 (.v_i(_e_4808), .i_i(\wait_index4 ), .output__(_e_4807));
    assign _e_6722 = __n2 == _e_6723;
    assign _e_4814 = \i [57:42];
    assign _e_4816 = \cfg [81:78];
    (* src = "src/sm.spade:239,20" *)
    
    \ferisc::bits::rotr16  \rotr16_1 (.v_i(_e_4814), .s_i(_e_4816), .output__(_e_4813));
    (* src = "src/sm.spade:239,14" *)
    
    \ferisc::bits::bit16  \bit16_2 (.v_i(_e_4813), .i_i(\wait_index4 ), .output__(_e_4812));
    assign _e_6724 = __n2 == _e_6725;
    assign _e_4821 = \i [41:34];
    (* src = "src/sm.spade:240,14" *)
    
    \ferisc::bits::bit8  \bit8_1 (.v_i(_e_4821), .i_i(\wait_index3 ), .output__(_e_4820));
    always_comb begin
        priority casez ({_e_6720, _e_6722, _e_6724, _e_6726})
            4'b1???: \wait_level  = _e_4807;
            4'b01??: \wait_level  = _e_4812;
            4'b001?: \wait_level  = _e_4820;
            4'b0001: \wait_level  = \time_reached ;
            4'b?: \wait_level  = 1'dx;
        endcase
    end
    assign \wait_ok  = \wait_level  == \bit7 ;
    assign _e_4833 = \cfg [166:151];
    assign _e_4832 = _e_4833;
    assign _e_4837 = \cfg [150:143];
    assign _e_4836 = _e_4837 == _e_4839;
    assign _e_4835 = _e_4836 ? _e_4841 : _e_4843;
    assign \step_slack  = _e_4832 + _e_4835;
    assign _e_4851 = __n1 == _e_4853;
    assign _e_28354 = {\issue };
    assign _e_28355 = {_e_4851};
    assign _e_28353 = _e_28354 & _e_28355;
    assign _e_28352 = _e_28353;
    assign _e_4854 = __n2 == _e_4856;
    assign _e_28366 = {_e_28352};
    assign _e_28367 = {_e_4854};
    assign _e_28365 = _e_28366 & _e_28367;
    assign _e_28364 = _e_28365;
    assign _e_28376 = {_e_28364};
    assign _e_28377 = {\bit7 };
    assign _e_28375 = _e_28376 & _e_28377;
    assign _e_4847 = _e_28375;
    assign _e_28386 = {_e_4847};
    assign _e_28387 = {\time_reached };
    assign _e_28385 = _e_28386 & _e_28387;
    assign _e_4846 = _e_28385;
    assign _e_4861 = {15'b0, \step_slack };
    assign _e_4859 = \since_deadline  > _e_4861;
    assign _e_28398 = {_e_4846};
    assign _e_28399 = {_e_4859};
    assign _e_28397 = _e_28398 & _e_28399;
    assign \late  = _e_28397;
    assign _e_4865 = \cfg [121];
    assign _e_28408 = {_e_4865};
    assign _e_28409 = {\x_zero };
    assign _e_28407 = _e_28408 & _e_28409;
    assign \wait_expired  = _e_28407;
    assign _e_4874 = \cfg [75];
    assign _e_28416 = \sample  == \level ;
    assign _e_4873 = _e_4874 ? _e_28416 : \sample ;
    assign \rx_bit  = \manch  ? \sample  : _e_4873;
    assign _e_6727 = \dst  == _e_6728;
    assign _e_4889 = \rx_bit  ? _e_4892 : _e_4894;
    assign _e_4886 = \coded_in  ? _e_4889 : \in_pins ;
    assign _e_6729 = \dst  == _e_6730;
    assign _e_6731 = \dst  == _e_6732;
    assign _e_6733 = \dst  == _e_6734;
    assign _e_6735 = \dst  == _e_6736;
    always_comb begin
        priority casez ({_e_6727, _e_6729, _e_6731, _e_6733, _e_6735, _e_6737})
            6'b1?????: \in_src  = _e_4886;
            6'b01????: \in_src  = \x ;
            6'b001???: \in_src  = \y ;
            6'b0001??: \in_src  = \isr ;
            6'b00001?: \in_src  = \osr ;
            6'b000001: \in_src  = _e_4906;
            6'b?: \in_src  = 32'dx;
        endcase
    end
    assign lhs_n5 = \in_src ;
    assign rhs_n5 = \cnt_mask ;
    assign _e_28421 = lhs_n5 & rhs_n5;
    assign \in_data  = _e_28421;
    (* src = "src/sm.spade:266,20" *)
    
    \ferisc::bits::sat_add32  \sat_add32_0 (.a_i(\isr_count ), .b_i(\cnt ), .output__(\in_count ));
    assign _e_4919 = \cfg [116:111];
    assign _e_4917 = \isr_count  >= _e_4919;
    assign _e_4925 = \cfg [116:111];
    (* src = "src/sm.spade:269,77" *)
    
    \core::ops::impl#81::wrapping_sub[2257]  \wrapping_sub_3 (.self_i(_e_4925), .rhs_i(\isr_count ), .output__(_e_4924));
    assign \push_need  = _e_4917 ? _e_4922 : _e_4924;
    assign _e_4930 = \cfg [120];
    assign _e_28428 = \cnt  >= \push_need ;
    assign _e_28432 = {_e_4930};
    assign _e_28433 = {_e_28428};
    assign _e_28431 = _e_28432 & _e_28433;
    assign \in_autopush  = _e_28431;
    assign _e_4938 = \i [0];
    assign _e_28442 = {\in_autopush };
    assign _e_28443 = {_e_4938};
    assign _e_28441 = _e_28442 & _e_28443;
    assign \in_stall  = _e_28441;
    assign _e_4942 = \cfg [119];
    assign _e_28452 = {_e_4942};
    assign _e_28453 = {\osr_exhausted };
    assign _e_28451 = _e_28452 & _e_28453;
    assign \out_refill  = _e_28451;
    assign _e_4948 = \i [1];
    assign _e_28462 = {\out_refill };
    assign _e_28463 = {_e_4948};
    assign _e_28461 = _e_28462 & _e_28463;
    assign \out_stall  = _e_28461;
    assign _e_4954 = \i [33:2];
    assign \osr_src  = \out_refill  ? _e_4954 : \osr ;
    assign \osr_count_src  = \out_refill  ? _e_4962 : \osr_count ;
    assign _e_4967 = \cfg [117];
    assign lhs_n6 = \osr_src ;
    assign rhs_n6 = _e_4973;
    assign _e_28473 = lhs_n6 & rhs_n6;
    assign _e_4971 = _e_28473;
    assign _e_28478 = _e_4971 == _e_4974;
    assign _e_4977 = \osr_src  >> _e_4979;
    assign _e_4976 = _e_4977 == _e_4980;
    assign \tx_bit  = _e_4967 ? _e_28478 : _e_4976;
    assign _e_28484 = {\tx_bit };
    assign _e_28483 = ~_e_28484;
    assign _e_4985 = _e_28483;
    assign _e_4988 = \cfg [75];
    assign _e_28490 = \tx_bit  == \level ;
    assign _e_4987 = _e_4988 ? _e_28490 : \tx_bit ;
    assign \tx_line  = \manch  ? _e_4985 : _e_4987;
    assign \is_in  = __n1 == _e_4999;
    assign _e_5004 = \cfg [118];
    assign _e_5007 = \cfg [117];
    assign \rot_right  = \is_in  ? _e_5004 : _e_5007;
    assign _e_5014 = \cfg [118];
    assign \bits  = \cnt_mask ;
    assign _e_28496 = ~\bits ;
    assign _e_5020 = _e_28496;
    assign lhs_n7 = \isr ;
    assign rhs_n7 = _e_5020;
    assign _e_28503 = lhs_n7 & rhs_n7;
    assign _e_5018 = _e_28503;
    assign lhs_n8 = _e_5018;
    assign rhs_n8 = \in_data ;
    assign _e_28511 = lhs_n8 | rhs_n8;
    assign _e_28510 = _e_28511;
    assign _e_5013 = _e_5014 ? _e_28510 : \isr ;
    assign _e_5027 = \cfg [117];
    assign bits_n1 = \cnt_mask ;
    assign _e_28518 = ~bits_n1;
    assign _e_5032 = _e_28518;
    assign lhs_n9 = \osr_src ;
    assign rhs_n9 = _e_5032;
    assign _e_28525 = lhs_n9 & rhs_n9;
    assign _e_28524 = _e_28525;
    assign _e_5026 = _e_5027 ? _e_28524 : \osr_src ;
    assign \rot_src  = \is_in  ? _e_5013 : _e_5026;
    (* src = "src/sm.spade:293,59" *)
    
    \core::ops::impl#81::wrapping_sub[2258]  \wrapping_sub_4 (.self_i(_e_5043), .rhs_i(\lo5 ), .output__(_e_5042));
    assign \rot_amount  = \rot_right  ? \lo5  : _e_5042;
    (* src = "src/sm.spade:294,15" *)
    
    \ferisc::bits::rotr32  \rotr32_0 (.v_i(\rot_src ), .s_i(\rot_amount ), .output__(\rot ));
    assign _e_5051 = \cfg [118];
    assign bits_n2 = \cnt_mask ;
    assign _e_28532 = ~bits_n2;
    assign _e_28531 = _e_28532;
    assign lhs_n10 = \rot ;
    assign rhs_n10 = _e_28531;
    assign _e_28539 = lhs_n10 & rhs_n10;
    assign _e_5057 = _e_28539;
    assign lhs_n11 = _e_5057;
    assign rhs_n11 = \in_data ;
    assign _e_28547 = lhs_n11 | rhs_n11;
    assign _e_28546 = _e_28547;
    assign \in_isr  = _e_5051 ? \rot  : _e_28546;
    assign _e_5064 = \cfg [117];
    assign lhs_n12 = \osr_src ;
    assign rhs_n12 = \cnt_mask ;
    assign _e_28555 = lhs_n12 & rhs_n12;
    assign _e_5067 = _e_28555;
    (* src = "src/sm.spade:300,67" *)
    
    \ferisc::bits::rotl32  \rotl32_0 (.v_i(\osr_src ), .s_i(\lo5 ), .output__(_e_5072));
    assign lhs_n13 = _e_5072;
    assign rhs_n13 = \cnt_mask ;
    assign _e_28563 = lhs_n13 & rhs_n13;
    assign _e_28562 = _e_28563;
    assign \out_data  = _e_5064 ? _e_5067 : _e_28562;
    assign _e_5078 = \cfg [117];
    assign bits_n3 = \cnt_mask ;
    assign _e_28570 = ~bits_n3;
    assign _e_28569 = _e_28570;
    assign lhs_n14 = \rot ;
    assign rhs_n14 = _e_28569;
    assign _e_28577 = lhs_n14 & rhs_n14;
    assign _e_28576 = _e_28577;
    assign \out_osr  = _e_5078 ? \rot  : _e_28576;
    (* src = "src/sm.spade:302,21" *)
    
    \ferisc::bits::sat_add32  \sat_add32_1 (.a_i(\osr_count_src ), .b_i(\cnt ), .output__(\out_count ));
    assign _e_28584 = {\bit6 };
    assign _e_28583 = ~_e_28584;
    assign _e_28582 = _e_28583;
    assign _e_5099 = \cfg [116:111];
    assign _e_28590 = \isr_count  >= _e_5099;
    assign _e_28594 = {_e_28582};
    assign _e_28595 = {_e_28590};
    assign _e_28593 = _e_28594 | _e_28595;
    assign \push_go  = _e_28593;
    assign _e_28604 = {\bit6 };
    assign _e_28603 = ~_e_28604;
    assign _e_5103 = _e_28603;
    assign _e_28612 = {_e_5103};
    assign _e_28613 = {\osr_exhausted };
    assign _e_28611 = _e_28612 | _e_28613;
    assign \pull_go  = _e_28611;
    assign _e_28622 = {\pull_go };
    assign _e_28623 = {\bit5 };
    assign _e_28621 = _e_28622 & _e_28623;
    assign _e_5111 = _e_28621;
    assign _e_5114 = \i [1];
    assign _e_28632 = {_e_5111};
    assign _e_28633 = {_e_5114};
    assign _e_28631 = _e_28632 & _e_28633;
    assign _e_28630 = _e_28631;
    assign _e_28642 = {\push_go };
    assign _e_28643 = {\bit5 };
    assign _e_28641 = _e_28642 & _e_28643;
    assign _e_28640 = _e_28641;
    assign _e_5121 = \i [0];
    assign _e_28652 = {_e_28640};
    assign _e_28653 = {_e_5121};
    assign _e_28651 = _e_28652 & _e_28653;
    assign _e_5117 = _e_28651;
    assign \pp_stall  = \bit7  ? _e_28630 : _e_5117;
    assign _e_5125 = \cfg [117];
    (* src = "src/sm.spade:313,49" *)
    
    \ferisc::bits::reverse32  \reverse32_0 (.v_i(\crc ), .output__(_e_5128));
    assign \crc_view  = _e_5125 ? _e_5128 : \crc ;
    assign \mov_src_sel  = \instr [2:0];
    assign _e_5137 = \instr  >> _e_5139;
    assign __n3 = _e_5137[1:0];
    assign _e_28660 = __n3 == _e_5144;
    assign _e_5146 = \i [125:94];
    assign \mov_null  = _e_28660 ? _e_5146 : _e_5149;
    assign _e_6738 = \mov_src_sel  == _e_6739;
    assign _e_6740 = \mov_src_sel  == _e_6741;
    assign _e_6742 = \mov_src_sel  == _e_6743;
    assign _e_6744 = \mov_src_sel  == _e_6745;
    assign _e_6746 = \mov_src_sel  == _e_6747;
    assign _e_6748 = \mov_src_sel  == _e_6749;
    assign _e_6750 = \mov_src_sel  == _e_6751;
    always_comb begin
        priority casez ({_e_6738, _e_6740, _e_6742, _e_6744, _e_6746, _e_6748, _e_6750, _e_6752})
            8'b1???????: \mov_raw  = \in_pins ;
            8'b01??????: \mov_raw  = \x ;
            8'b001?????: \mov_raw  = \y ;
            8'b0001????: \mov_raw  = \crc_view ;
            8'b00001???: \mov_raw  = \status ;
            8'b000001??: \mov_raw  = \isr ;
            8'b0000001?: \mov_raw  = \osr ;
            8'b00000001: \mov_raw  = \mov_null ;
            8'b?: \mov_raw  = 32'dx;
        endcase
    end
    assign _e_6753 = __n3 == _e_6754;
    assign bits_n4 = \mov_raw ;
    assign _e_28664 = ~bits_n4;
    assign _e_28663 = _e_28664;
    assign _e_6755 = __n3 == _e_6756;
    (* src = "src/sm.spade:330,14" *)
    
    \ferisc::bits::reverse32  \reverse32_1 (.v_i(\mov_raw ), .output__(_e_5176));
    always_comb begin
        priority casez ({_e_6753, _e_6755, _e_6757})
            3'b1??: \mov_val  = _e_28663;
            3'b01?: \mov_val  = _e_5176;
            3'b001: \mov_val  = \mov_raw ;
            3'b?: \mov_val  = 32'dx;
        endcase
    end
    assign _e_6758 = __n1 == _e_6759;
    assign _e_28670 = {\wait_ok };
    assign _e_28669 = ~_e_28670;
    assign _e_5185 = _e_28669;
    assign _e_28678 = {\wait_expired };
    assign _e_28677 = ~_e_28678;
    assign _e_5187 = _e_28677;
    assign _e_28686 = {_e_5185};
    assign _e_28687 = {_e_5187};
    assign _e_28685 = _e_28686 & _e_28687;
    assign _e_5184 = _e_28685;
    assign _e_6760 = __n1 == _e_6761;
    assign _e_6762 = __n1 == _e_6763;
    assign _e_6764 = __n1 == _e_6765;
    always_comb begin
        priority casez ({_e_6758, _e_6760, _e_6762, _e_6764, _e_6766})
            5'b1????: \op_stall  = _e_5184;
            5'b01???: \op_stall  = \in_stall ;
            5'b001??: \op_stall  = \out_stall ;
            5'b0001?: \op_stall  = \pp_stall ;
            5'b00001: \op_stall  = _e_5196;
            5'b?: \op_stall  = 1'dx;
        endcase
    end
    assign _e_28696 = {\pace_wait };
    assign _e_28697 = {\extra_due };
    assign _e_28695 = _e_28696 | _e_28697;
    assign _e_28694 = _e_28695;
    assign _e_28706 = {\coded };
    assign _e_28707 = {_e_28694};
    assign _e_28705 = _e_28706 & _e_28707;
    assign _e_28704 = _e_28705;
    assign _e_28716 = {\op_stall };
    assign _e_28717 = {_e_28704};
    assign _e_28715 = _e_28716 | _e_28717;
    assign \stall  = _e_28715;
    assign _e_28726 = {\stall };
    assign _e_28725 = ~_e_28726;
    assign _e_28724 = _e_28725;
    assign _e_28734 = {\issue };
    assign _e_28735 = {_e_28724};
    assign _e_28733 = _e_28734 & _e_28735;
    assign \complete  = _e_28733;
    assign _e_5214 = \pc  >> _e_5216;
    assign \page  = _e_5214[2:0];
    assign _e_28745 = \i [74:58];
    assign __n4 = _e_28745[15:0];
    assign _e_28747 = _e_28745[16] == 1'd1;
    assign _e_28749 = _e_28747 && _e_28748;
    assign _e_28750 = _e_28745[16] == 1'd0;
    always_comb begin
        priority casez ({_e_28749, _e_28750})
            2'b1?: _e_5219 = _e_28744;
            2'b01: _e_5219 = _e_28746;
            2'b?: _e_5219 = 1'dx;
        endcase
    end
    assign _e_5227 = \cfg [134:127];
    assign _e_28756 = \pc  == _e_5227;
    assign _e_5230 = \cfg [142:135];
    (* src = "src/sm.spade:354,101" *)
    
    \core::ops::impl#79::wrapping_add[2259]  \wrapping_add_0 (.self_i(\pc ), .rhs_i(_e_5235), .output__(_e_5233));
    assign _e_5224 = _e_28756 ? _e_5230 : _e_5233;
    assign \pc_seq  = _e_5219 ? \pc  : _e_5224;
    (* src = "src/sm.spade:355,31" *)
    
    \std::num::impl#32::concat[2231]  \concat_0 (.self_i(\page ), .other_i(\lo5 ), .output__(\jmp_target ));
    assign \out_target  = \out_data [7:0];
    assign \mov_target  = \mov_val [7:0];
    assign _e_28758 = __n1 == _e_5250;
    assign _e_5251 = \dst  == _e_5253;
    assign _e_28764 = {_e_28758};
    assign _e_28765 = {_e_5251};
    assign _e_28763 = _e_28764 & _e_28765;
    assign \take_out  = _e_28763;
    assign _e_5256 = __n1 == _e_5258;
    assign _e_28774 = \dst  == _e_5261;
    assign _e_28778 = {_e_5256};
    assign _e_28779 = {_e_28774};
    assign _e_28777 = _e_28778 & _e_28779;
    assign \take_mov  = _e_28777;
    assign _e_5264 = __n1 == _e_5266;
    assign _e_28790 = {_e_5264};
    assign _e_28791 = {\jmp_taken };
    assign _e_28789 = _e_28790 & _e_28791;
    assign \take_jmp  = _e_28789;
    assign _e_5277 = \take_jmp  ? \jmp_target  : \pc_seq ;
    assign _e_5273 = \take_mov  ? \mov_target  : _e_5277;
    assign \pc_next  = \take_out  ? \out_target  : _e_5273;
    (* src = "src/sm.spade:374,17" *)
    
    \core::ops::impl#81::wrapping_sub[2255]  \wrapping_sub_5 (.self_i(\x ), .rhs_i(_e_5286), .output__(\x_dec ));
    (* src = "src/sm.spade:375,17" *)
    
    \core::ops::impl#81::wrapping_sub[2255]  \wrapping_sub_6 (.self_i(\y ), .rhs_i(_e_5290), .output__(\y_dec ));
    assign \set_val  = {27'b0, \lo5 };
    assign _e_6767 = __n1 == _e_6768;
    assign _e_5300 = \dst  == _e_5302;
    assign _e_28802 = {\x_zero };
    assign _e_28801 = ~_e_28802;
    assign _e_5303 = _e_28801;
    assign _e_28810 = {_e_5300};
    assign _e_28811 = {_e_5303};
    assign _e_28809 = _e_28810 & _e_28811;
    assign _e_5299 = _e_28809;
    assign _e_5298 = _e_5299 ? \x_dec  : \x ;
    assign _e_6769 = __n1 == _e_6770;
    assign _e_28818 = \dst  == _e_5313;
    assign _e_5310 = _e_28818 ? \out_data  : \x ;
    assign _e_6771 = __n1 == _e_6772;
    assign _e_28820 = \dst  == _e_5322;
    assign _e_5319 = _e_28820 ? \mov_val  : \x ;
    assign _e_6773 = __n1 == _e_6774;
    assign _e_28822 = \dst  == _e_5331;
    assign _e_5328 = _e_28822 ? \set_val  : \x ;
    always_comb begin
        priority casez ({_e_6767, _e_6769, _e_6771, _e_6773, _e_6775})
            5'b1????: \x_next  = _e_5298;
            5'b01???: \x_next  = _e_5310;
            5'b001??: \x_next  = _e_5319;
            5'b0001?: \x_next  = _e_5328;
            5'b00001: \x_next  = \x ;
            5'b?: \x_next  = 32'dx;
        endcase
    end
    assign _e_6776 = __n1 == _e_6777;
    assign _e_5344 = \dst  == _e_5346;
    assign _e_5347 = \y  != _e_5349;
    assign _e_28830 = {_e_5344};
    assign _e_28831 = {_e_5347};
    assign _e_28829 = _e_28830 & _e_28831;
    assign _e_28828 = _e_28829;
    assign _e_5342 = _e_28828 ? \y_dec  : \y ;
    assign _e_6778 = __n1 == _e_6779;
    assign _e_28838 = \dst  == _e_5358;
    assign _e_5355 = _e_28838 ? \out_data  : \y ;
    assign _e_6780 = __n1 == _e_6781;
    assign _e_28840 = \dst  == _e_5367;
    assign _e_5364 = _e_28840 ? \mov_val  : \y ;
    assign _e_6782 = __n1 == _e_6783;
    assign _e_5374 = \dst  == _e_5376;
    assign _e_5373 = _e_5374 ? \set_val  : \y ;
    always_comb begin
        priority casez ({_e_6776, _e_6778, _e_6780, _e_6782, _e_6784})
            5'b1????: \y_next  = _e_5342;
            5'b01???: \y_next  = _e_5355;
            5'b001??: \y_next  = _e_5364;
            5'b0001?: \y_next  = _e_5373;
            5'b00001: \y_next  = \y ;
            5'b?: \y_next  = 32'dx;
        endcase
    end
    assign _e_6785 = __n1 == _e_6786;
    assign _e_5393 = {1'd1, \in_isr };
    assign _e_5390 = {_e_5391, _e_5392, _e_5393};
    assign _e_5399 = {1'd0, 32'bX};
    assign _e_5396 = {\in_isr , \in_count , _e_5399};
    assign _e_5387 = \in_autopush  ? _e_5390 : _e_5396;
    assign _e_6787 = __n1 == _e_6788;
    assign _e_28844 = \dst  == _e_5404;
    assign _e_5409 = {1'd0, 32'bX};
    assign _e_5406 = {\out_data , \cnt , _e_5409};
    assign _e_5414 = {1'd0, 32'bX};
    assign _e_5411 = {\isr , \isr_count , _e_5414};
    assign _e_5401 = _e_28844 ? _e_5406 : _e_5411;
    assign _e_6789 = __n1 == _e_6790;
    assign _e_28848 = {\bit7 };
    assign _e_28847 = ~_e_28848;
    assign _e_5418 = _e_28847;
    assign _e_28856 = {_e_5418};
    assign _e_28857 = {\push_go };
    assign _e_28855 = _e_28856 & _e_28857;
    assign _e_5417 = _e_28855;
    assign _e_5426 = \i [0];
    assign _e_5429 = {1'd0, 32'bX};
    assign _e_5431 = {1'd1, \isr };
    assign _e_5425 = _e_5426 ? _e_5429 : _e_5431;
    assign _e_5422 = {_e_5423, _e_5424, _e_5425};
    assign _e_5437 = {1'd0, 32'bX};
    assign _e_5434 = {\isr , \isr_count , _e_5437};
    assign _e_5416 = _e_5417 ? _e_5422 : _e_5434;
    assign _e_6791 = __n1 == _e_6792;
    assign _e_28864 = \dst  == _e_5442;
    assign _e_5447 = {1'd0, 32'bX};
    assign _e_5444 = {\mov_val , _e_5446, _e_5447};
    assign _e_5452 = {1'd0, 32'bX};
    assign _e_5449 = {\isr , \isr_count , _e_5452};
    assign _e_5439 = _e_28864 ? _e_5444 : _e_5449;
    assign _e_5457 = {1'd0, 32'bX};
    assign _e_5454 = {\isr , \isr_count , _e_5457};
    always_comb begin
        priority casez ({_e_6785, _e_6787, _e_6789, _e_6791, _e_6793})
            5'b1????: \isr_upd  = _e_5387;
            5'b01???: \isr_upd  = _e_5401;
            5'b001??: \isr_upd  = _e_5416;
            5'b0001?: \isr_upd  = _e_5439;
            5'b00001: \isr_upd  = _e_5454;
            5'b?: \isr_upd  = 71'dx;
        endcase
    end
    assign _e_6794 = __n1 == _e_6795;
    assign _e_5462 = {\out_osr , \out_count , \out_refill };
    assign _e_6796 = __n1 == _e_6797;
    assign _e_28868 = {\bit7 };
    assign _e_28869 = {\pull_go };
    assign _e_28867 = _e_28868 & _e_28869;
    assign _e_5468 = _e_28867;
    assign _e_5473 = \i [1];
    assign _e_5476 = {\x , _e_5478, _e_5479};
    assign _e_5482 = \i [33:2];
    assign _e_5481 = {_e_5482, _e_5484, _e_5485};
    assign _e_5472 = _e_5473 ? _e_5476 : _e_5481;
    assign _e_5487 = {\osr , \osr_count , _e_5490};
    assign _e_5467 = _e_5468 ? _e_5472 : _e_5487;
    assign _e_6798 = __n1 == _e_6799;
    assign _e_5493 = \dst  == _e_5495;
    assign _e_5497 = {\mov_val , _e_5499, _e_5500};
    assign _e_5502 = {\osr , \osr_count , _e_5505};
    assign _e_5492 = _e_5493 ? _e_5497 : _e_5502;
    assign _e_5507 = {\osr , \osr_count , _e_5510};
    always_comb begin
        priority casez ({_e_6794, _e_6796, _e_6798, _e_6800})
            4'b1???: \osr_upd  = _e_5462;
            4'b01??: \osr_upd  = _e_5467;
            4'b001?: \osr_upd  = _e_5492;
            4'b0001: \osr_upd  = _e_5507;
            4'b?: \osr_upd  = 39'dx;
        endcase
    end
    assign _e_5517 = \cfg [77];
    assign _e_28880 = {\coded_set };
    assign _e_28881 = {_e_5517};
    assign _e_28879 = _e_28880 & _e_28881;
    assign _e_5515 = _e_28879;
    assign _e_28890 = {_e_5515};
    assign _e_28891 = {\extra_due };
    assign _e_28889 = _e_28890 & _e_28891;
    assign _e_5514 = _e_28889;
    assign _e_28900 = {\coded_out };
    assign _e_28901 = {_e_5514};
    assign _e_28899 = _e_28900 | _e_28901;
    assign \code_pins  = _e_28899;
    assign \code_line  = \extra_due  ? \extra_line  : \tx_line ;
    assign _e_28908 = __n1 == _e_5531;
    assign _e_28912 = {\code_pins };
    assign _e_28911 = ~_e_28912;
    assign _e_28910 = _e_28911;
    assign _e_28920 = {_e_28908};
    assign _e_28921 = {_e_28910};
    assign _e_28919 = _e_28920 & _e_28921;
    assign \is_set  = _e_28919;
    assign _e_5536 = \cfg [95:92];
    assign _e_5539 = \cfg [91:89];
    assign _e_5538 = {2'b0, _e_5539};
    (* src = "src/sm.spade:425,21" *)
    
    \ferisc::bits::group_mask  \group_mask_0 (.base_i(_e_5536), .count_i(_e_5538), .output__(\set_group ));
    assign _e_5543 = \cfg [104:101];
    assign _e_5545 = \cfg [100:96];
    (* src = "src/sm.spade:426,21" *)
    
    \ferisc::bits::group_mask  \group_mask_1 (.base_i(_e_5543), .count_i(_e_5545), .output__(\out_group ));
    assign \pin_group  = \is_set  ? \set_group  : \out_group ;
    assign _e_5556 = \code_line  ? _e_5559 : _e_5561;
    assign _e_5562 = \cfg [104:101];
    (* src = "src/sm.spade:430,21" *)
    
    \ferisc::bits::rotl16  \rotl16_0 (.v_i(_e_5556), .s_i(_e_5562), .output__(\code_vals ));
    assign _e_5566 = {11'b0, \lo5 };
    assign _e_5568 = \cfg [95:92];
    (* src = "src/sm.spade:431,20" *)
    
    \ferisc::bits::rotl16  \rotl16_1 (.v_i(_e_5566), .s_i(_e_5568), .output__(\set_vals ));
    assign _e_5572 = \mov_val [15:0];
    assign _e_5574 = \cfg [104:101];
    (* src = "src/sm.spade:432,20" *)
    
    \ferisc::bits::rotl16  \rotl16_2 (.v_i(_e_5572), .s_i(_e_5574), .output__(\mov_vals ));
    assign _e_5578 = \out_data [15:0];
    assign _e_5580 = \cfg [104:101];
    (* src = "src/sm.spade:433,20" *)
    
    \ferisc::bits::rotl16  \rotl16_3 (.v_i(_e_5578), .s_i(_e_5580), .output__(\out_vals ));
    assign _e_5592 = __n1 == _e_5594;
    assign _e_5591 = _e_5592 ? \mov_vals  : \out_vals ;
    assign _e_5587 = \is_set  ? \set_vals  : _e_5591;
    assign \pin_vals  = \code_pins  ? \code_vals  : _e_5587;
    assign _e_5601 = \cfg [88:85];
    assign _e_5603 = {2'b0, \side_bits };
    (* src = "src/sm.spade:444,22" *)
    
    \ferisc::bits::group_mask  \group_mask_2 (.base_i(_e_5601), .count_i(_e_5603), .output__(\side_group ));
    assign _e_5607 = {11'b0, \side_val };
    assign _e_5609 = \cfg [88:85];
    (* src = "src/sm.spade:445,21" *)
    
    \ferisc::bits::rotl16  \rotl16_4 (.v_i(_e_5607), .s_i(_e_5609), .output__(\side_vals ));
    assign _e_6801 = __n1 == _e_6802;
    assign _e_6803 = __n1 == _e_6804;
    assign _e_5617 = \dst  == _e_5619;
    assign _e_6805 = __n1 == _e_6806;
    always_comb begin
        priority casez ({_e_6801, _e_6803, _e_6805, _e_6807})
            4'b1???: \pin_dst_ok  = _e_5615;
            4'b01??: \pin_dst_ok  = _e_5617;
            4'b001?: \pin_dst_ok  = _e_5621;
            4'b0001: \pin_dst_ok  = _e_5623;
            4'b?: \pin_dst_ok  = 1'dx;
        endcase
    end
    assign _e_28934 = {\complete };
    assign _e_28935 = {\pin_dst_ok };
    assign _e_28933 = _e_28934 & _e_28935;
    assign _e_28932 = _e_28933;
    assign _e_28944 = {\slot };
    assign _e_28945 = {\slot_drives };
    assign _e_28943 = _e_28944 & _e_28945;
    assign _e_5629 = _e_28943;
    assign _e_28954 = {_e_28932};
    assign _e_28955 = {_e_5629};
    assign _e_28953 = _e_28954 | _e_28955;
    assign \pin_write  = _e_28953;
    assign _e_28964 = {\pin_write };
    assign _e_28963 = ~_e_28964;
    assign _e_28962 = _e_28963;
    assign _e_5637 = {_e_5638, _e_5639, _e_5640, _e_5641};
    assign _e_6808 = \dst  == _e_6809;
    assign _e_5646 = {\pin_group , \pin_vals , _e_5649, _e_5650};
    assign _e_6810 = \dst  == _e_6811;
    assign _e_5652 = {_e_5653, _e_5654, \pin_group , \pin_vals };
    assign _e_5658 = {_e_5659, _e_5660, _e_5661, _e_5662};
    always_comb begin
        priority casez ({_e_6808, _e_6810, _e_6812})
            3'b1??: _e_5643 = _e_5646;
            3'b01?: _e_5643 = _e_5652;
            3'b001: _e_5643 = _e_5658;
            3'b?: _e_5643 = 64'dx;
        endcase
    end
    assign \pin_upd  = _e_28962 ? _e_5637 : _e_5643;
    assign \instr_out_mask  = \pin_upd [63:48];
    assign \instr_out_val  = \pin_upd [47:32];
    assign \dir_mask  = \pin_upd [31:16];
    assign \dir_val  = \pin_upd [15:0];
    assign \side_mask  = \issue  ? \side_group  : _e_5675;
    assign lhs_n15 = \instr_out_mask ;
    assign rhs_n15 = \side_mask ;
    assign _e_28973 = lhs_n15 | rhs_n15;
    assign \out_mask  = _e_28973;
    assign bits_n5 = \side_mask ;
    assign _e_28980 = ~bits_n5;
    assign _e_28979 = _e_28980;
    assign lhs_n16 = \instr_out_val ;
    assign rhs_n16 = _e_28979;
    assign _e_28987 = lhs_n16 & rhs_n16;
    assign _e_28986 = _e_28987;
    assign lhs_n17 = \side_vals ;
    assign rhs_n17 = \side_mask ;
    assign _e_28995 = lhs_n17 & rhs_n17;
    assign _e_28994 = _e_28995;
    assign lhs_n18 = _e_28986;
    assign rhs_n18 = _e_28994;
    assign _e_29003 = lhs_n18 | rhs_n18;
    assign _e_29002 = _e_29003;
    assign lhs_n19 = _e_29002;
    assign rhs_n19 = \out_mask ;
    assign _e_29011 = lhs_n19 & rhs_n19;
    assign \out_val  = _e_29011;
    assign \irq_index  = \instr [2:0];
    assign _e_29016 = __n1 == _e_5701;
    assign _e_29020 = {\complete };
    assign _e_29021 = {_e_29016};
    assign _e_29019 = _e_29020 & _e_29021;
    assign _e_5697 = _e_29019;
    assign _e_29030 = {\bit6 };
    assign _e_29029 = ~_e_29030;
    assign _e_5702 = _e_29029;
    assign _e_29038 = {_e_5697};
    assign _e_29039 = {_e_5702};
    assign _e_29037 = _e_29038 & _e_29039;
    assign _e_29036 = _e_29037;
    (* src = "src/sm.spade:471,55" *)
    
    \ferisc::bits::onehot8  \onehot8_0 (.i_i(\irq_index ), .output__(_e_5705));
    assign \irq_set  = _e_29036 ? _e_5705 : _e_5708;
    assign _e_5714 = __n1 == _e_5716;
    assign _e_29050 = {\complete };
    assign _e_29051 = {_e_5714};
    assign _e_29049 = _e_29050 & _e_29051;
    assign _e_5712 = _e_29049;
    assign _e_29060 = {_e_5712};
    assign _e_29061 = {\bit6 };
    assign _e_29059 = _e_29060 & _e_29061;
    assign _e_5711 = _e_29059;
    (* src = "src/sm.spade:473,9" *)
    
    \ferisc::bits::onehot8  \onehot8_1 (.i_i(\irq_index ), .output__(_e_5719));
    assign _e_5727 = __n1 == _e_5729;
    assign _e_29072 = {\complete };
    assign _e_29073 = {_e_5727};
    assign _e_29071 = _e_29072 & _e_29073;
    assign _e_5725 = _e_29071;
    assign _e_29080 = __n2 == _e_5732;
    assign _e_29084 = {_e_5725};
    assign _e_29085 = {_e_29080};
    assign _e_29083 = _e_29084 & _e_29085;
    assign _e_5724 = _e_29083;
    assign _e_29094 = {_e_5724};
    assign _e_29095 = {\bit7 };
    assign _e_29093 = _e_29094 & _e_29095;
    assign _e_5723 = _e_29093;
    assign _e_29104 = {\wait_expired };
    assign _e_29103 = ~_e_29104;
    assign _e_5734 = _e_29103;
    assign _e_29112 = {_e_5723};
    assign _e_29113 = {_e_5734};
    assign _e_29111 = _e_29112 & _e_29113;
    assign _e_29110 = _e_29111;
    (* src = "src/sm.spade:475,9" *)
    
    \ferisc::bits::onehot8  \onehot8_2 (.i_i(\wait_index3 ), .output__(_e_5737));
    assign _e_29120 = __n1 == _e_5747;
    assign _e_29124 = {\complete };
    assign _e_29125 = {_e_29120};
    assign _e_29123 = _e_29124 & _e_29125;
    assign _e_29122 = _e_29123;
    assign _e_5748 = \dst  == _e_5750;
    assign _e_29136 = {_e_29122};
    assign _e_29137 = {_e_5748};
    assign _e_29135 = _e_29136 & _e_29137;
    assign _e_29134 = _e_29135;
    assign _e_5751 = \cfg [122];
    assign _e_29146 = {_e_29134};
    assign _e_29147 = {_e_5751};
    assign _e_29145 = _e_29146 & _e_29147;
    assign _e_29144 = _e_29145;
    assign _e_29156 = {_e_29144};
    assign _e_29157 = {\jmp_taken };
    assign _e_29155 = _e_29156 & _e_29157;
    assign _e_29154 = _e_29155;
    (* src = "src/sm.spade:477,9" *)
    
    \ferisc::bits::onehot8  \onehot8_3 (.i_i(\jmp_flag ), .output__(_e_5755));
    assign _e_5739 = _e_29154 ? _e_5755 : _e_5758;
    assign _e_5721 = _e_29110 ? _e_5737 : _e_5739;
    assign \irq_clr  = _e_5711 ? _e_5719 : _e_5721;
    assign \isr_n  = \isr_upd [70:39];
    assign \isr_count_n  = \isr_upd [38:33];
    assign \rx_word  = \isr_upd [32:0];
    assign \osr_n  = \osr_upd [38:7];
    assign \osr_count_n  = \osr_upd [6:1];
    assign \popped  = \osr_upd [0];
    assign _e_5771 = \i [92];
    assign _e_5775 = \complete  ? \pc_next  : \pc ;
    assign \fetch_addr  = _e_5771 ? _e_5774 : _e_5775;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pc  <= _e_5785;
        end
        else begin
            \pc  <= \fetch_addr ;
        end
    end
    assign _e_5792 = __n1 == _e_5794;
    assign _e_29168 = {\issue };
    assign _e_29169 = {_e_5792};
    assign _e_29167 = _e_29168 & _e_29169;
    assign _e_29166 = _e_29167;
    assign _e_5795 = \cfg [121];
    assign _e_29178 = {_e_29166};
    assign _e_29179 = {_e_5795};
    assign _e_29177 = _e_29178 & _e_29179;
    assign _e_29176 = _e_29177;
    assign _e_29188 = {\wait_ok };
    assign _e_29187 = ~_e_29188;
    assign _e_5797 = _e_29187;
    assign _e_29196 = {_e_29176};
    assign _e_29197 = {_e_5797};
    assign _e_29195 = _e_29196 & _e_29197;
    assign _e_29194 = _e_29195;
    assign _e_29206 = {\x_zero };
    assign _e_29205 = ~_e_29206;
    assign _e_29204 = _e_29205;
    assign _e_29214 = {_e_29194};
    assign _e_29215 = {_e_29204};
    assign _e_29213 = _e_29214 & _e_29215;
    assign \wait_count  = _e_29213;
    assign _e_5807 = \i [92];
    assign _e_5815 = \wait_count  ? \x_dec  : \x ;
    assign _e_5811 = \complete  ? \x_next  : _e_5815;
    assign _e_5806 = _e_5807 ? _e_5810 : _e_5811;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \x  <= _e_5805;
        end
        else begin
            \x  <= _e_5806;
        end
    end
    assign _e_5826 = \i [92];
    assign _e_5830 = \complete  ? \y_next  : \y ;
    assign _e_5825 = _e_5826 ? _e_5829 : _e_5830;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \y  <= _e_5824;
        end
        else begin
            \y  <= _e_5825;
        end
    end
    assign _e_5841 = \i [92];
    assign _e_5845 = \complete  ? \isr_n  : \isr ;
    assign _e_5840 = _e_5841 ? _e_5844 : _e_5845;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr  <= _e_5839;
        end
        else begin
            \isr  <= _e_5840;
        end
    end
    assign _e_5856 = \i [92];
    assign _e_5860 = \complete  ? \isr_count_n  : \isr_count ;
    assign _e_5855 = _e_5856 ? _e_5859 : _e_5860;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \isr_count  <= _e_5854;
        end
        else begin
            \isr_count  <= _e_5855;
        end
    end
    assign _e_5871 = \i [92];
    assign _e_5875 = \complete  ? \osr_n  : \osr ;
    assign _e_5870 = _e_5871 ? _e_5874 : _e_5875;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr  <= _e_5869;
        end
        else begin
            \osr  <= _e_5870;
        end
    end
    assign _e_5886 = \i [92];
    assign _e_5890 = \complete  ? \osr_count_n  : \osr_count ;
    assign _e_5885 = _e_5886 ? _e_5889 : _e_5890;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \osr_count  <= _e_5884;
        end
        else begin
            \osr_count  <= _e_5885;
        end
    end
    assign _e_5901 = \i [92];
    assign _e_29224 = {\step };
    assign _e_29225 = {\in_delay };
    assign _e_29223 = _e_29224 & _e_29225;
    assign _e_29222 = _e_29223;
    (* src = "src/sm.spade:506,13" *)
    
    \core::ops::impl#81::wrapping_sub[2258]  \wrapping_sub_7 (.self_i(\delay ), .rhs_i(_e_5912), .output__(_e_5910));
    assign _e_5913 = \complete  ? \delay_val  : \delay ;
    assign _e_5905 = _e_29222 ? _e_5910 : _e_5913;
    assign _e_5900 = _e_5901 ? _e_5904 : _e_5905;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \delay  <= _e_5899;
        end
        else begin
            \delay  <= _e_5900;
        end
    end
    assign _e_29234 = {\coded_out };
    assign _e_29235 = {\coded_in };
    assign _e_29233 = _e_29234 | _e_29235;
    assign _e_5921 = _e_29233;
    assign _e_29244 = {\complete };
    assign _e_29245 = {_e_5921};
    assign _e_29243 = _e_29244 & _e_29245;
    assign \code_done  = _e_29243;
    assign _e_29254 = {\complete };
    assign _e_29255 = {\coded_set };
    assign _e_29253 = _e_29254 & _e_29255;
    assign \set_done  = _e_29253;
    assign \code_bit  = \coded_out  ? \tx_bit  : \rx_bit ;
    assign \code_level  = \coded_out  ? \tx_line  : \sample ;
    assign _e_5944 = \run  + _e_5946;
    assign \run_inc  = _e_5944[2:0];
    assign _e_5949 = \cfg [74];
    assign _e_5952 = \code_bit  ? \run_inc  : _e_5957;
    assign _e_5960 = \code_level  == \level ;
    assign _e_5959 = _e_5960 ? \run_inc  : _e_5966;
    assign \run_data  = _e_5949 ? _e_5952 : _e_5959;
    assign _e_5969 = \cfg [117];
    (* src = "src/sm.spade:524,53" *)
    
    \ferisc::bits::reverse32  \reverse32_2 (.v_i(\mov_val ), .output__(_e_5972));
    assign \crc_load_raw  = _e_5969 ? _e_5972 : \mov_val ;
    assign _e_5979 = \cfg [31:0];
    assign lhs_n20 = \crc_load_raw ;
    assign rhs_n20 = _e_5979;
    assign _e_29267 = lhs_n20 & rhs_n20;
    assign \crc_load  = _e_29267;
    assign _e_5987 = \i [92];
    assign _e_5995 = __n1 == _e_5997;
    assign _e_29276 = {\complete };
    assign _e_29277 = {_e_5995};
    assign _e_29275 = _e_29276 & _e_29277;
    assign _e_29274 = _e_29275;
    assign _e_29284 = \dst  == _e_6000;
    assign _e_29288 = {_e_29274};
    assign _e_29289 = {_e_29284};
    assign _e_29287 = _e_29288 & _e_29289;
    assign _e_29286 = _e_29287;
    assign _e_6008 = \cfg [63:32];
    (* src = "src/sm.spade:532,13" *)
    
    \ferisc::sm::crc_step  \crc_step_0 (.crc_i(\crc ), .poly_i(_e_6008), .d_i(\code_bit ), .output__(_e_6006));
    assign _e_6003 = \code_done  ? _e_6006 : \crc ;
    assign _e_5991 = _e_29286 ? \crc_load  : _e_6003;
    assign _e_5986 = _e_5987 ? _e_5990 : _e_5991;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \crc  <= _e_5985;
        end
        else begin
            \crc  <= _e_5986;
        end
    end
    assign _e_6019 = \i [92];
    assign _e_29298 = {_e_6019};
    assign _e_29299 = {\set_done };
    assign _e_29297 = _e_29298 | _e_29299;
    assign _e_6018 = _e_29297;
    assign _e_6028 = \cfg [74];
    assign _e_6027 = _e_6028 ? _e_6031 : _e_6033;
    assign _e_6034 = \code_done  ? \run_data  : \run ;
    assign _e_6024 = \slot  ? _e_6027 : _e_6034;
    assign _e_6017 = _e_6018 ? _e_6023 : _e_6024;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \run  <= _e_6016;
        end
        else begin
            \run  <= _e_6017;
        end
    end
    assign _e_6045 = \i [92];
    assign _e_6052 = \coded_in  ? \sample  : \extra_line ;
    assign lhs_n21 = \lo5 ;
    assign rhs_n21 = _e_6064;
    assign _e_29309 = lhs_n21 & rhs_n21;
    assign _e_29308 = _e_29309;
    assign _e_6061 = _e_29308 == _e_6065;
    assign _e_29318 = {\manch };
    assign _e_29319 = {\coded_out };
    assign _e_29317 = _e_29318 & _e_29319;
    assign _e_29316 = _e_29317;
    assign _e_6069 = _e_29316 ? \tx_bit  : \code_level ;
    assign _e_6066 = \code_done  ? _e_6069 : \level ;
    assign _e_6058 = \set_done  ? _e_6061 : _e_6066;
    assign _e_6049 = \slot  ? _e_6052 : _e_6058;
    assign _e_6044 = _e_6045 ? _e_6048 : _e_6049;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \level  <= _e_6043;
        end
        else begin
            \level  <= _e_6044;
        end
    end
    assign _e_6085 = \i [92];
    assign _e_29328 = {_e_6085};
    assign _e_29329 = {\set_done };
    assign _e_29327 = _e_29328 | _e_29329;
    assign _e_6084 = _e_29327;
    assign _e_29338 = {\slot };
    assign _e_29339 = {\manch };
    assign _e_29337 = _e_29338 & _e_29339;
    assign _e_6091 = _e_29337;
    assign _e_29348 = {\half };
    assign _e_29347 = ~_e_29348;
    assign _e_29346 = _e_29347;
    assign _e_29356 = {\code_done };
    assign _e_29357 = {\manch };
    assign _e_29355 = _e_29356 & _e_29357;
    assign _e_6098 = _e_29355;
    assign _e_6097 = _e_6098 ? \coded_out  : \half ;
    assign _e_6090 = _e_6091 ? _e_29346 : _e_6097;
    assign _e_6083 = _e_6084 ? _e_6089 : _e_6090;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \half  <= _e_6082;
        end
        else begin
            \half  <= _e_6083;
        end
    end
    assign _e_6110 = \i [92];
    assign _e_6114 = \step  ? \sample  : \last ;
    assign _e_6109 = _e_6110 ? _e_6113 : _e_6114;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \last  <= _e_6108;
        end
        else begin
            \last  <= _e_6109;
        end
    end
    assign _e_6122 = \cfg [68:64];
    assign _e_6121 = _e_6122 == _e_6124;
    assign _e_6130 = \cfg [68:64];
    (* src = "src/sm.spade:580,71" *)
    
    \core::ops::impl#81::wrapping_sub[2258]  \wrapping_sub_8 (.self_i(_e_6130), .rhs_i(_e_6132), .output__(_e_6129));
    assign _e_6128 = _e_6129 >> _e_6133;
    assign \half_period  = _e_6121 ? _e_6126 : _e_6128;
    assign _e_6139 = \cfg [68:64];
    assign _e_6138 = _e_6139 != _e_6141;
    assign _e_29370 = {\edge };
    assign _e_29371 = {_e_6138};
    assign _e_29369 = _e_29370 & _e_29371;
    assign _e_6136 = _e_29369;
    assign _e_6145 = \cfg [68:64];
    assign _e_6144 = _e_6145 + _e_6147;
    assign _e_6143 = _e_6144[4:0];
    assign _e_6149 = \cfg [68:64];
    assign \period_nudged  = _e_6136 ? _e_6143 : _e_6149;
    assign _e_6157 = \i [92];
    assign _e_29380 = {\complete };
    assign _e_29381 = {\coded };
    assign _e_29379 = _e_29380 & _e_29381;
    assign _e_29378 = _e_29379;
    assign _e_29390 = {\slot };
    assign _e_29391 = {_e_29378};
    assign _e_29389 = _e_29390 | _e_29391;
    assign _e_29388 = _e_29389;
    assign _e_29400 = {\step };
    assign _e_29401 = {\pace_wait };
    assign _e_29399 = _e_29400 & _e_29401;
    assign _e_29398 = _e_29399;
    (* src = "src/sm.spade:590,13" *)
    
    \core::ops::impl#81::wrapping_sub[2258]  \wrapping_sub_9 (.self_i(\pace ), .rhs_i(_e_6180), .output__(_e_6178));
    assign _e_6173 = _e_29398 ? _e_6178 : \pace ;
    assign _e_6169 = \edge  ? \half_period  : _e_6173;
    assign _e_6161 = _e_29388 ? \period_nudged  : _e_6169;
    assign _e_6156 = _e_6157 ? _e_6160 : _e_6161;
    always @(posedge \clk ) begin
        if (\rst ) begin
            \pace  <= _e_6155;
        end
        else begin
            \pace  <= _e_6156;
        end
    end
    assign _e_29410 = {\complete };
    assign _e_29411 = {\popped };
    assign _e_29409 = _e_29410 & _e_29411;
    assign _e_6191 = _e_29409;
    assign _e_6199 = {1'd0, 32'bX};
    assign _e_6194 = \complete  ? \rx_word  : _e_6199;
    assign _e_29421 = \i [74:58];
    assign __n5 = _e_29421[15:0];
    assign _e_29423 = _e_29421[16] == 1'd1;
    assign _e_29425 = _e_29423 && _e_29424;
    assign _e_29426 = _e_29421[16] == 1'd0;
    always_comb begin
        priority casez ({_e_29425, _e_29426})
            2'b1?: _e_6204 = _e_29420;
            2'b01: _e_6204 = _e_29422;
            2'b?: _e_6204 = 1'dx;
        endcase
    end
    assign _e_29434 = {\complete };
    assign _e_29435 = {_e_6204};
    assign _e_29433 = _e_29434 & _e_29435;
    assign _e_6202 = _e_29433;
    assign _e_6212 = __n1 == _e_6214;
    assign _e_29446 = {_e_6212};
    assign _e_29447 = {\in_stall };
    assign _e_29445 = _e_29446 & _e_29447;
    assign _e_29444 = _e_29445;
    assign _e_6219 = __n1 == _e_6221;
    assign _e_29458 = {\bit7 };
    assign _e_29457 = ~_e_29458;
    assign _e_29456 = _e_29457;
    assign _e_29466 = {_e_6219};
    assign _e_29467 = {_e_29456};
    assign _e_29465 = _e_29466 & _e_29467;
    assign _e_6218 = _e_29465;
    assign _e_29476 = {_e_6218};
    assign _e_29477 = {\push_go };
    assign _e_29475 = _e_29476 & _e_29477;
    assign _e_29474 = _e_29475;
    assign _e_6225 = \i [0];
    assign _e_29486 = {_e_29474};
    assign _e_29487 = {_e_6225};
    assign _e_29485 = _e_29486 & _e_29487;
    assign _e_6216 = _e_29485;
    assign _e_29496 = {_e_29444};
    assign _e_29497 = {_e_6216};
    assign _e_29495 = _e_29496 | _e_29497;
    assign _e_29494 = _e_29495;
    assign _e_29506 = {\issue };
    assign _e_29507 = {_e_29494};
    assign _e_29505 = _e_29506 & _e_29507;
    assign _e_6208 = _e_29505;
    assign _e_6231 = __n1 == _e_6233;
    assign _e_29518 = {_e_6231};
    assign _e_29519 = {\out_stall };
    assign _e_29517 = _e_29518 & _e_29519;
    assign _e_6230 = _e_29517;
    assign _e_6239 = __n1 == _e_6241;
    assign _e_29530 = {_e_6239};
    assign _e_29531 = {\bit7 };
    assign _e_29529 = _e_29530 & _e_29531;
    assign _e_6238 = _e_29529;
    assign _e_29540 = {_e_6238};
    assign _e_29541 = {\pull_go };
    assign _e_29539 = _e_29540 & _e_29541;
    assign _e_6237 = _e_29539;
    assign _e_29550 = {_e_6237};
    assign _e_29551 = {\bit5 };
    assign _e_29549 = _e_29550 & _e_29551;
    assign _e_6236 = _e_29549;
    assign _e_6245 = \i [1];
    assign _e_29560 = {_e_6236};
    assign _e_29561 = {_e_6245};
    assign _e_29559 = _e_29560 & _e_29561;
    assign _e_29558 = _e_29559;
    assign _e_29570 = {_e_6230};
    assign _e_29571 = {_e_29558};
    assign _e_29569 = _e_29570 | _e_29571;
    assign _e_29568 = _e_29569;
    assign _e_29580 = {\issue };
    assign _e_29581 = {_e_29568};
    assign _e_29579 = _e_29580 & _e_29581;
    assign _e_6227 = _e_29579;
    assign _e_6183 = {\late , \pc , \fetch_addr , \out_mask , \out_val , \dir_mask , \dir_val , _e_6191, _e_6194, \irq_set , \irq_clr , _e_6202, \stuff_err , _e_6208, _e_6227};
    assign __n6 = __n1;
    assign __n7 = __n1;
    assign __n8 = __n1;
    assign __n9 = __n1;
    assign __n10 = __n1;
    assign \op  = __n1;
    assign __n11 = \dst ;
    assign __n12 = \dst ;
    assign \hi3  = \dst ;
    assign __n13 = \dst ;
    assign \is_pull  = \bit7 ;
    assign \wait_src  = __n2;
    assign __n14 = \mov_src_sel ;
    assign \mov_op  = __n3;
    assign output__ = _e_6183;
endmodule


module \std::array::impl#0::concat[2306]  (
        input self_i,
        input other_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2306] )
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


module \std::array::impl#0::concat[2298]  (
        input[1:0] self_i,
        input[1:0] other_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2298] )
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


module \std::array::impl#0::concat[2288]  (
        input[3:0] self_i,
        input[3:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2288] )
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


module \std::array::impl#0::concat[2272]  (
        input[7:0] self_i,
        input[7:0] other_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2272] )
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


module \std::array::impl#0::concat[2269]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::concat[2269] )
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


module \std::array::impl#0::split_at[2304]  (
        input[1:0] self_i,
        output[1:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2304] )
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


module \std::array::impl#0::split_at[2318]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2318] )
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


module \std::array::impl#0::split_at[2324]  (
        input[9:0] self_i,
        output[9:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2324] )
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


module \std::array::impl#0::split_at[2296]  (
        input[3:0] self_i,
        output[3:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2296] )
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


module \std::array::impl#0::split_at[2309]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2309] )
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


module \std::array::impl#0::split_at[2316]  (
        input[19:0] self_i,
        output[19:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2316] )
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


module \std::array::impl#0::split_at[2286]  (
        input[7:0] self_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2286] )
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


module \std::array::impl#0::split_at[2294]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2294] )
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


module \std::array::impl#0::split_at[2307]  (
        input[39:0] self_i,
        output[39:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2307] )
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


module \std::array::impl#0::split_at[2270]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2270] )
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


module \std::array::impl#0::split_at[2280]  (
        input[63:0] self_i,
        output[63:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2280] )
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


module \std::array::impl#0::split_at[2292]  (
        input[79:0] self_i,
        output[79:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2292] )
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


module \std::array::impl#0::split_at[2268]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2268] )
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


module \std::array::impl#0::split_at[2278]  (
        input[159:0] self_i,
        output[159:0] output__
    );
    `COCOTB_CODE( std::array::impl#0::split_at[2278] )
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


module \std::conv::impl#9::as_uint[2214]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2214] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_860;
    assign _e_860 = \self ;
    assign output__ = _e_860;
endmodule


module \std::conv::impl#9::as_uint[2207]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#9::as_uint[2207] )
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


module \std::conv::impl#14::as_bits[2217]  (
        input[15:0] self_i,
        output[15:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2217] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] _e_915;
    assign _e_915 = \self ;
    assign output__ = _e_915;
endmodule


module \std::conv::impl#14::as_bits[2215]  (
        input[31:0] self_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::conv::impl#14::as_bits[2215] )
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


module \std::num::impl#32::concat[2196]  (
        input[2:0] self_i,
        input[3:0] other_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2196] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[3:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[6:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2231]  (
        input[2:0] self_i,
        input[4:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2231] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[4:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2197]  (
        input self_i,
        input[6:0] other_i,
        output[7:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2197] )
    logic \self ;
    assign \self  = self_i;
    logic[6:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[7:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2193]  (
        input[4:0] self_i,
        input[7:0] other_i,
        output[12:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2193] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[7:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[12:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::num::impl#32::concat[2209]  (
        input[15:0] self_i,
        input[15:0] other_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::num::impl#32::concat[2209] )
    logic[15:0] \self ;
    assign \self  = self_i;
    logic[15:0] \other ;
    assign \other  = other_i;
    (* src = "<compiler dir>/stdlib/num.spade:182,9" *)
    logic[31:0] _e_1375;
    assign _e_1375 = {\self , \other };
    assign output__ = _e_1375;
endmodule


module \std::option::impl#40::unwrap_or[2232]  (
        input[7:0] self_i,
        input[6:0] default_i,
        output[6:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2232] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[6:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[6:0] \val ;
    logic _e_6854;
    localparam[0:0] _e_6855 = 1;
    logic _e_6856;
    logic _e_6858;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[6:0] _e_1567;
    assign \val  = \self [6:0];
    assign _e_6854 = \self [7] == 1'd1;
    assign _e_6856 = _e_6854 && _e_6855;
    assign _e_6858 = \self [7] == 1'd0;
    always_comb begin
        priority casez ({_e_6856, _e_6858})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 7'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#40::unwrap_or[2275]  (
        input[32:0] self_i,
        input[31:0] default_i,
        output[31:0] output__
    );
    `COCOTB_CODE( std::option::impl#40::unwrap_or[2275] )
    logic[32:0] \self ;
    assign \self  = self_i;
    logic[31:0] \default ;
    assign \default  = default_i;
    (* src = "<compiler dir>/stdlib/option.spade:104,13" *)
    logic[31:0] \val ;
    logic _e_6892;
    localparam[0:0] _e_6893 = 1;
    logic _e_6894;
    logic _e_6896;
    (* src = "<compiler dir>/stdlib/option.spade:103,9" *)
    logic[31:0] _e_1567;
    assign \val  = \self [31:0];
    assign _e_6892 = \self [32] == 1'd1;
    assign _e_6894 = _e_6892 && _e_6893;
    assign _e_6896 = \self [32] == 1'd0;
    always_comb begin
        priority casez ({_e_6894, _e_6896})
            2'b1?: _e_1567 = \val ;
            2'b01: _e_1567 = \default ;
            2'b?: _e_1567 = 32'dx;
        endcase
    end
    assign output__ = _e_1567;
endmodule


module \std::option::impl#42::eq[2230]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output output__
    );
    `COCOTB_CODE( std::option::impl#42::eq[2230] )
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
    logic _e_6823;
    localparam[0:0] _e_6824 = 1;
    logic _e_6825;
    logic _e_6827;
    localparam[0:0] _e_6828 = 1;
    logic _e_6829;
    logic _e_6830;
    (* src = "<compiler dir>/core/ops.spade:53,9" *)
    logic _e_1726;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1730;
    (* src = "<compiler dir>/stdlib/option.spade:261,14" *)
    logic[6:0] \_ ;
    (* src = "<compiler dir>/stdlib/option.spade:261,13" *)
    logic[7:0] _e_1731;
    logic _e_6833;
    localparam[0:0] _e_6834 = 1;
    logic _e_6835;
    logic _e_6837;
    logic _e_6838;
    localparam[0:0] _e_1733 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1734;
    (* src = "<compiler dir>/stdlib/option.spade:262,13" *)
    logic[7:0] _e_1736;
    (* src = "<compiler dir>/stdlib/option.spade:262,20" *)
    logic[6:0] __n1;
    logic _e_6841;
    logic _e_6843;
    localparam[0:0] _e_6844 = 1;
    logic _e_6845;
    logic _e_6846;
    localparam[0:0] _e_1738 = 0;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1739;
    (* src = "<compiler dir>/stdlib/option.spade:263,13" *)
    logic[7:0] _e_1740;
    logic _e_6849;
    logic _e_6851;
    logic _e_6852;
    localparam[0:0] _e_1742 = 1;
    (* src = "<compiler dir>/stdlib/option.spade:259,9" *)
    logic _e_1717;
    assign _e_1737 = {\self , \rhs };
    assign _e_1722 = _e_1737[15:8];
    assign \lhs  = _e_1722[6:0];
    assign _e_1724 = _e_1737[7:0];
    assign rhs_n1 = _e_1724[6:0];
    assign _e_6823 = _e_1722[7] == 1'd1;
    assign _e_6825 = _e_6823 && _e_6824;
    assign _e_6827 = _e_1724[7] == 1'd1;
    assign _e_6829 = _e_6827 && _e_6828;
    assign _e_6830 = _e_6825 && _e_6829;
    assign _e_1726 = \lhs  == rhs_n1;
    assign _e_1730 = _e_1737[15:8];
    assign \_  = _e_1730[6:0];
    assign _e_1731 = _e_1737[7:0];
    assign _e_6833 = _e_1730[7] == 1'd1;
    assign _e_6835 = _e_6833 && _e_6834;
    assign _e_6837 = _e_1731[7] == 1'd0;
    assign _e_6838 = _e_6835 && _e_6837;
    assign _e_1734 = _e_1737[15:8];
    assign _e_1736 = _e_1737[7:0];
    assign __n1 = _e_1736[6:0];
    assign _e_6841 = _e_1734[7] == 1'd0;
    assign _e_6843 = _e_1736[7] == 1'd1;
    assign _e_6845 = _e_6843 && _e_6844;
    assign _e_6846 = _e_6841 && _e_6845;
    assign _e_1739 = _e_1737[15:8];
    assign _e_1740 = _e_1737[7:0];
    assign _e_6849 = _e_1739[7] == 1'd0;
    assign _e_6851 = _e_1740[7] == 1'd0;
    assign _e_6852 = _e_6849 && _e_6851;
    always_comb begin
        priority casez ({_e_6830, _e_6838, _e_6846, _e_6852})
            4'b1???: _e_1717 = _e_1726;
            4'b01??: _e_1717 = _e_1733;
            4'b001?: _e_1717 = _e_1738;
            4'b0001: _e_1717 = _e_1742;
            4'b?: _e_1717 = 1'dx;
        endcase
    end
    assign output__ = _e_1717;
endmodule


module \ferisc::bits::impl#44::call[2330]  (
        input[4:0] self_i,
        input[4:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#44::call[2330] )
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
    logic _e_29590;
    (* src = "<compiler dir>/core/ops.spade:454,9" *)
    logic _e_29592;
    (* src = "<compiler dir>/core/ops.spade:341,28" *)
    logic _e_29596;
    (* src = "<compiler dir>/core/ops.spade:341,36" *)
    logic _e_29597;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29595;
    (* src = "<compiler dir>/core/ops.spade:341,9" *)
    logic _e_29594;
    assign \i  = \args [4:0];
    assign \field  = \self [4:0];
    assign _e_29590 = \field  == _e_2166;
    assign _e_29592 = \i  < \field ;
    assign _e_29596 = {_e_29590};
    assign _e_29597 = {_e_29592};
    assign _e_29595 = _e_29596 | _e_29597;
    assign _e_29594 = _e_29595;
    assign output__ = _e_29594;
endmodule


module \ferisc::bits::impl#45::call[2326]  (
        input[8:0] self_i,
        input[3:0] args_i,
        output output__
    );
    `COCOTB_CODE( ferisc::bits::impl#45::call[2326] )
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
    logic _e_29604;
    assign \i  = \args [3:0];
    assign \base  = \self [8:5];
    assign \count  = \self [4:0];
    (* src = "src/bits.spade:73,34" *)
    
    \core::ops::impl#81::wrapping_sub[2273]  \wrapping_sub_0 (.self_i(\i ), .rhs_i(\base ), .output__(_e_2392));
    assign _e_2391 = {1'b0, _e_2392};
    assign _e_29604 = _e_2391 < \count ;
    assign output__ = _e_29604;
endmodule


module \core::ops::impl#79::wrapping_add[2274]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2274] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[4:0] _e_6387;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[3:0] _e_6392;
    logic[3:0] _e_6391;
    assign _e_6387 = \self  + \rhs ;
    assign \bits  = _e_6387;
    assign _e_6392 = \bits [3-:4];
    assign _e_6391 = _e_6392;
    assign output__ = _e_6391;
endmodule


module \core::ops::impl#79::wrapping_add[2204]  (
        input[6:0] self_i,
        input[6:0] rhs_i,
        output[6:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2204] )
    logic[6:0] \self ;
    assign \self  = self_i;
    logic[6:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[7:0] _e_6387;
    logic[7:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[6:0] _e_6392;
    logic[6:0] _e_6391;
    assign _e_6387 = \self  + \rhs ;
    assign \bits  = _e_6387;
    assign _e_6392 = \bits [6-:7];
    assign _e_6391 = _e_6392;
    assign output__ = _e_6391;
endmodule


module \core::ops::impl#79::wrapping_add[2259]  (
        input[7:0] self_i,
        input[7:0] rhs_i,
        output[7:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2259] )
    logic[7:0] \self ;
    assign \self  = self_i;
    logic[7:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[8:0] _e_6387;
    logic[8:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[7:0] _e_6392;
    logic[7:0] _e_6391;
    assign _e_6387 = \self  + \rhs ;
    assign \bits  = _e_6387;
    assign _e_6392 = \bits [7-:8];
    assign _e_6391 = _e_6392;
    assign output__ = _e_6391;
endmodule


module \core::ops::impl#79::wrapping_add[2234]  (
        input[31:0] self_i,
        input[31:0] rhs_i,
        output[31:0] output__
    );
    `COCOTB_CODE( core::ops::impl#79::wrapping_add[2234] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:166,62" *)
    logic[32:0] _e_6387;
    logic[32:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:167,34" *)
    logic[31:0] _e_6392;
    logic[31:0] _e_6391;
    assign _e_6387 = \self  + \rhs ;
    assign \bits  = _e_6387;
    assign _e_6392 = \bits [31-:32];
    assign _e_6391 = _e_6392;
    assign output__ = _e_6391;
endmodule


module \core::ops::impl#81::wrapping_sub[2251]  (
        input[2:0] self_i,
        input[2:0] rhs_i,
        output[2:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2251] )
    logic[2:0] \self ;
    assign \self  = self_i;
    logic[2:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[3:0] _e_6409;
    logic[3:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[2:0] _e_6414;
    logic[2:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [2-:3];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule


module \core::ops::impl#81::wrapping_sub[2273]  (
        input[3:0] self_i,
        input[3:0] rhs_i,
        output[3:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2273] )
    logic[3:0] \self ;
    assign \self  = self_i;
    logic[3:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[4:0] _e_6409;
    logic[4:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[3:0] _e_6414;
    logic[3:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [3-:4];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule


module \core::ops::impl#81::wrapping_sub[2258]  (
        input[4:0] self_i,
        input[4:0] rhs_i,
        output[4:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2258] )
    logic[4:0] \self ;
    assign \self  = self_i;
    logic[4:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[5:0] _e_6409;
    logic[5:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[4:0] _e_6414;
    logic[4:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [4-:5];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule


module \core::ops::impl#81::wrapping_sub[2257]  (
        input[5:0] self_i,
        input[5:0] rhs_i,
        output[5:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2257] )
    logic[5:0] \self ;
    assign \self  = self_i;
    logic[5:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[6:0] _e_6409;
    logic[6:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[5:0] _e_6414;
    logic[5:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [5-:6];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule


module \core::ops::impl#81::wrapping_sub[2248]  (
        input[16:0] self_i,
        input[16:0] rhs_i,
        output[16:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2248] )
    logic[16:0] \self ;
    assign \self  = self_i;
    logic[16:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[17:0] _e_6409;
    logic[17:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[16:0] _e_6414;
    logic[16:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [16-:17];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule


module \core::ops::impl#81::wrapping_sub[2255]  (
        input[31:0] self_i,
        input[31:0] rhs_i,
        output[31:0] output__
    );
    `COCOTB_CODE( core::ops::impl#81::wrapping_sub[2255] )
    logic[31:0] \self ;
    assign \self  = self_i;
    logic[31:0] \rhs ;
    assign \rhs  = rhs_i;
    (* src = "<compiler dir>/core/ops.spade:188,62" *)
    logic[32:0] _e_6409;
    logic[32:0] \bits ;
    (* src = "<compiler dir>/core/ops.spade:189,34" *)
    logic[31:0] _e_6414;
    logic[31:0] _e_6413;
    assign _e_6409 = \self  - \rhs ;
    assign \bits  = _e_6409;
    assign _e_6414 = \bits [31-:32];
    assign _e_6413 = _e_6414;
    assign output__ = _e_6413;
endmodule

`default_nettype none