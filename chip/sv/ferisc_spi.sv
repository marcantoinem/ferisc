// Host SPI port, the part that SCK clocks.
//
// Every flop here is clocked by the rising edge of SCK, so the port runs as
// fast as the host clocks it, up to the frequency of the system clock. The
// system clock domain (host_spi in rtl/spade/host.spade) is told what happened
// with three toggles, each of which it brings over with two flops:
//
//   cmd_t   the command byte is in `cmd` ([7] write, [6:0] address);
//   wr_t    a written word is in `wr_data`;
//   take_t  the host sampled the first bit (or nibble) of a read word.
//
// `cmd` and `wr_data` keep their value until the next command or word, which
// is at least two SCK periods plus the time CS stays high away for `cmd`,
// and 8 SCK periods away for `wr_data`: long after the other domain has read
// them.
//
// Reads go the other way through `rd_data`, a register of the system clock
// domain that holds the next word to send. It is loaded into the shift
// register on the last dummy edge and then on the last edge of every word.
// The other domain refills it after `cmd_t` and after each `take_t`, 6 SCK
// periods or more before the edge that loads it.
//
// Timing of a transaction, in rising SCK edges, quad mode (single mode):
//
//   command        2 (8)
//   write          8 (32) per word
//   read           6 (8) dummy edges, then 8 (32) per word
//
// MISO and its lanes change after a rising edge; the host samples them at
// or before the next one. They are 0 during the command and the dummy
// edges.
//
// CS high resets the edge counter, the phase and the shift register,
// without a clock. The toggles, `cmd` and `wr_data` are only reset by the
// system reset.
`default_nettype none

module ferisc_spi_front (
    input  wire        sck,
    input  wire        csn,
    input  wire        rst,
    // {D3, D2, D1, MOSI}, straight from the pads.
    input  wire [3:0]  din,
    // 4 bits per edge. Static during a transaction.
    input  wire        quad,
    input  wire [31:0] rd_data,
    // {Q3, Q2, Q1, MISO}
    output wire [3:0]  dout,
    output reg         cmd_t,
    output reg         wr_t,
    output reg         take_t,
    output reg  [7:0]  cmd,
    output reg  [31:0] wr_data
);
    localparam [1:0] COMMAND = 2'd0, DUMMY = 2'd1, WRITE = 2'd2, READ = 2'd3;

    reg [1:0]  phase;
    reg [4:0]  cnt;
    reg [31:0] sr;

    wire [31:0] shifted = quad ? {sr[27:0], din} : {sr[30:0], din[0]};
    wire cmd_last   = cnt == (quad ? 5'd1 : 5'd7);
    wire dummy_last = cnt == (quad ? 5'd5 : 5'd7);
    wire word_last  = cnt == (quad ? 5'd7 : 5'd31);

    wire cmd_done  = phase == COMMAND && cmd_last;
    wire word_done = phase == WRITE && word_last;
    wire load      = (phase == DUMMY && dummy_last) || (phase == READ && word_last);
    wire taken     = phase == READ && cnt == 5'd0;

    always @(posedge sck or posedge csn) begin
        if (csn) begin
            phase <= COMMAND;
            cnt <= 5'd0;
            sr <= 32'd0;
        end else begin
            sr <= load ? rd_data : shifted;
            if (cmd_done) phase <= shifted[7] ? WRITE : DUMMY;
            else if (load) phase <= READ;
            cnt <= (cmd_done || word_done || load) ? 5'd0 : cnt + 5'd1;
        end
    end

    always @(posedge sck or posedge rst) begin
        if (rst) begin
            cmd_t <= 1'b0;
            wr_t <= 1'b0;
            take_t <= 1'b0;
            cmd <= 8'd0;
            wr_data <= 32'd0;
        end else begin
            if (cmd_done) begin
                cmd <= shifted[7:0];
                cmd_t <= !cmd_t;
            end
            if (word_done) begin
                wr_data <= shifted;
                wr_t <= !wr_t;
            end
            if (taken) take_t <= !take_t;
        end
    end

    assign dout = quad ? sr[31:28] : {3'b000, sr[31]};

`ifndef SYNTHESIS
    // CS and the reset are high from the start of a simulation, with no edge
    // to trigger the blocks above.
    initial begin
        phase = COMMAND;
        cnt = 5'd0;
        sr = 32'd0;
        cmd_t = 1'b0;
        wr_t = 1'b0;
        take_t = 1'b0;
        cmd = 8'd0;
        wr_data = 32'd0;
    end
`endif
endmodule

`default_nettype wire
