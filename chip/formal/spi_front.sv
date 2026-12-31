// Formal check of the SCK side of the host port (chip/sv/ferisc_spi.sv) against
// the transaction format of docs/host-interface.md, in single and quad
// lane, for every bit the host sends and every word the chip returns.
//
// A transaction, counted in rising SCK edges after CS falls (u = 1 bit per
// edge, or 4 in quad mode, most significant first):
//
//   command   8 / u edges: [7] write, [6:0] address
//   write     then words of 32 / u edges
//   read      then 8 dummy edges (6 in quad), then words of 32 / u edges
//
// The reference below follows the host through that format on its own
// counters and checks the outputs of the port at every edge:
//   - at the last command edge, `cmd` is the byte sent and `cmd_t` toggles
//     (and only then);
//   - at the last edge of each written word, `wr_data` is the word sent and
//     `wr_t` toggles (and only then);
//   - MISO (and the lanes) are 0 during the command and the dummy edges,
//     then send each read word MSB first, the word being the `rd_data` of
//     the edge that ends the previous word (or the dummy cycles);
//   - `take_t` toggles at the first edge of each read word, once the host
//     samples its first bit;
//   - CS high starts over, whatever the state.
// By induction, so for transactions of any length.
`default_nettype none
module spi_front_formal (
    input wire sck,
    input wire csn,
    input wire [3:0] din,
    input wire quad,
    input wire [31:0] rd_data
);
    // The system reset, once at the start (it only resets the toggles).
    reg init = 1'b1;
    always @(posedge sck) init <= 1'b0;
    // The lane mode does not change during a transaction.
    reg quad_was;
    reg csn_was;
    always @(posedge sck) begin
        quad_was <= quad;
        csn_was <= csn;
    end
    always @* if (!init && !csn && !csn_was) assume(quad == quad_was);
    // CS is high at power-up, as the host holds it between transactions.
    always @* if (init) assume(csn);

    wire [3:0] dout;
    wire cmd_t, wr_t, take_t;
    wire [7:0] cmd;
    wire [31:0] wr_data;
    (* keep *) ferisc_spi_front dut (
        .sck(sck), .csn(csn), .rst(init), .din(din), .quad(quad), .rd_data(rd_data),
        .dout(dout), .cmd_t(cmd_t), .wr_t(wr_t), .take_t(take_t), .cmd(cmd), .wr_data(wr_data));

    // ------------------------------------------------------------ reference
    localparam [1:0] R_CMD = 0, R_DUMMY = 1, R_WRITE = 2, R_READ = 3;
    reg [1:0] r_part = R_CMD;      // where the host is in the transaction
    reg [4:0] r_edges = 0;         // edges already in this part
    reg [31:0] r_in = 0;           // the last 32 bits sent since CS fell
    reg [31:0] r_out = 0;          // read word being sent, still to go
    wire [4:0] cmd_edges = quad ? 5'd2 : 5'd8;
    wire [4:0] dummy_edges = quad ? 5'd6 : 5'd8;
    wire [5:0] word_edges = quad ? 6'd8 : 6'd32;
    wire [31:0] in_now = quad ? {r_in[27:0], din} : {r_in[30:0], din[0]};
    wire last_cmd = r_part == R_CMD && r_edges + 5'd1 == cmd_edges;
    wire last_dummy = r_part == R_DUMMY && r_edges + 5'd1 == dummy_edges;
    wire last_word = (r_part == R_WRITE || r_part == R_READ) && {1'b0, r_edges} + 6'd1 == word_edges;

    always @(posedge sck or posedge csn) begin
        if (csn) begin
            r_part <= R_CMD;
            r_edges <= 0;
            r_in <= 0;
            r_out <= 0;
        end else begin
            r_in <= in_now;
            // (What comes in at the bottom never reaches MISO: a new word
            // is loaded first.)
            r_out <= quad ? {r_out[27:0], din} : {r_out[30:0], din[0]};
            r_edges <= r_edges + 5'd1;
            if (last_cmd) begin
                r_part <= in_now[7] ? R_WRITE : R_DUMMY;
                r_edges <= 0;
            end
            if (last_dummy || (r_part == R_READ && last_word)) begin
                // The next word to send: rd_data at this edge.
                r_part <= R_READ;
                r_edges <= 0;
                r_out <= rd_data;
            end
            if (r_part == R_WRITE && last_word) r_edges <= 0;
        end
    end

    // Toggles and outputs, edge by edge.
    reg was_valid = 0;
    reg e_cmd_t, e_wr_t, e_take_t;
    reg [7:0] e_cmd;
    reg [31:0] e_wr_data;
    always @(posedge sck) begin
        was_valid <= !init && !csn;
        e_cmd_t <= cmd_t ^ last_cmd;
        e_wr_t <= wr_t ^ (r_part == R_WRITE && last_word);
        e_take_t <= take_t ^ (r_part == R_READ && r_edges == 0);
        e_cmd <= last_cmd ? in_now[7:0] : cmd;
        e_wr_data <= (r_part == R_WRITE && last_word) ? in_now : wr_data;
    end

    always @* if (!init) begin
        // MISO: 0 during the command and the dummy edges, then the word
        // being sent, MSB first.
        if (!csn && (r_part == R_CMD || r_part == R_DUMMY)) assert(dout == 0);
        if (!csn && r_part == R_READ) assert(dout == (quad ? r_out[31:28] : {3'b000, r_out[31]}));
        if (was_valid) begin
            assert(cmd_t == e_cmd_t);
            assert(wr_t == e_wr_t);
            assert(take_t == e_take_t);
            assert(cmd == e_cmd);
            assert(wr_data == e_wr_data);
        end
        // The reference stays within its format.
        assert(r_part == R_CMD ? r_edges < cmd_edges : r_part == R_DUMMY ? r_edges < dummy_edges : {1'b0, r_edges} < word_edges);
    end

    // Helpers for the induction: the port's own counters follow the format.
    wire [1:0] p_phase;
    wire [4:0] p_cnt;
    wire [31:0] p_sr;
    always @* if (!init && !csn) begin
        assert(p_phase == r_part);
        assert(p_cnt == r_edges);
        assert(p_sr == (r_part == R_READ ? r_out : r_in));
        // Only the bits sent so far are in.
        if (r_part == R_CMD) assert((r_in >> (quad ? 4 * r_edges : r_edges)) == 0);
        if (r_part == R_DUMMY) assert((r_in >> (quad ? 8 + 4 * r_edges : 8 + r_edges)) == 0);
    end

    always @* begin
        cover(!init && r_part == R_WRITE && last_word && quad && r_in[31:28] == 4'hA);
        cover(!init && r_part == R_READ && r_edges == 3 && quad);
        cover(!init && r_part == R_WRITE && last_word && !quad);
    end
endmodule
