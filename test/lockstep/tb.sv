// Lockstep comparison of two builds of the chip under random SPI traffic.
//
// `dut` is the design as it is hardened (program memory and TX FIFOs in
// latches). `ref_top` is a reference build made by the Makefile: by default
// the same RTL with FERISC_FLOP_RAM (the FPGA memories), or any other
// generated ferisc.sv given with REF=. Both see the same pins and every
// output is compared on each falling clock edge. SCK runs on its own, at up
// to the frequency of the system clock.
`timescale 1ns/1ps
module tb;
  reg clk = 0;
  always #5 clk = ~clk;
  reg rst_n = 0;
  reg sck = 0, csn = 1, mosi = 0;
  reg [4:0] gin = 0;
  reg [7:0] uio_in = 0;
  wire [7:0] ui = {gin, mosi, csn, sck};
  wire [7:0] uo_a, uio_out_a, uio_oe_a, uo_b, uio_out_b, uio_oe_b;
  tt_um_marcantoinem_ferisc dut(.ui_in(ui), .uo_out(uo_a), .uio_in(uio_in), .uio_out(uio_out_a), .uio_oe(uio_oe_a), .ena(1'b1), .clk(clk), .rst_n(rst_n));
  ref_top gold(.ui_in(ui), .uo_out(uo_b), .uio_in(uio_in), .uio_out(uio_out_b), .uio_oe(uio_oe_b), .ena(1'b1), .clk(clk), .rst_n(rst_n));

  integer seed, nops, cycles = 0, mism = 0, xcycles = 0, i, op, n, k, hp;
  reg checking = 0;
  always @(negedge clk) begin
    cycles = cycles + 1;
    if (checking) begin
      if (^{uo_a, uio_out_a, uio_oe_a} === 1'bx) xcycles = xcycles + 1;
      if ({uo_a, uio_out_a, uio_oe_a} !== {uo_b, uio_out_b, uio_oe_b}) begin
        mism = mism + 1;
        if (mism < 10) $display("MISMATCH cycle %0d: dut %h %h %h  ref %h %h %h", cycles, uo_a, uio_out_a, uio_oe_a, uo_b, uio_out_b, uio_oe_b);
      end
    end
    // external pins wiggle
    if (($urandom(seed) % 4) == 0) begin gin = $urandom(seed); uio_in = $urandom(seed); end
  end

  task wait_cycles(input integer c); begin repeat (c) @(negedge clk); end endtask
  // SCK is a clock of its own: its half period `hp` is in picoseconds, from
  // the period of the system clock down to a third of it, and its edges
  // fall on odd picoseconds, never on an edge of the system clock.
  task spi_start; begin
    hp = 5000 + 2 * ($urandom(seed) % 5001);
    @(negedge clk); #((1 + 2 * ($urandom(seed) % 5000)) * 1ps);
    csn = 0; #(hp * 1ps);
  end endtask
  task spi_stop; begin
    #(hp * 1ps); csn = 1; wait_cycles(5 + ($urandom(seed) % 6));
  end endtask
  task spi_bit(input b); begin
    mosi = b; #(hp * 1ps); sck = 1; #(hp * 1ps); sck = 0;
  end endtask
  task spi_byte(input [7:0] v); integer j; begin for (j = 7; j >= 0; j = j - 1) spi_bit(v[j]); end endtask
  task spi_word(input [31:0] v); integer j; begin for (j = 31; j >= 0; j = j - 1) spi_bit(v[j]); end endtask
  // +oldref: the reference is the RTL before the per-state-machine program
  // memories (one shared 32-word page). The traffic then stays inside what
  // both can do: no host access to program memory once the machines run,
  // wrap_top = 31, and no `out pc` / `mov pc` (they reach 256 words now).
  reg oldref = 0;
  reg [15:0] prog [0:31];
  function [31:0] fix(input [6:0] addr, input [31:0] v); begin
    fix = v;
    if (oldref) begin
      if ((addr >= 68 && addr < 72) || addr < 32)
        if ((v[15:13] == 3'd3 || v[15:13] == 3'd5) && v[7:5] == 3'd5) fix[7:5] = 3'd0;
      if (addr >= 48 && addr < 64 && addr[1:0] == 2'd1) fix = (v & 32'hFFFF1F1F) | 32'h1F00;
    end
  end endfunction
  task xfer(input wr, input [6:0] addr, input integer words, input [31:0] mask); integer w; begin
    spi_start;
    spi_byte({wr, addr});
    if (!wr) spi_byte(8'd0); // dummy edges of a read
    for (w = 0; w < words; w = w + 1) spi_word(fix(addr + w, $urandom(seed) & mask));
    // Now and then a read stops in the middle of a word.
    if (!wr && ($urandom(seed) % 4) == 0) begin
      n = $urandom(seed) % 32;
      for (k = 0; k < n; k = k + 1) spi_bit(1'b0);
    end
    spi_stop;
  end endtask

  // Page k of every program memory, then IMEM_PAGE back to page 0.
  task prog_page(input integer k); integer j; begin
    spi_start;
    spi_byte({1'b1, 7'd76}); spi_word(32'hF0 | k);
    spi_stop;
    spi_start;
    spi_byte({1'b1, 7'd0});
    for (j = 0; j < 32; j = j + 1) spi_word(oldref ? prog[j] : $urandom(seed));
    spi_stop;
    spi_start;
    spi_byte({1'b1, 7'd76}); spi_word(32'hF0);
    spi_stop;
  end endtask

  initial begin
    if (!$value$plusargs("seed=%d", seed)) seed = 1;
    if (!$value$plusargs("nops=%d", nops)) nops = 2000;
    wait_cycles(10); rst_n = 1; wait_cycles(10);
    if ($test$plusargs("oldref")) oldref = 1;
    // fill program memory (every page of every state machine) and
    // configuration so nothing reads X
    for (i = 0; i < 32; i = i + 1) prog[i] = fix(i, $urandom(seed));
    for (k = 7; k >= 0; k = k - 1) prog_page(k);
    for (i = 0; i < 4; i = i + 1) begin
      xfer(1, 7'd48 + 4*i, 1, 32'h3);
      xfer(1, 7'd49 + 4*i, 3, 32'hffffffff);
    end
    for (i = 0; i < 4; i = i + 1) xfer(1, 7'd40 + i, 4, 32'hffffffff);
    xfer(1, 7'h20, 1, 32'h0000000f);
    checking = 1;
    for (i = 0; i < nops; i = i + 1) begin
      op = $urandom(seed) % 100;
      if (op < 25)      begin if (!oldref) xfer(1, $urandom(seed) % 32, 1 + ($urandom(seed) % 3), 32'hffffffff); end
      else if (op < 40) xfer(1, 7'd40 + ($urandom(seed) % 4), 1 + ($urandom(seed) % 6), 32'hffffffff);
      else if (op < 52) xfer(0, 7'd44 + ($urandom(seed) % 4), 1 + ($urandom(seed) % 5), 0);
      else if (op < 60) xfer(1, 7'h20, 1, 32'h000000ff);
      else if (op < 64) xfer(1, 7'd48 + 4*($urandom(seed) % 4), 1, 32'h7);
      else if (op < 74) xfer(1, 7'd49 + ($urandom(seed) % 4)*4 + ($urandom(seed) % 3), 1, 32'hffffffff);
      else if (op < 80) xfer(1, 7'd68 + ($urandom(seed) % 4), 1, 32'hffffffff);
      else if (op < 84) xfer(1, 7'h22 + ($urandom(seed) % 2), 1, 32'hff);
      else if (op < 88 && !oldref) xfer(1, 7'd76, 1, 32'hF7);
      else if (oldref)  xfer(0, 39 + $urandom(seed) % 33, 1 + ($urandom(seed) % 3), 0); // not ID (version)
      else              xfer(0, $urandom(seed) % 77, 1 + ($urandom(seed) % 3), 0);
      if (($urandom(seed) % 8) == 0) wait_cycles($urandom(seed) % 200);
    end
    $display("DONE seed=%0d ops=%0d cycles=%0d mismatches=%0d xcycles=%0d", seed, nops, cycles, mism, xcycles);
    $finish;
  end
endmodule
