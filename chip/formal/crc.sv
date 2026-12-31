// Formal check of the CRC datapath of a state machine (chip/src/sm/line_coder.spade
// crc_step, chip/src/sm/config.spade crc_mask), for every polynomial of every width
// from 1 to 32 bits, every state and every input bit, against a textbook
// w-bit CRC written here independently.
//
// A w-bit CRC sits at the top of the 32-bit register, with its polynomial
// (x^w term implied, x^0 term present) aligned the same way in CRCPOLY.
//  1. The mask that `mov crc` applies keeps exactly the bits from the lowest
//     term of the polynomial upward (bits [31:32-w]).
//  2. Bits below the CRC stay 0 through every step: once loaded through the
//     mask, junk can never shift into the CRC.
//  3. One step of the register is one step of the w-bit CRC: by induction,
//     after any message the top w bits are the textbook CRC of it.
`default_nettype none
module crc_formal (
    input wire [31:0] crc_any,
    input wire [31:0] poly_any,
    input wire [31:0] state_any,
    input wire [31:0] small_poly_any,
    input wire [5:0] width_any,
    input wire d
);
    wire [31:0] mask_any;
    \ferisc::sm::config::crc_mask mask_a (.poly_i(poly_any), .output__(mask_any));

    // 1. Mask of any value: the lowest set bit and every bit above it.
    wire [31:0] lowest = poly_any & (~poly_any + 32'd1);
    always @* begin
        if (poly_any == 0) assert(mask_any == 32'd0);
        else assert(mask_any == ~(lowest - 32'd1));
    end

    // 2. For any register value and polynomial: no bit below the mask is
    // ever set by a step if none was before.
    wire [31:0] next_any;
    \ferisc::sm::line_coder::crc_step step_a (.crc_i(crc_any), .poly_i(poly_any), .d_i(d), .output__(next_any));
    always @* begin
        if ((crc_any & ~mask_any) == 0) assert((next_any & ~mask_any) == 0);
    end

    // 3. A w-bit CRC, 1 <= w <= 32, with polynomial P (bit 0 set) and state s.
    wire [5:0] w = width_any;
    wire [31:0] wmask = (w == 32) ? 32'hFFFF_FFFF : ((32'd1 << w) - 32'd1);
    wire [31:0] p = small_poly_any & wmask;
    wire [31:0] s = state_any & wmask;
    wire [5:0] shift = 6'd32 - w;
    // Textbook step: feedback = top bit of the state xor the message bit.
    wire fb = s[w - 1] ^ d;
    wire [31:0] ref_next = ((s << 1) ^ (fb ? p : 32'd0)) & wmask;

    wire [31:0] top_poly = p << shift;
    wire [31:0] top_state = s << shift;
    wire [31:0] top_next, top_mask;
    \ferisc::sm::line_coder::crc_step step_w (.crc_i(top_state), .poly_i(top_poly), .d_i(d), .output__(top_next));
    \ferisc::sm::config::crc_mask mask_w (.poly_i(top_poly), .output__(top_mask));
    always @* begin
        if (w >= 1 && w <= 32 && p[0]) begin
            assert(top_mask == ~32'd0 << shift);
            assert(top_next == ref_next << shift);
        end
    end
    // Not vacuous.
    always @* begin
        cover(w == 17 && p[0] && top_next != 0);
        cover(w == 32 && p[0] && fb);
    end
endmodule
