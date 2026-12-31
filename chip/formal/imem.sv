// Formal check of the program memories as the host and the state machines
// use them (chip/src/core/imem_port.spade, chip/src/ram.spade), against docs/host-interface.md:
// what the host writes at INSTR is what the state machine executes, and
// what the host reads back.
//
// Each program memory is replaced by an abstraction that stores one word,
// at an address chosen freely at the start (`watch`), and returns any value
// elsewhere: a sound model of any memory with the same port (address taken
// at the clock edge, word out after it, a write returns the written word),
// so the result holds for every address. The state machines, FIFOs and the
// host port are cut out (their outputs free); the host port keeps its
// proven contract (host.sby): a word is never written and asked for in the
// same cycle, and the address asked for is the address of the next cycle.
// For each state machine k, at every step:
//   - a host write to INSTR + a reaches memory k at page * 32 + a when
//     IMEM_PAGE[4 + k] is set, and only then;
//   - when state machine k fetches an address and the host does not use its
//     memory in that cycle, the next cycle brings the last word written
//     there, and no hold;
//   - when the host uses the memory, the state machine is held for the
//     next cycle;
//   - a host read of INSTR + a returns the word at page * 32 + a of the
//     lowest-numbered memory selected in IMEM_PAGE[7:4] (memory 0 if none).
`default_nettype none

// One-word abstraction of the program memory (see above).
module ferisc_imem (
    input  wire        clk,
    input  wire        we,
    input  wire [7:0]  addr,
    input  wire [15:0] data,
    output wire [15:0] q
);
    (* anyconst *) reg [7:0] watch;
    reg [15:0] word;
    reg [15:0] out;
    wire [15:0] other = $anyseq;
    always @(posedge clk) begin
        if (we && addr == watch) word <= data;
        out <= we ? data : (addr == watch ? word : other);
    end
    assign q = out;
endmodule

module imem_formal (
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
    wire [67:0] c_host;
    wire [7:0] c_imem_page;
    wire [31:0] c_rd_data;
    wire [134:0] p0_sm, p1_sm, p2_sm, p3_sm;
    wire [15:0] c_q0, c_q1, c_q2, c_q3;
    wire c_hold0, c_hold1, c_hold2, c_hold3;
    wire [7:0] m0_watch, m1_watch, m2_watch, m3_watch;
    wire [15:0] m0_word, m1_word, m2_word, m3_word;
    wire [539:0] a_sm = {p3_sm, p2_sm, p1_sm, p0_sm};
    wire [63:0] a_q = {c_q3, c_q2, c_q1, c_q0};
    wire [3:0] a_hold = {c_hold3, c_hold2, c_hold1, c_hold0};
    wire [31:0] a_watch = {m3_watch, m2_watch, m1_watch, m0_watch};
    wire [63:0] a_word = {m3_word, m2_word, m1_word, m0_word};

    wire [6:0] h_addr = c_host[67:61];
    wire h_write = c_host[60];
    wire [6:0] h_wa = c_host[59:53];
    wire [31:0] h_wd = c_host[52:21];
    wire h_read_req = c_host[20];
    wire [6:0] h_ra = c_host[19:13];

    // The host port's contract (host.sby).
    reg req_was = 0;
    reg [6:0] req_addr;
    always @(posedge clk) begin
        req_was <= !init && h_read_req;
        req_addr <= h_ra;
    end
    always @* if (!init) begin
        assume(!(h_write && h_read_req));
        if (req_was) assume(h_addr == req_addr);
    end

    // ------------------------------------------------------------ reference
    wire [2:0] page = c_imem_page[2:0];
    wire [3:0] mask = c_imem_page[7:4];
    wire [1:0] rd_sm = mask[0] ? 2'd0 : mask[1] ? 2'd1 : mask[2] ? 2'd2 : mask[3] ? 2'd3 : 2'd0;
    wire host_wr = h_write && h_wa < 7'd32;
    wire host_rd = h_read_req && h_ra < 7'd32;
    wire [7:0] wr_at = {page, h_wa[4:0]};
    wire [7:0] rd_at = {page, h_ra[4:0]};

    integer k;
    reg [63:0] t_word;              // last word the host wrote at `watch`
    reg [3:0] t_valid = 0;          // ... for each memory, once written
    reg [3:0] used;                 // the host uses memory k in this cycle
    reg [3:0] used_was = 0;
    reg [3:0] fetch_was = 0;        // SM k fetched `watch` without the host
    reg rd_was = 0;                 // the host read `watch` of memory rd_sm
    reg [1:0] rd_sm_was;
    always @* begin
        for (k = 0; k < 4; k = k + 1)
            used[k] = (host_wr && mask[k]) || (host_rd && rd_sm == k);
    end
    always @(posedge clk) begin
        rd_was <= 0;
        for (k = 0; k < 4; k = k + 1) begin
            if (init) t_valid[k] <= 0;
            else if (host_wr && mask[k] && wr_at == a_watch[8*k +: 8]) begin
                t_valid[k] <= 1;
                t_word[16*k +: 16] <= h_wd[15:0];
            end
            fetch_was[k] <= !init && !used[k] && t_valid[k]
                && a_sm[135*k + 118 +: 8] == a_watch[8*k +: 8];
            used_was[k] <= !init && used[k];
            if (!init && host_rd && rd_sm == k && t_valid[k] && rd_at == a_watch[8*k +: 8])
                rd_was <= 1;
        end
        rd_sm_was <= rd_sm;
    end

    // ------------------------------------------------------------ checks
    integer j;
    always @* begin
        j = 0;
        if (!init) begin
            for (j = 0; j < 4; j = j + 1) begin
                // Helper: the memory holds the word last written.
                if (t_valid[j]) assert(a_word[16*j +: 16] == t_word[16*j +: 16]);
                if (fetch_was[j]) assert(a_q[16*j +: 16] == t_word[16*j +: 16] && !a_hold[j]);
                if (used_was[j]) assert(a_hold[j]);
            end
            if (rd_was) assert(c_rd_data == {16'd0, t_word[16*rd_sm_was +: 16]});
        end
    end

    // ------------------------------------------------------------ covers
    always @* if (!init) begin
        cover(fetch_was[2] && a_watch[23:16] == 8'hE5);
        cover(rd_was && rd_sm_was == 3);
    end
endmodule
