// Transaction-level lockstep: the routed netlist with SDF delays (`dut`)
// against the RTL (`gold`, the reference build of chip/test/lockstep), under the
// same host traffic.
//
// A per-cycle comparison does not hold once the netlist has delays: SCK, CS
// and the GPIO inputs are asynchronous to clk, and a synchroniser may
// legally take an input one cycle earlier or later than the zero-delay RTL.
// So this bench checks what a host and the board see:
//
//  1. every bit the host samples on MISO (and on the quad lanes), in every
//     transaction, command and dummy phases included: the replies must be
//     identical;
//  2. the sequence of values of the pads, deduplicated (the value sequence,
//     not the cycle it happens in), of {uo[3:0], uio_out, uio_oe} and of
//     uo[6:4] (GPIO 12-14, or the quad lanes): identical;
//  3. the number of toggles of each of the 24 output pins: identical;
//  4. no X on any output of the netlist once the traffic starts.
//
// How often the pads differ cycle by cycle is printed too, for information.
//
// Every input (SCK, CS, MOSI, the lanes, the GPIO inputs) changes at a
// fixed offset (+ofs_ps, default 3 ns) after an edge of clk, never on one.
// SCK runs at 1, 1/2, 1/3 or 1/5 of the clock frequency (60 MHz at most at
// 60 MHz), in single and in quad lane mode.
//
// Plusargs: +seed=N +nops=N (random operations) +period_ps=16667 +ofs_ps=3000
//           +nproto=N (rounds of the protocol phase) +sdf=<file>
`timescale 1ns/1ps
module tb;
  integer T, OFS;
  reg clk = 0;
  reg rst_n = 0;
  reg sck = 0, csn = 1, mosi = 0;
  reg [4:0] gin = 0;
  reg [2:0] lanes = 0;
  reg quad = 0, lanes_on = 0;
  reg [7:0] uio_in = 0;
  wire [7:0] ui = {gin[4:3], lanes_on ? lanes : gin[2:0], mosi, csn, sck};
  wire [7:0] uo_a, uio_out_a, uio_oe_a, uo_b, uio_out_b, uio_oe_b;
  tt_um_marcantoinem_ferisc dut(.ui_in(ui), .uo_out(uo_a), .uio_in(uio_in), .uio_out(uio_out_a), .uio_oe(uio_oe_a), .ena(1'b1), .clk(clk), .rst_n(rst_n));
  ref_top gold(.ui_in(ui), .uo_out(uo_b), .uio_in(uio_in), .uio_out(uio_out_b), .uio_oe(uio_oe_b), .ena(1'b1), .clk(clk), .rst_n(rst_n));

`ifdef SDF_ANNOTATE
  reg [8*512-1:0] sdf_file;
  initial begin
    if ($value$plusargs("sdf=%s", sdf_file)) begin
      $display("SDF annotating %0s", sdf_file);
      $sdf_annotate(sdf_file, tb.dut);
    end else begin
      $display("ERROR: no +sdf= file");
      $finish;
    end
  end
`endif

  initial begin
    if (!$value$plusargs("period_ps=%d", T)) T = 16667;
    if (!$value$plusargs("ofs_ps=%d", OFS)) OFS = 3000;
    $display("clock period %0d ps, inputs change %0d ps after each clock edge", T, OFS);
    forever begin #((T / 2) * 1ps) clk = 1; #((T - T / 2) * 1ps) clk = 0; end
  end

  // One step: to the next edge of clk (rising or falling), then the offset.
  task step; begin @(posedge clk or negedge clk); #(OFS * 1ps); end endtask
  task wait_cycles(input integer c); begin repeat (2 * c) step; end endtask

  // ------------------------------------------------------------ inputs
  integer wseed = 7;
  reg wiggle = 0;
  always @(posedge clk) begin
    #(OFS * 1ps);
    if (wiggle && ($random(wseed) & 3) == 0) begin gin = $random(wseed); uio_in = $random(wseed); end
  end

  // ------------------------------------------------------------ pads
  integer cycles = 0, cyc_mism = 0, xa = 0, xb = 0;
  reg checking = 0;
  reg [23:0] la, lb;
  reg [19:0] lca, lcb;   // clk-domain group {uo[3:0], uio_out, uio_oe}
  reg [2:0] lqa, lqb;    // uo[6:4]
  integer tog_a [0:23];
  integer tog_b [0:23];
  // value sequences, compared as they grow
  localparam RING = 1 << 16;
  reg [19:0] sca [0:RING-1];
  reg [19:0] scb [0:RING-1];
  reg [2:0] sqa [0:RING-1];
  reg [2:0] sqb [0:RING-1];
  integer nca = 0, ncb = 0, nqa = 0, nqb = 0, ncc = 0, nqc = 0, seq_mism = 0, p;
  reg [23:0] va, vb;
  always @(posedge clk) begin
    #((T - 200) * 1ps);  // just before the next rising edge
    cycles = cycles + 1;
    va = {uo_a, uio_out_a, uio_oe_a};
    vb = {uo_b, uio_out_b, uio_oe_b};
    if (checking) begin
      if (^va === 1'bx) begin xa = xa + 1; if (xa < 5) $display("X on the netlist pads at cycle %0d: %h", cycles, va); end
      if (^vb === 1'bx) xb = xb + 1;
      if (va !== vb) cyc_mism = cyc_mism + 1;
      for (p = 0; p < 24; p = p + 1) begin
        if (va[p] !== la[p]) tog_a[p] = tog_a[p] + 1;
        if (vb[p] !== lb[p]) tog_b[p] = tog_b[p] + 1;
      end
      if ({va[19:16], va[15:0]} !== lca) begin sca[nca % RING] = {va[19:16], va[15:0]}; nca = nca + 1; end
      if ({vb[19:16], vb[15:0]} !== lcb) begin scb[ncb % RING] = {vb[19:16], vb[15:0]}; ncb = ncb + 1; end
      if (va[22:20] !== lqa) begin sqa[nqa % RING] = va[22:20]; nqa = nqa + 1; end
      if (vb[22:20] !== lqb) begin sqb[nqb % RING] = vb[22:20]; nqb = nqb + 1; end
      while (ncc < nca && ncc < ncb) begin
        if (sca[ncc % RING] !== scb[ncc % RING]) begin
          seq_mism = seq_mism + 1;
          if (seq_mism < 10) $display("PAD SEQUENCE MISMATCH {uo[3:0],uio_out,uio_oe} change #%0d (cycle %0d): netlist %h rtl %h",
                                      ncc, cycles, sca[ncc % RING], scb[ncc % RING]);
        end
        ncc = ncc + 1;
      end
      while (nqc < nqa && nqc < nqb) begin
        if (sqa[nqc % RING] !== sqb[nqc % RING]) begin
          seq_mism = seq_mism + 1;
          if (seq_mism < 10) $display("PAD SEQUENCE MISMATCH uo[6:4] change #%0d (cycle %0d): netlist %h rtl %h",
                                      nqc, cycles, sqa[nqc % RING], sqb[nqc % RING]);
        end
        nqc = nqc + 1;
      end
      if (nca - ncc >= RING || ncb - ncc >= RING || nqa - nqc >= RING || nqb - nqc >= RING) begin
        $display("ERROR: one pad sequence is %0d changes ahead of the other", RING);
        seq_mism = seq_mism + 1;
      end
    end
    la = va; lb = vb;
    lca = {va[19:16], va[15:0]}; lcb = {vb[19:16], vb[15:0]};
    lqa = va[22:20]; lqb = vb[22:20];
  end

  // ------------------------------------------------------------ host
  integer seed, seed0, nops, nproto, i, j, k, n, op, m;
  integer txns = 0, words_cmp = 0, bits_cmp = 0, reply_mism = 0, quad_txns = 0;
  reg [31:0] wa, wb;
  integer nb;

  // SCK half period, in steps (half clock periods)
  task spi_start; begin
    case ($urandom(seed) % 6) 0, 1, 2: m = 1; 3: m = 2; 4: m = 3; default: m = 5; endcase
    step; csn = 0; lanes_on = quad;
    repeat (m) step;
  end endtask
  task spi_stop; begin
    repeat (m) step; csn = 1; lanes_on = 0;
    repeat (10 + ($urandom(seed) % 12)) step;   // CS high for 5 to 10 clocks
  end endtask
  // One SCK cycle: drive the data (SCK is low), sample MISO and the lanes
  // of both just before the rising edge, rise, wait, fall.
  task sck_cycle(input [3:0] v, output [3:0] ra, output [3:0] rb); begin
    if (quad) begin mosi = v[0]; lanes = v[3:1]; end else mosi = v[0];
    repeat (m) step;
    ra = quad ? {uo_a[6:4], uo_a[7]} : {3'b0, uo_a[7]};
    rb = quad ? {uo_b[6:4], uo_b[7]} : {3'b0, uo_b[7]};
    sck = 1;
    repeat (m) step;
    sck = 0;
  end endtask
  // Shift `nbits` (8, 32, or fewer to stop in a word) out, MSB first, and
  // compare what both sent back.
  reg [31:0] cur_addr; integer cur_word; reg cur_wr;
  task shift(input [31:0] v, input integer nbits, input integer phase); integer b; reg [3:0] ra, rb; begin
    wa = 0; wb = 0;
    b = nbits;
    while (b > 0) begin
      if (quad) begin
        sck_cycle(v[b - 1 -: 4], ra, rb); wa = {wa, ra}; wb = {wb, rb}; b = b - 4;
      end else begin
        sck_cycle({3'b0, v[b - 1]}, ra, rb); wa = {wa, ra[0]}; wb = {wb, rb[0]}; b = b - 1;
      end
    end
    bits_cmp = bits_cmp + nbits;
    if (phase == 2) words_cmp = words_cmp + 1;
    if (wa !== wb || ^wa === 1'bx) begin
      reply_mism = reply_mism + 1;
      if (reply_mism < 20)
        $display("REPLY MISMATCH txn %0d %s addr 0x%02h %s word %0d (%0d bits, %s): netlist %h rtl %h",
                 txns, cur_wr ? "write" : "read", cur_addr, phase == 0 ? "command" : phase == 1 ? "dummy" : "data",
                 cur_word, nbits, quad ? "quad" : "single", wa, wb);
    end
  end endtask
  task cmd(input wr, input [6:0] addr); begin
    cur_wr = wr; cur_addr = addr; cur_word = 0;
    txns = txns + 1; if (quad) quad_txns = quad_txns + 1;
    spi_start;
    shift({24'd0, wr, addr}, 8, 0);
    if (!wr) shift(0, quad ? 24 : 8, 1);   // dummy: 8 SCK in single lane, 6 in quad
  end endtask
  task word(input [31:0] v); begin shift(v, 32, 2); cur_word = cur_word + 1; end endtask
  task wr1(input [6:0] addr, input [31:0] v); begin cmd(1, addr); word(v); spi_stop; end endtask
  task rd(input [6:0] addr, input integer words); integer w; begin
    cmd(0, addr);
    for (w = 0; w < words; w = w + 1) word(0);
    spi_stop;
  end endtask
  task xfer(input wr, input [6:0] addr, input integer words, input [31:0] mask); integer w; begin
    cmd(wr, addr);
    for (w = 0; w < words; w = w + 1) word($urandom(seed) & mask);
    // Now and then a read stops in the middle of a word.
    if (!wr && ($urandom(seed) % 4) == 0) begin
      n = ($urandom(seed) % 8) * (quad ? 4 : 1) + (quad ? 4 : 1);
      shift(0, n, 2);
    end
    spi_stop;
  end endtask
  task set_quad(input q); begin
    wr1(7'h4D, {31'd0, q});
    quad = q;
  end endtask

  // Page k of every program memory, then IMEM_PAGE back to page 0.
  task prog_page(input integer k); integer jj; begin
    wr1(7'd76, 32'hF0 | k);
    cmd(1, 0);
    for (jj = 0; jj < 32; jj = jj + 1) word($urandom(seed));
    spi_stop;
    wr1(7'd76, 32'hF0);
  end endtask

  task random_op; begin
    op = $urandom(seed) % 100;
    if (op < 25)      xfer(1, $urandom(seed) % 32, 1 + ($urandom(seed) % 3), 32'hffffffff);
    else if (op < 40) xfer(1, 7'd40 + ($urandom(seed) % 4), 1 + ($urandom(seed) % 6), 32'hffffffff);
    else if (op < 52) xfer(0, 7'd44 + ($urandom(seed) % 4), 1 + ($urandom(seed) % 5), 0);
    else if (op < 60) xfer(1, 7'h20, 1, 32'h000000ff);
    else if (op < 64) xfer(1, 7'd48 + 4*($urandom(seed) % 4), 1, 32'h7);
    else if (op < 74) xfer(1, 7'd49 + ($urandom(seed) % 4)*4 + ($urandom(seed) % 3), 1, 32'hffffffff);
    else if (op < 80) xfer(1, 7'd68 + ($urandom(seed) % 4), 1, 32'hffffffff);
    else if (op < 84) xfer(1, 7'h22 + ($urandom(seed) % 2), 1, 32'hff);
    else if (op < 88) xfer(1, 7'd76, 1, 32'hF7);
    else              xfer(0, $urandom(seed) % 78, 1 + ($urandom(seed) % 3), 0);
    if (($urandom(seed) % 8) == 0) wait_cycles($urandom(seed) % 200);
  end endtask

  // ------------------------------------------------------------ programs
  // SM0: UART TX, 8N1, LSB first, on GPIO 8 (uo[0]), 4 clocks a step.
  //   0 pull block / 1 set pins,0 [7] / 2 set x,7 / 3 out pins,1 [6]
  //   4 jmp x--,3 / 5 set pins,1 [7] / 6 jmp 0
  // SM1: samples GPIO 0-7 (uio_in): in pins,8 / push block / jmp 0
  // SM2: drives GPIO 0-4 from its TX FIFO: pull block / out pins,8 [2] / jmp 0
  reg [15:0] uart [0:6];
  reg [15:0] samp [0:2];
  reg [15:0] drv [0:2];
  initial begin
    uart[0] = 16'h80A0; uart[1] = 16'hE700; uart[2] = 16'hE027; uart[3] = 16'h6601;
    uart[4] = 16'h0043; uart[5] = 16'hE701; uart[6] = 16'h0000;
    samp[0] = 16'h4008; samp[1] = 16'h8020; samp[2] = 16'h0000;
    drv[0] = 16'h80A0; drv[1] = 16'h6208; drv[2] = 16'h0000;
  end
  task load(input [3:0] sms, input integer len, input integer which); integer jj; begin
    wr1(7'd76, {24'd0, sms, 4'd0});
    cmd(1, 0);
    for (jj = 0; jj < len; jj = jj + 1)
      word(which == 0 ? uart[jj] : which == 1 ? samp[jj] : drv[jj]);
    spi_stop;
    wr1(7'd76, 32'hF0);
  end endtask
  task protocols; integer r; begin
    wr1(7'h20, 32'hF0);                       // stop and restart every machine
    load(4'b0001, 7, 0); load(4'b0010, 3, 1); load(4'b0100, 3, 2);
    for (r = 0; r < 3; r = r + 1) begin
      wr1(7'h48 + r, 0);                      // CODECTRL: no line coder
      wr1(7'h31 + 4*r, 32'h1F00);             // EXECCTRL: wrap 31 -> 0
      wr1(7'h32 + 4*r, 32'h0C);               // SHIFTCTRL: shift right, no auto
    end
    wr1(7'h30, 3); wr1(7'h34, 1); wr1(7'h38, 0);   // CLKDIV
    wr1(7'h33, 8 | (1 << 4) | (8 << 9) | (1 << 13));   // SM0: OUT and SET on GPIO 8
    wr1(7'h37, 0);                                    // SM1: IN from GPIO 0
    wr1(7'h3B, (8 << 4) | (5 << 13));                 // SM2: OUT GPIO 0-7, SET GPIO 0-4
    wr1(7'h44, 16'hE001); wr1(7'h44, 16'hE081);       // SM0: line high, output
    wr1(7'h46, 16'hE09F);                             // SM2: GPIO 0-4 outputs
    wr1(7'h20, 32'h07);                               // run SM0-2
    for (r = 0; r < nproto; r = r + 1) begin
      if (r % 4 == 2) set_quad(1);
      xfer(1, 7'h28, 1 + ($urandom(seed) % 3), 32'hff);     // UART bytes
      xfer(1, 7'h2A, 1 + ($urandom(seed) % 4), 32'hff);     // GPIO patterns
      xfer(0, 7'h2D, 1 + ($urandom(seed) % 3), 0);          // samples of uio_in
      rd(7'h21, 1); rd(7'h24, 1); rd(7'h27, 1);             // FSTAT, PADOUT, FDEBUG
      rd(7'h40, 3);                                         // PC0-2
      if (r % 4 == 3) set_quad(0);
      wait_cycles($urandom(seed) % 400);
    end
    if (quad) set_quad(0);
  end endtask

  // ------------------------------------------------------------ run
  initial begin
    if (!$value$plusargs("seed=%d", seed)) seed = 1;
    seed0 = seed;
    if (!$value$plusargs("nops=%d", nops)) nops = 200;
    if (!$value$plusargs("nproto=%d", nproto)) nproto = 24;
    wseed = seed * 7 + 1;
    for (p = 0; p < 24; p = p + 1) begin tog_a[p] = 0; tog_b[p] = 0; end
    wait_cycles(10); rst_n = 1; wait_cycles(10);
    // fill program memory (every page of every state machine) and the
    // configuration so nothing reads X
    for (k = 7; k >= 0; k = k - 1) prog_page(k);
    for (i = 0; i < 4; i = i + 1) begin
      xfer(1, 7'd48 + 4*i, 1, 32'h3);
      xfer(1, 7'd49 + 4*i, 3, 32'hffffffff);
    end
    for (i = 0; i < 4; i = i + 1) xfer(1, 7'd40 + i, 4, 32'hffffffff);
    wait_cycles(4);
    checking = 1; wiggle = 1;
    xfer(1, 7'h20, 1, 32'h0000000f);
    // random traffic, with quad lane stretches
    for (i = 0; i < nops; i = i + 1) begin
      if (i % 50 == 20) set_quad(1);
      if (i % 50 == 35) set_quad(0);
      random_op;
    end
    if (quad) set_quad(0);
    $display("random phase done: %0d transactions, cycle %0d", txns, cycles);
    protocols;
    wait_cycles(50);
    for (p = 0; p < 24; p = p + 1)
      if (tog_a[p] != tog_b[p]) begin
        seq_mism = seq_mism + 1;
        $display("PIN TOGGLE MISMATCH pin %0d (%s): netlist %0d rtl %0d", p,
                 p >= 16 ? "uo" : p >= 8 ? "uio_out" : "uio_oe", tog_a[p], tog_b[p]);
      end
    if (nca != ncb || nqa != nqb) begin
      seq_mism = seq_mism + 1;
      $display("PAD SEQUENCE LENGTH MISMATCH: netlist %0d/%0d changes, rtl %0d/%0d", nca, nqa, ncb, nqb);
    end
    $display("pad changes: {uo[3:0],uio_out,uio_oe} %0d, uo[6:4] %0d; toggles uo[0] %0d uo[7] %0d",
             nca, nqa, tog_a[16], tog_a[23]);
    $display("TXN seed=%0d ops=%0d txns=%0d quad_txns=%0d words=%0d bits=%0d cycles=%0d reply_mismatches=%0d pad_mismatches=%0d x_cycles=%0d cycle_diff_info=%0d",
             seed0, nops, txns, quad_txns, words_cmp, bits_cmp, cycles, reply_mism, seq_mism, xa, cyc_mism);
    if (reply_mism == 0 && seq_mism == 0 && xa == 0 && words_cmp > 0) $display("TXN_PASS");
    else $display("TXN_FAIL");
    $finish;
  end
endmodule
