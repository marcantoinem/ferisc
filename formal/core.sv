// Formal check of the core around the state machines (rtl/spade/core.spade): the
// host registers, the IRQ flags, the pads, enable and restart, forced
// instructions, the FIFO link and FDEBUG, against docs/host-interface.md.
//
// The state machines (isa.sby, coder*.sby), the FIFOs (fifo*.sby), the host
// SPI port (host.sby) and the program memories are cut out: their outputs
// are free, so every property holds whatever they do. What is left is the
// logic between them, checked at every step from any state (induction):
//   - each register reads back as the map says, with its reset value and
//     the bits that are not listed reading 0 and ignoring writes;
//   - IRQ: a host write to IRQ clears flags, IRQ_FORCE, `irq` and the line
//     coders' errors set them, the state machines clear them; sets win;
//   - pads: each pin keeps its level unless a state machine writes it, and
//     the highest-numbered one wins;
//   - CTRL: enable bits, restart pulses for one cycle;
//   - EXEC: a forced instruction is pending until it completes or the state
//     machine restarts;
//   - TXF writes push (unless the TX FIFO is linked), RXF reads pop (unless
//     the RX FIFO is linked, or was empty when the word was captured);
//   - FIFO link: an RX FIFO moves its oldest word in its turn (one cycle in
//     four, none during a host write) to every TX FIFO it feeds, all at
//     once, when all have room;
//   - FDEBUG: sticky, write 1 to clear, events win.
`default_nettype none
module core_formal (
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
    wire [134:0] p0_sm;
    wire [33:0] p0_tx, p0_rx;
    wire [32:0] p0_tx_push;
    wire [16:0] p0_exec;
    wire p0_rx_pop, p0_enable, p0_restart;
    wire [31:0] p1_clkdiv, p1_execctrl, p1_shiftctrl, p1_pinctrl, p1_codectrl, p1_crcpoly;
    wire [134:0] p1_sm;
    wire [33:0] p1_tx, p1_rx;
    wire [32:0] p1_tx_push;
    wire [16:0] p1_exec;
    wire p1_rx_pop, p1_enable, p1_restart;
    wire [31:0] p2_clkdiv, p2_execctrl, p2_shiftctrl, p2_pinctrl, p2_codectrl, p2_crcpoly;
    wire [134:0] p2_sm;
    wire [33:0] p2_tx, p2_rx;
    wire [32:0] p2_tx_push;
    wire [16:0] p2_exec;
    wire p2_rx_pop, p2_enable, p2_restart;
    wire [31:0] p3_clkdiv, p3_execctrl, p3_shiftctrl, p3_pinctrl, p3_codectrl, p3_crcpoly;
    wire [134:0] p3_sm;
    wire [33:0] p3_tx, p3_rx;
    wire [32:0] p3_tx_push;
    wire [16:0] p3_exec;
    wire p3_rx_pop, p3_enable, p3_restart;
    wire [127:0] a_clkdiv = {p3_clkdiv, p2_clkdiv, p1_clkdiv, p0_clkdiv};
    wire [127:0] a_execctrl = {p3_execctrl, p2_execctrl, p1_execctrl, p0_execctrl};
    wire [127:0] a_shiftctrl = {p3_shiftctrl, p2_shiftctrl, p1_shiftctrl, p0_shiftctrl};
    wire [127:0] a_pinctrl = {p3_pinctrl, p2_pinctrl, p1_pinctrl, p0_pinctrl};
    wire [127:0] a_codectrl = {p3_codectrl, p2_codectrl, p1_codectrl, p0_codectrl};
    wire [127:0] a_crcpoly = {p3_crcpoly, p2_crcpoly, p1_crcpoly, p0_crcpoly};
    wire [539:0] a_sm = {p3_sm, p2_sm, p1_sm, p0_sm};
    wire [135:0] a_tx = {p3_tx, p2_tx, p1_tx, p0_tx};
    wire [135:0] a_rx = {p3_rx, p2_rx, p1_rx, p0_rx};
    wire [131:0] a_tx_push = {p3_tx_push, p2_tx_push, p1_tx_push, p0_tx_push};
    wire [67:0] a_exec = {p3_exec, p2_exec, p1_exec, p0_exec};
    wire [3:0] a_rx_pop = {p3_rx_pop, p2_rx_pop, p1_rx_pop, p0_rx_pop};
    wire [3:0] a_enable = {p3_enable, p2_enable, p1_enable, p0_enable};
    wire [3:0] a_restart = {p3_restart, p2_restart, p1_restart, p0_restart};
    wire [67:0] c_host;
    wire [7:0] c_irq, c_imem_page;
    wire [3:0] c_enable;
    wire [15:0] c_pad_out, c_pad_dir;
    wire [31:0] c_time, c_fdebug, c_host_cfg, c_rd_data;
    wire c_read_empty, c_hold0, c_hold1, c_hold2, c_hold3;
    wire [1:0] c_link_turn, c_rd_sel;
    wire [15:0] c_q0, c_q1, c_q2, c_q3;
    wire [3:0] a_hold = {c_hold3, c_hold2, c_hold1, c_hold0};
    wire [63:0] a_q = {c_q3, c_q2, c_q1, c_q0};

    // The host port's events (HostBus).
    wire [6:0] h_addr = c_host[67:61];
    wire h_write = c_host[60];
    wire [6:0] h_wa = c_host[59:53];
    wire [31:0] h_wd = c_host[52:21];
    wire h_read_req = c_host[20];
    wire [6:0] h_ra = c_host[19:13];
    wire h_load = c_host[12];
    wire h_done = c_host[11];
    wire [6:0] h_da = c_host[10:4];
    function automatic w_at(input [6:0] a);
        w_at = h_write && h_wa == a;
    endfunction

    // Fields of the cut state machines and FIFOs.
    function automatic [7:0] sm_pc(input [134:0] s); sm_pc = s[133:126]; endfunction
    function automatic [15:0] sm_out_mask(input [134:0] s); sm_out_mask = s[117:102]; endfunction
    function automatic [15:0] sm_out_val(input [134:0] s); sm_out_val = s[101:86]; endfunction
    function automatic [15:0] sm_dir_mask(input [134:0] s); sm_dir_mask = s[85:70]; endfunction
    function automatic [15:0] sm_dir_val(input [134:0] s); sm_dir_val = s[69:54]; endfunction
    function automatic [7:0] sm_irq_set(input [134:0] s); sm_irq_set = s[19:12]; endfunction
    function automatic [7:0] sm_irq_clr(input [134:0] s); sm_irq_clr = s[11:4]; endfunction
    function automatic [31:0] f_head(input [33:0] f); f_head = f[33:2]; endfunction

    // Fields of slot k (no part-select of a part-select in Verilog).
    `define SMB(k, b) a_sm[135*(k) + (b)]
    `define SMF(k, lo, w) a_sm[135*(k) + (lo) +: (w)]
    `define TXB(k, b) a_tx[34*(k) + (b)]
    `define RXB(k, b) a_rx[34*(k) + (b)]
    `define RXH(k) a_rx[34*(k) + 2 +: 32]
    `define REG(r, k) a_``r[32*(k) +: 32]
    `define REGB(r, k, b) a_``r[32*(k) + (b)]
    `define REGF(r, k, lo, w) a_``r[32*(k) + (lo) +: (w)]

    // ------------------------------------------------------------ reference
    integer k, m, k2, k3, k4, k5;
    reg [31:0] fstat, rd_expect;
    reg [7:0] irq_set, irq_clr;
    reg [15:0] out_next, dir_next;
    reg [3:0] linked, room, take, rx_pop_expect, use_mem;
    reg [31:0] fdebug_set;
    reg [1:0] rd_sm;
    reg any_sel;
    wire host_imem_write = h_write && h_wa < 7'd32;
    wire host_imem_read = h_read_req && h_ra < 7'd32;
    always @* begin
        fstat = 0;
        for (k = 0; k < 4; k = k + 1) begin
            fstat[k] = `RXB(k, 0);
            fstat[8 + k] = `RXB(k, 1);
            fstat[16 + k] = `TXB(k, 0);
            fstat[24 + k] = `TXB(k, 1);
        end
        // Register reads.
        rd_expect = 0;
        if (h_addr < 7'd32) rd_expect = {16'd0, a_q[16*c_rd_sel +: 16]};
        else case (h_addr)
            7'h20: rd_expect = {28'd0, c_enable};
            7'h21: rd_expect = fstat;
            7'h22: rd_expect = {24'd0, c_irq};
            7'h24: rd_expect = {c_pad_dir, c_pad_out};
            7'h25: rd_expect = {16'd0, in_vec};
            7'h26: rd_expect = 32'h4652000C;
            7'h27: rd_expect = c_fdebug;
            7'h4C: rd_expect = {24'd0, c_imem_page};
            7'h4D: rd_expect = c_host_cfg;
            7'h4E: rd_expect = c_time;
            default: ;
        endcase
        for (k = 0; k < 4; k = k + 1) begin
            if (h_addr == 7'h2C + k) rd_expect = `RXB(k, 1) ? 32'd0 : `RXH(k);
            if (h_addr == 7'h30 + 4 * k) rd_expect = `REG(clkdiv, k);
            if (h_addr == 7'h31 + 4 * k) rd_expect = `REG(execctrl, k);
            if (h_addr == 7'h32 + 4 * k) rd_expect = `REG(shiftctrl, k);
            if (h_addr == 7'h33 + 4 * k) rd_expect = `REG(pinctrl, k);
            if (h_addr == 7'h40 + k) rd_expect = {24'd0, `SMF(k, 126, 8)};
            if (h_addr == 7'h48 + k) rd_expect = `REG(codectrl, k);
            if (h_addr == 7'h50 + k) rd_expect = `REG(crcpoly, k);
        end
        // IRQ flags.
        irq_set = (w_at(7'h23) ? h_wd[7:0] : 8'd0);
        irq_clr = (w_at(7'h22) ? h_wd[7:0] : 8'd0);
        for (k = 0; k < 4; k = k + 1) begin
            irq_set = irq_set | `SMF(k, 12, 8);
            irq_clr = irq_clr | `SMF(k, 4, 8);
            if (`SMB(k, 2)) irq_set[4 + k] = 1;
        end
        // Pads: the highest-numbered writer of each pin wins.
        out_next = c_pad_out;
        dir_next = c_pad_dir;
        for (k = 0; k < 4; k = k + 1)
            for (m = 0; m < 16; m = m + 1) begin
                if (`SMB(k, 102 + m)) out_next[m] = `SMB(k, 86 + m);
                if (`SMB(k, 70 + m)) dir_next[m] = `SMB(k, 54 + m);
            end
        // FIFO link, seen from RX FIFO m.
        for (m = 0; m < 4; m = m + 1) begin
            linked[m] = 0;
            room[m] = 1;
            for (k = 0; k < 4; k = k + 1)
                if (`REGB(shiftctrl, k, 4) && `REGF(shiftctrl, k, 5, 2) == m) begin
                    linked[m] = 1;
                    if (`TXB(k, 0)) room[m] = 0;
                end
            take[m] = c_link_turn == m && !h_write && linked[m] && !`RXB(m, 1) && room[m];
            rx_pop_expect[m] = linked[m] ? take[m] : (h_done && h_da == 7'h2C + m && !c_read_empty);
        end
        // FDEBUG events.
        fdebug_set = 0;
        for (k = 0; k < 4; k = k + 1) begin
            fdebug_set[k] = h_done && c_read_empty && h_da == 7'h2C + k;
            fdebug_set[4 + k] = `SMB(k, 134);
            fdebug_set[8 + k] = `SMB(k, 1);
            fdebug_set[16 + k] = w_at(7'h28 + k) && `TXB(k, 0);
            fdebug_set[24 + k] = `SMB(k, 0);
        end
        // Program memory: a host write reaches the selected memories, a
        // read the lowest selected one (SM 0 when none is).
        rd_sm = 0;
        any_sel = 0;
        for (k = 3; k >= 0; k = k - 1) if (c_imem_page[4 + k]) begin rd_sm = k; any_sel = 1; end
        for (k = 0; k < 4; k = k + 1)
            use_mem[k] = (host_imem_write && c_imem_page[4 + k]) || (host_imem_read && rd_sm == k);
    end

    // ------------------------------------------------------------ checks now
    reg after_reset = 0;
    always @(posedge clk) after_reset <= init;
    always @* begin
        k2 = 0;
        if (!init) begin
            assert(c_rd_data == rd_expect);
            assert(pads == {c_pad_out, c_pad_dir, c_host[3:0], c_host_cfg == 32'd1});
            assert(a_enable == c_enable);
            for (k2 = 0; k2 < 4; k2 = k2 + 1) begin
                assert(a_restart[k2] == (w_at(7'h20) && h_wd[4 + k2]));
                assert(a_rx_pop[k2] == rx_pop_expect[k2]);
                // What the TX FIFO takes: the host's word, or the link's.
                if (`REGB(shiftctrl, k2, 4))
                    assert(a_tx_push[33*k2 + 32] == take[`REGF(shiftctrl, k2, 5, 2)]);
                else
                    assert(a_tx_push[33*k2 + 32] == w_at(7'h28 + k2));
                if (a_tx_push[33*k2 + 32])
                    assert(a_tx_push[33*k2 +: 32] == (`REGB(shiftctrl, k2, 4) ? `RXH(`REGF(shiftctrl, k2, 5, 2)) : h_wd));
                // Unlisted bits are 0.
                assert((`REG(clkdiv, k2) & ~32'h00FFFFFF) == 0);
                assert((`REG(execctrl, k2) & ~32'h003FFFFF) == 0);
                assert((`REG(shiftctrl, k2) & ~32'h001F1F7F) == 0);
                assert((`REG(pinctrl, k2) & ~32'h0F7FFFFF) == 0);
                assert((`REG(codectrl, k2) & ~32'h00003FFF) == 0);
            end
            assert((c_host_cfg & ~32'd1) == 0);
            assert(c_fdebug[15:12] == 0 && c_fdebug[23:20] == 0 && c_fdebug[31:28] == 0);
            // Reset values.
            if (after_reset) begin
                assert(c_enable == 0 && c_irq == 0 && c_pad_out == 0 && c_pad_dir == 0 && c_fdebug == 0 && c_time == 0);
                assert(c_imem_page == 8'hF0 && c_host_cfg == 0 && a_hold == 4'hF);
                for (k2 = 0; k2 < 4; k2 = k2 + 1) begin
                    assert(`REG(clkdiv, k2) == 0 && `REG(execctrl, k2) == 32'h1F00 && `REG(shiftctrl, k2) == 32'hC);
                    assert(`REG(pinctrl, k2) == 0 && `REG(codectrl, k2) == 0 && `REG(crcpoly, k2) == 32'h04C11DB7);
                    assert(a_exec[17*k2 + 16] == 0);
                end
            end
        end
    end

    // ------------------------------------------------------------ next state
    reg e_valid = 0;
    reg [7:0] e_irq, e_imem_page;
    reg [3:0] e_enable, e_hold, e_exec_valid;
    reg [15:0] e_pad_out, e_pad_dir;
    reg [31:0] e_time, e_fdebug, e_host_cfg;
    reg e_read_empty;
    reg [1:0] e_link_turn, e_rd_sel;
    reg [127:0] e_clkdiv, e_execctrl, e_shiftctrl, e_pinctrl, e_codectrl, e_crcpoly;
    reg [63:0] e_exec_instr;
    reg read_empty_next;
    always @* begin
        read_empty_next = 0;
        for (k3 = 0; k3 < 4; k3 = k3 + 1) if (h_addr == 7'h2C + k3 && `RXB(k3, 1)) read_empty_next = 1;
    end
    always @(posedge clk) begin
        e_valid <= !init;
        e_irq <= (c_irq & ~irq_clr) | irq_set;
        e_enable <= w_at(7'h20) ? h_wd[3:0] : c_enable;
        e_pad_out <= out_next;
        e_pad_dir <= dir_next;
        e_fdebug <= (c_fdebug & ~(w_at(7'h27) ? h_wd : 32'd0)) | fdebug_set;
        e_imem_page <= w_at(7'h4C) ? h_wd[7:0] : c_imem_page;
        e_host_cfg <= w_at(7'h4D) ? (h_wd & 32'd1) : c_host_cfg;
        e_time <= c_time + 32'd1;
        e_read_empty <= h_load ? read_empty_next : c_read_empty;
        e_link_turn <= c_link_turn + 2'd1;
        e_hold <= use_mem;
        e_rd_sel <= host_imem_read ? rd_sm : c_rd_sel;
        for (k4 = 0; k4 < 4; k4 = k4 + 1) begin
            e_clkdiv[32*k4 +: 32] <= w_at(7'h30 + 4 * k4) ? (h_wd & 32'h00FFFFFF) : `REG(clkdiv, k4);
            e_execctrl[32*k4 +: 32] <= w_at(7'h31 + 4 * k4) ? (h_wd & 32'h003FFFFF) : `REG(execctrl, k4);
            e_shiftctrl[32*k4 +: 32] <= w_at(7'h32 + 4 * k4) ? (h_wd & 32'h001F1F7F) : `REG(shiftctrl, k4);
            e_pinctrl[32*k4 +: 32] <= w_at(7'h33 + 4 * k4) ? (h_wd & 32'h0F7FFFFF) : `REG(pinctrl, k4);
            e_codectrl[32*k4 +: 32] <= w_at(7'h48 + k4) ? (h_wd & 32'h00003FFF) : `REG(codectrl, k4);
            e_crcpoly[32*k4 +: 32] <= w_at(7'h50 + k4) ? h_wd : `REG(crcpoly, k4);
            // EXEC: pending until it completes or the machine restarts.
            if (w_at(7'h44 + k4)) begin
                e_exec_valid[k4] <= 1;
                e_exec_instr[16*k4 +: 16] <= h_wd[15:0];
            end else begin
                e_exec_valid[k4] <= a_exec[17*k4 + 16] && !`SMB(k4, 3) && !a_restart[k4];
                e_exec_instr[16*k4 +: 16] <= a_exec[17*k4 +: 16];
            end
        end
    end
    always @* begin
        k5 = 0;
        if (!init && e_valid) begin
            assert(c_irq == e_irq);
            assert(c_enable == e_enable);
            assert(c_pad_out == e_pad_out);
            assert(c_pad_dir == e_pad_dir);
            assert(c_fdebug == e_fdebug);
            assert(c_imem_page == e_imem_page);
            assert(c_host_cfg == e_host_cfg);
            assert(c_time == e_time);
            assert(c_read_empty == e_read_empty);
            assert(c_link_turn == e_link_turn);
            assert(a_hold == e_hold);
            assert(c_rd_sel == e_rd_sel);
            assert(a_clkdiv == e_clkdiv);
            assert(a_execctrl == e_execctrl);
            assert(a_shiftctrl == e_shiftctrl);
            assert(a_pinctrl == e_pinctrl);
            assert(a_codectrl == e_codectrl);
            assert(a_crcpoly == e_crcpoly);
            for (k5 = 0; k5 < 4; k5 = k5 + 1) begin
                assert(a_exec[17*k5 + 16] == e_exec_valid[k5]);
                if (e_exec_valid[k5]) assert(a_exec[17*k5 +: 16] == e_exec_instr[16*k5 +: 16]);
            end
        end
    end

    always @* begin
        cover(!init && take[1] && linked[1] && h_addr == 7'h2D);
        cover(!init && irq_set[5] && irq_clr[5]);
        cover(!init && `SMB(3, 102) && `SMB(0, 102));
    end
endmodule
