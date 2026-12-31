// Formal check of what each state machine sees (the slot in chip/src/core/sm_slot.spade):
// its configuration, decoded from its registers, and its inputs, against
// the register tables of docs/host-interface.md.
//
// The state machines, FIFOs, host port and program memories are cut out
// (their outputs are free), so this holds whatever they do. For each of the
// four state machines, at every step:
//   - every field of its configuration is the bits the tables give
//     (CLKDIV, EXECCTRL, SHIFTCTRL, PINCTRL, CODECTRL, CRCPOLY), thresholds
//     of 0 meaning 32, and the CRC register spans from the lowest set bit of
//     CRCPOLY up to bit 31;
//   - its inputs are its own enable and restart, its own program memory and
//     its hold, its own pending EXEC instruction, the synchronised pads, the
//     IRQ flags, and the head and flags of its own FIFOs.
`default_nettype none
module slot_formal (
    input wire clk,
    input wire [15:0] in_vec,
    input wire sck,
    input wire csn,
    input wire [3:0] din
);
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;
    wire [36:0] pads;
    (* keep *) \ferisc::core::ferisc_core dut (.clk_i(clk), .rst_i(init), .in_vec_i(in_vec), .host_sck_i(sck),
        .host_csn_i(csn), .host_din_i(din), .output__(pads));

    // ------------------------------------------------------------ probes
    wire [31:0] p0_clkdiv, p0_execctrl, p0_shiftctrl, p0_pinctrl, p0_codectrl, p0_crcpoly;
    wire [166:0] p0_cfg;
    wire [31:0] c_time;
    wire [125:0] p0_i;
    wire [33:0] p0_tx, p0_rx;
    wire [16:0] p0_exec;
    wire p0_enable, p0_restart;
    wire [31:0] p1_clkdiv, p1_execctrl, p1_shiftctrl, p1_pinctrl, p1_codectrl, p1_crcpoly;
    wire [166:0] p1_cfg;
    wire [125:0] p1_i;
    wire [33:0] p1_tx, p1_rx;
    wire [16:0] p1_exec;
    wire p1_enable, p1_restart;
    wire [31:0] p2_clkdiv, p2_execctrl, p2_shiftctrl, p2_pinctrl, p2_codectrl, p2_crcpoly;
    wire [166:0] p2_cfg;
    wire [125:0] p2_i;
    wire [33:0] p2_tx, p2_rx;
    wire [16:0] p2_exec;
    wire p2_enable, p2_restart;
    wire [31:0] p3_clkdiv, p3_execctrl, p3_shiftctrl, p3_pinctrl, p3_codectrl, p3_crcpoly;
    wire [166:0] p3_cfg;
    wire [125:0] p3_i;
    wire [33:0] p3_tx, p3_rx;
    wire [16:0] p3_exec;
    wire p3_enable, p3_restart;
    wire [7:0] c_irq;
    wire [15:0] c_q0, c_q1, c_q2, c_q3;
    wire c_hold0, c_hold1, c_hold2, c_hold3;

    // ------------------------------------------------------------ reference
    // The CRC register: from the lowest set bit of the polynomial up.
    function automatic [31:0] crc_span(input [31:0] poly);
        integer b;
        reg seen;
        begin
            seen = 1'b0;
            for (b = 0; b < 32; b = b + 1) begin
                seen = seen | poly[b];
                crc_span[b] = seen;
            end
        end
    endfunction
    function automatic [5:0] threshold(input [4:0] f);
        threshold = f == 0 ? 6'd32 : {1'b0, f};
    endfunction
    // SmConfig, from the tables (packed as the design packs it).
    function automatic [166:0] config_of(input [31:0] clkdiv, input [31:0] exec,
            input [31:0] shift, input [31:0] pin, input [31:0] code, input [31:0] poly);
        config_of = {
            clkdiv[15:0],           // whole cycles per step, minus one
            clkdiv[23:16],          // fraction
            exec[7:0],              // wrap_bottom
            exec[15:8],             // wrap_top
            exec[19:16],            // jmp_pin
            exec[20],               // jmp_irq
            exec[21],               // wait_timeout
            shift[0],               // autopush
            shift[1],               // autopull
            shift[2],               // in_shiftdir (right)
            shift[3],               // out_shiftdir (right)
            threshold(shift[12:8]), // push threshold
            threshold(shift[20:16]),// pull threshold
            pin[3:0],               // out_base
            pin[8:4],               // out_count
            pin[12:9],              // set_base
            pin[15:13],             // set_count
            pin[19:16],             // side_base
            pin[22:20],             // side_count
            pin[27:24],             // in_base
            code[0],                // tx_code
            code[1],                // rx_code
            code[2],                // nrzi
            code[3],                // stuff_ones
            code[7],                // resync
            code[13],               // manchester
            code[6:4],              // stuff_len
            code[12:8],             // bit_steps
            poly,                   // crc_poly
            crc_span(poly)          // crc_mask
        };
    endfunction
    // SmInputs (packed as the design packs it).
    function automatic [125:0] inputs_of(input enable, input restart, input [15:0] fetched,
            input hold, input [16:0] exec, input [7:0] irq, input [33:0] tx, input [33:0] rx);
        inputs_of = {c_time, enable, restart, fetched, hold, exec, in_vec, irq,
                     tx[33:2], tx[1], rx[0]};
    endfunction

    // ------------------------------------------------------------ checks
    always @* if (!init) begin
        assert(p0_cfg == config_of(p0_clkdiv, p0_execctrl, p0_shiftctrl, p0_pinctrl,
                                    p0_codectrl, p0_crcpoly));
        assert(p0_i == inputs_of(p0_enable, p0_restart, c_q0, c_hold0, p0_exec, c_irq,
                                   p0_tx, p0_rx));
        assert(p1_cfg == config_of(p1_clkdiv, p1_execctrl, p1_shiftctrl, p1_pinctrl,
                                    p1_codectrl, p1_crcpoly));
        assert(p1_i == inputs_of(p1_enable, p1_restart, c_q1, c_hold1, p1_exec, c_irq,
                                   p1_tx, p1_rx));
        assert(p2_cfg == config_of(p2_clkdiv, p2_execctrl, p2_shiftctrl, p2_pinctrl,
                                    p2_codectrl, p2_crcpoly));
        assert(p2_i == inputs_of(p2_enable, p2_restart, c_q2, c_hold2, p2_exec, c_irq,
                                   p2_tx, p2_rx));
        assert(p3_cfg == config_of(p3_clkdiv, p3_execctrl, p3_shiftctrl, p3_pinctrl,
                                    p3_codectrl, p3_crcpoly));
        assert(p3_i == inputs_of(p3_enable, p3_restart, c_q3, c_hold3, p3_exec, c_irq,
                                   p3_tx, p3_rx));
    end

    // ------------------------------------------------------------ covers
    always @* if (!init) begin
        cover(p0_cfg[63:32] == 32'h80050000 && p0_cfg[31:0] == 32'hFFFF0000);
        cover(p3_cfg[110:105] == 6'd32 && p3_cfg[116:111] == 6'd8);
    end
endmodule
