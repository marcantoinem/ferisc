// Formal check of the whole host port across its two clocks: the SCK side
// (chip/sv/ferisc_spi.sv) and the system clock side (host_spi in
// chip/src/host.spade) together, with SCK and the system clock free and
// unrelated, against the transaction format and timing of
// docs/host-interface.md. This is the clock crossing that spi_front.sby and
// host.sby each check from one side.
//
// Time runs in global steps; the system clock toggles every step. SCK runs
// at its fastest, the system clock rate (the worst case for the crossing),
// with either phase against the system clock, and the pins follow the
// rules of the interface:
//   - SCK idles low, and toggles every step while CS is low;
//   - MOSI, the lanes and CS change while SCK is low; CS stays high for 4
//     system clocks or more between transactions;
//   - quad mode does not change.
// The value the port sends for an address is a pattern made of it.
// Bounded (110 steps, 55 system clocks, from reset), in two tasks: `write`
// sends write transactions only, `read` read transactions only. For every
// transaction that fits (6 quad words, or a single lane word):
//   - each word the host writes gives one write, in order, with its data
//     and its address (the command's, then +1 a word, not for FIFOs),
//     within 4 system clocks of its last SCK edge;
//   - each word the host reads is the value of its address (the command's,
//     then +1 a word, not for FIFOs), every bit, as the host samples it;
//   - MISO is 0 during the command and the dummy cycles.
`default_nettype none
module hostlink_formal;
    // The host's pins, free at every step (under the rules above).
    wire sck = $anyseq;
    wire csn = $anyseq;
    wire [3:0] din = $anyseq;
    (* gclk *) wire gclk;
    reg clk = 1'b0;
    always @(posedge gclk) clk <= !clk;
    // The system reset, for the first clock.
    reg init = 1'b1;
    always @(posedge clk) init <= 1'b0;
    (* anyconst *) reg quad;

    // The register value the port sends for each address.
    function automatic [31:0] value_of(input [6:0] a);
        value_of = {a, 1'b0, a, 1'b1, a, 2'b10, a};
    endfunction

    wire [67:0] bus;
    \ferisc::host::host_spi dut (
        .clk_i(clk), .rst_i(init), .sck_i(sck), .csn_i(csn), .din_i(din),
        .quad_i(quad), .rd_data_i(value_of(bus[67:61])), .output__(bus));
    wire b_write = bus[60];
    wire [6:0] b_write_addr = bus[59:53];
    wire [31:0] b_write_data = bus[52:21];
    wire [3:0] b_miso = bus[3:0];

    // ------------------------------------------------------------ the host
    reg sck1 = 1'b0, csn1 = 1'b1;
    reg [3:0] din1, miso1;
    reg [3:0] cs_high = 0;        // steps CS has been high, up to 15
    // CS high at power-up is enough before the first transaction.
    reg first = 1'b1;
    always @(posedge gclk) if (!csn) first <= 1'b0;
    always @(posedge gclk) begin
        sck1 <= sck;
        csn1 <= csn;
        din1 <= din;
        miso1 <= b_miso;
        cs_high <= !csn ? 4'd0 : (cs_high == 4'd15 ? 4'd15 : cs_high + 4'd1);
    end
    always @* begin
        if (init) assume(csn && !sck);
        // SCK as fast as the system clock (the worst case for the
        // crossing): it toggles every step while CS is low.
        if (!csn && !csn1) assume(sck != sck1);
        // A rising edge samples the value of the step before it, so the
        // pins may change at any step SCK is low.
        if (din != din1) assume(!sck);
        if (csn != csn1) assume(!sck);
        // 4 system clocks are 8 steps.
        if (!csn && csn1 && !first) assume(cs_high >= 8);
    end
    wire rise = sck && !sck1 && !csn;

    // ------------------------------------------------------------ reference
    // The transaction, followed on the host's side, at each rising edge of
    // SCK (values of the step before the edge: what the flops sample).
    localparam [1:0] R_CMD = 0, R_DUMMY = 1, R_WRITE = 2, R_READ = 3;
    reg [1:0] r_part = R_CMD;
    reg [5:0] r_edges = 0;        // edges already in this part
    reg [31:0] r_in = 0;          // bits sent in this part
    reg [7:0] r_cmd = 0;
    reg [6:0] r_waddr = 0;        // address of the next word written
    reg [6:0] r_raddr = 0;        // address of the word being read
    reg [2:0] n_words = 0;        // words written since reset
    reg [2:0] n_writes = 0;       // writes seen on the bus since reset
    reg [255:0] w_data = 0;       // the words written, in order
    reg [63:0] w_addr = 0;        // ... and their addresses (a byte each)
    reg [4:0] since_word = 0;     // steps since the last word ended, up to 31
    reg miso_ok = 1'b1;           // every bit sampled so far was right
    reg [2:0] n_read = 0;         // words read in full since reset

    wire [5:0] cmd_edges = quad ? 6'd2 : 6'd8;
    wire [5:0] dummy_edges = quad ? 6'd6 : 6'd8;
    wire [5:0] word_edges = quad ? 6'd8 : 6'd32;
    wire [31:0] in_next = quad ? {r_in[27:0], din1} : {r_in[30:0], din1[0]};
`ifdef CHECK_WRITE
    // Commands: writes only (the read task covers reads).
    always @* if (rise && r_part == R_CMD && r_edges + 1 == cmd_edges) assume(in_next[7]);
`endif
`ifdef CHECK_READ
    always @* if (rise && r_part == R_CMD && r_edges + 1 == cmd_edges) assume(!in_next[7]);
`endif
    function automatic is_fifo(input [6:0] a);
        is_fifo = a >= 7'h28 && a < 7'h30;
    endfunction
    // The bits the host should sample at this edge.
    wire [31:0] word_now = value_of(r_raddr);
    wire [31:0] word_quad = word_now << {r_edges[2:0], 2'b00};
    wire [31:0] word_single = word_now << r_edges[4:0];
    wire [3:0] want = quad ? word_quad[31:28] : {3'b000, word_single[31]};
    wire [3:0] got = quad ? miso1 : {3'b000, miso1[0]};

    always @(posedge gclk) begin
        since_word <= since_word == 5'd31 ? 5'd31 : since_word + 5'd1;
        if (csn) begin
            r_part <= R_CMD;
            r_edges <= 0;
            r_in <= 0;
        end else if (rise) begin
            case (r_part)
                R_CMD: begin
                    if (got != 0) miso_ok <= 1'b0;
                    if (r_edges + 1 == cmd_edges) begin
                    r_cmd <= in_next[7:0];
                    r_waddr <= in_next[6:0];
                    r_raddr <= in_next[6:0];
                    r_part <= in_next[7] ? R_WRITE : R_DUMMY;
                    r_edges <= 0;
                    r_in <= 0;
                    end else begin
                        r_edges <= r_edges + 1;
                        r_in <= in_next;
                    end
                end
                R_DUMMY: begin
                    if (got != 0) miso_ok <= 1'b0;
                    if (r_edges + 1 == dummy_edges) begin
                        r_part <= R_READ;
                        r_edges <= 0;
                    end else r_edges <= r_edges + 1;
                end
                R_WRITE: if (r_edges + 1 == word_edges) begin
                    w_data[{n_words, 5'd0} +: 32] <= in_next;
                    w_addr[{n_words, 3'd0} +: 8] <= {1'b0, r_waddr};
                    n_words <= n_words + 1;
                    since_word <= 0;
                    if (!is_fifo(r_waddr)) r_waddr <= r_waddr + 1;
                    r_edges <= 0;
                    r_in <= 0;
                end else begin
                    r_edges <= r_edges + 1;
                    r_in <= in_next;
                end
                R_READ: begin
                    if (got != want) miso_ok <= 1'b0;
                    if (r_edges + 1 == word_edges) begin
                        n_read <= n_read + 1;
                        if (!is_fifo(r_raddr)) r_raddr <= r_raddr + 1;
                        r_edges <= 0;
                    end else r_edges <= r_edges + 1;
                end
            endcase
        end
        // A write reaches the system clock domain: counted once per clock,
        // in the step before the rising edge that the core samples it at.
        if (!clk && !init && b_write) n_writes <= n_writes + 1;
    end

    // ------------------------------------------------------------ checks
    always @* if (!init) begin
`ifdef CHECK_READ
        assert(miso_ok);
`endif
`ifdef CHECK_WRITE
        if (!clk && b_write) begin
            assert(n_writes < n_words);
            assert(b_write_data == w_data[{n_writes, 5'd0} +: 32]);
            assert({1'b0, b_write_addr} == w_addr[{n_writes, 3'd0} +: 8]);
        end
        // Within 4 system clocks (8 steps) of the last edge of the word.
        if (n_writes + 1 < n_words || (n_writes < n_words && since_word > 8))
            assert(0);
`endif
    end

    // ------------------------------------------------------------ covers
    always @* if (!init) begin
        cover(n_read == 2 && quad && miso_ok);
        cover(n_writes == 2 && quad && w_addr[14:8] == 7'h2C);
    end
endmodule
