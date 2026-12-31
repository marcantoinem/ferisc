// Formal check of the system clock side of the host port (host_spi in
// chip/src/host.spade) against docs/host-interface.md and the contract of
// chip/sv/ferisc_spi.sv, for every sequence of SCK-side events.
//
// The SCK side is replaced by a stub whose outputs are free, under the
// guarantees chip/sv/ferisc_spi.sv gives (and spi_front.sby proves):
//   - each event is one change of a toggle (cmd_t, wr_t, take_t); `cmd`
//     changes only with cmd_t, `wr_data` only with wr_t;
//   - two events are at least 2 system clocks apart (this side needs no
//     more; the SCK side gives 5 or more: a command is 2 SCK edges plus 4
//     clocks of CS high after the last event, a word 8 edges, the dummy
//     cycles 6, and SCK is at most as fast as the clock);
//   - words are written only after a write command, and taken only after a
//     read command.
// It checks, by induction, for transactions of any length:
//   - each toggle gives exactly one event, 2 clocks after the clock that
//     first sees it;
//   - `addr` is the command's address, then increments after each written
//     or taken word, except at FIFO addresses (0x28..0x2F);
//   - `write` carries the address and the word written, once per word;
//   - `read_req` names, one clock ahead, the address `load` takes;
//   - `rd_hold`, which the SCK side sends, is the `rd_data` of the `load`
//     cycle and changes only then, 4 clocks after the command or take that
//     asked for it (the SCK side loads it 6 SCK edges or more later);
//   - `read_done` names the address the word being sent came from, so a
//     FIFO pops the word the host actually reads;
//   - MISO is the SCK side's output.
`default_nettype none

// Stub of the SCK side: free outputs (see the guarantees above).
module ferisc_spi_front (
    input wire sck,
    input wire csn,
    input wire rst,
    input wire [3:0] din,
    input wire quad,
    input wire [31:0] rd_data,
    output wire [3:0] dout,
    output wire cmd_t,
    output wire wr_t,
    output wire take_t,
    output wire [7:0] cmd,
    output wire [31:0] wr_data
);
    assign dout = $anyseq;
    assign cmd_t = $anyseq;
    assign wr_t = $anyseq;
    assign take_t = $anyseq;
    assign cmd = $anyseq;
    assign wr_data = $anyseq;
endmodule

module host_formal (
    input wire clk,
    input wire sck,
    input wire csn,
    input wire [3:0] din,
    input wire quad,
    input wire [31:0] rd_data
);
    // The system reset, once at the start.
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;

    wire [67:0] bus;
    \ferisc::host::host_spi dut (
        .clk_i(clk), .rst_i(init), .sck_i(sck), .csn_i(csn), .din_i(din),
        .quad_i(quad), .rd_data_i(rd_data), .output__(bus));

    wire [6:0] b_addr = bus[67:61];
    wire b_write = bus[60];
    wire [6:0] b_write_addr = bus[59:53];
    wire [31:0] b_write_data = bus[52:21];
    wire b_req = bus[20];
    wire [6:0] b_req_addr = bus[19:13];
    wire b_load = bus[12];
    wire b_done = bus[11];
    wire [6:0] b_done_addr = bus[10:4];
    wire [3:0] b_miso = bus[3:0];

    // Probes, connected in host.sby: the stub's outputs and the toggle flops.
    wire p_cmd_t, p_wr_t, p_take_t;
    wire [7:0] p_cmd;
    wire [31:0] p_wr_data, p_rd_hold;
    wire [3:0] p_dout;
    wire p_c_meta, p_c_level, p_c_seen;
    wire p_w_meta, p_w_level, p_w_seen;
    wire p_k_meta, p_k_level, p_k_seen;

    // ------------------------------------------------------------ the SCK side
    reg [2:0] quiet = 0;          // clocks since the last event, up to 7
    reg seen_cmd = 0;             // a command came since the reset
    reg [7:0] r_cmd = 0;          // the last command (as sent)
    reg [31:0] r_wd = 0;          // the last word written
    reg c1 = 0, c2 = 0, c3 = 0;   // toggle history, 1 to 3 clocks ago
    reg w1 = 0, w2 = 0, w3 = 0;
    reg k1 = 0, k2 = 0, k3 = 0;
    wire c_chg = p_cmd_t != c1;
    wire w_chg = p_wr_t != w1;
    wire k_chg = p_take_t != k1;
    wire any_chg = c_chg || w_chg || k_chg;

    always @* begin
        if (init) begin
            assume(!p_cmd_t && !p_wr_t && !p_take_t);
            assume(p_cmd == 0 && p_wr_data == 0);
        end else begin
            if (any_chg) assume(quiet >= 2 && c_chg + w_chg + k_chg == 1);
            if (!c_chg) assume(p_cmd == r_cmd);
            if (!w_chg) assume(p_wr_data == r_wd);
            if (w_chg) assume(seen_cmd && r_cmd[7]);
            if (k_chg) assume(seen_cmd && !r_cmd[7]);
        end
    end

    always @(posedge clk) begin
        if (init) begin
            quiet <= 0;
            seen_cmd <= 0;
            {c1, c2, c3, w1, w2, w3, k1, k2, k3} <= 0;
        end else begin
            quiet <= any_chg ? 3'd0 : (quiet == 3'd7 ? 3'd7 : quiet + 3'd1);
            if (c_chg) seen_cmd <= 1'b1;
            {c1, c2, c3} <= {p_cmd_t, c1, c2};
            {w1, w2, w3} <= {p_wr_t, w1, w2};
            {k1, k2, k3} <= {p_take_t, k1, k2};
        end
        r_cmd <= p_cmd;
        r_wd <= p_wr_data;
    end

    // ------------------------------------------------------------ reference
    // An event is due 2 clocks after the clock that first sees the toggle.
    wire ev_c = c2 != c3;
    wire ev_w = w2 != w3;
    wire ev_k = k2 != k3;
    function automatic is_fifo(input [6:0] a);
        is_fifo = a >= 7'h28 && a < 7'h30;
    endfunction
    reg [6:0] r_addr = 0;         // the address, as the host sees it
    reg [6:0] r_src = 0;          // the address the held word came from
    reg r_due = 0;                // a word was asked for in the last clock
    reg [6:0] r_due_addr = 0;     // the address it is asked from
    reg [31:0] r_hold = 0;        // the word held for the SCK side
    wire ask = (ev_c && !r_cmd[7]) || ev_k;
    wire [6:0] next = is_fifo(r_addr) ? r_addr : r_addr + 7'd1;
    wire [6:0] ask_addr = ev_c ? r_cmd[6:0] : next;

    always @(posedge clk) begin
        if (init) begin
            r_addr <= 0;
            r_src <= 0;
            r_due <= 0;
            r_hold <= 0;
        end else begin
            if (ev_c) r_addr <= r_cmd[6:0];
            else if (ev_w || ev_k) r_addr <= next;
            r_due <= ask;
            if (ask) r_due_addr <= ask_addr;
            if (r_due) begin
                r_hold <= rd_data;
                r_src <= r_addr;
            end
        end
    end

    // ------------------------------------------------------------ checks
    always @* if (!init) begin
        // Helpers: the toggle flops follow the toggles.
        assert({p_c_meta, p_c_level, p_c_seen} == {c1, c2, c3});
        assert({p_w_meta, p_w_level, p_w_seen} == {w1, w2, w3});
        assert({p_k_meta, p_k_level, p_k_seen} == {k1, k2, k3});
        // Events are 2 clocks apart: at most one in flight.
        assert((c1 != c2) + (w1 != w2) + (k1 != k2) <= 1);
        if (c1 != c2 || w1 != w2 || k1 != k2) assert(quiet == 0);
        assert(ev_c + ev_w + ev_k <= 1);
        if (ev_c || ev_w || ev_k) assert(quiet == 1);
        if (r_due) assert(quiet == 2 && r_due_addr == r_addr);
        if (k1 != k2 || ev_k) assert(seen_cmd && !r_cmd[7]);
        if (w1 != w2 || ev_w) assert(seen_cmd && r_cmd[7]);
        // Within a read, once its first word is taken, the held word comes
        // from the current address.
        if (seen_cmd && !r_cmd[7] && c1 == c2 && c2 == c3 && !r_due)
            assert(r_src == r_addr);

        assert(b_addr == r_addr);
        assert(b_write == ev_w);
        if (ev_w) assert(b_write_addr == r_addr && b_write_data == r_wd);
        assert(b_req == ask);
        if (ask) assert(b_req_addr == ask_addr);
        // The word asked for is taken in the next clock, from that address.
        assert(b_load == r_due);
        if (b_load) assert(b_addr == r_due_addr);
        // ... so the SCK side gets it 4 clocks after the toggle.
        assert(p_rd_hold == r_hold);
        assert(b_done == ev_k);
        if (ev_k) assert(b_done_addr == r_src && r_src == r_addr);
        assert(b_miso == p_dout);
    end

    // ------------------------------------------------------------ covers
    reg [2:0] n_done = 0;
    reg [2:0] n_write = 0;
    always @(posedge clk) begin
        if (b_done && is_fifo(b_done_addr) && n_done != 7) n_done <= n_done + 1;
        if (b_write && b_write_addr == 7'h30 && n_write != 7) n_write <= n_write + 1;
    end
    always @* if (!init) begin
        cover(n_done == 2);                  // two FIFO words read in a burst
        cover(b_write && b_write_addr == 7'h31); // a write burst that increments
        cover(b_load && b_addr == 7'h12 && b_done_addr == 7'h11);
    end
endmodule
