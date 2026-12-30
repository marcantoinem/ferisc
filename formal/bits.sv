// Formal check of the bit helpers of rtl/spade/bits.spade (rotators, masks,
// reversal, saturating add) that the state machines use for shifts, pin
// groups and counters: for every input, each one equals a plain
// definition written here.
`default_nettype none
module bits_formal (
    input wire [31:0] v,
    input wire [5:0] n6,
    input wire [5:0] b6,
    input wire [4:0] s5,
    input wire [3:0] base
);
    integer i;

    // Rotations, by any amount.
    wire [31:0] rl32, rr32;
    wire [15:0] rl16, rr16;
    \ferisc::bits::rotl32 u_rl32 (.v_i(v), .s_i(s5), .output__(rl32));
    \ferisc::bits::rotr32 u_rr32 (.v_i(v), .s_i(s5), .output__(rr32));
    \ferisc::bits::rotl16 u_rl16 (.v_i(v[15:0]), .s_i(s5[3:0]), .output__(rl16));
    \ferisc::bits::rotr16 u_rr16 (.v_i(v[15:0]), .s_i(s5[3:0]), .output__(rr16));
    always @* begin
        for (i = 0; i < 32; i = i + 1) begin
            assert(rl32[(i + s5) % 32] == v[i]);   // bit i moves to i + s
            assert(rr32[i] == v[(i + s5) % 32]);   // bit i + s moves to i
        end
        for (i = 0; i < 16; i = i + 1) begin
            assert(rl16[(i + s5[3:0]) % 16] == v[i]);
            assert(rr16[i] == v[(i + s5[3:0]) % 16]);
        end
    end

    // Reversals.
    wire [31:0] rev32;
    wire [15:0] rev16;
    \ferisc::bits::reverse32 u_rev32 (.v_i(v), .output__(rev32));
    \ferisc::bits::reverse16 u_rev16 (.v_i(v[15:0]), .output__(rev16));
    always @* begin
        for (i = 0; i < 32; i = i + 1) assert(rev32[i] == v[31 - i]);
        for (i = 0; i < 16; i = i + 1) assert(rev16[i] == v[15 - i]);
    end

    // Masks: the low n bits, n in 0..=32 (0..=16); a 5-bit count field where
    // 0 means 32.
    wire [31:0] lm32, cm32;
    wire [15:0] lm16;
    \ferisc::bits::low_mask32 u_lm32 (.n_i(n6), .output__(lm32));
    \ferisc::bits::low_mask16 u_lm16 (.n_i(s5), .output__(lm16));
    \ferisc::bits::count_mask32 u_cm32 (.field_i(s5), .output__(cm32));
    always @* begin
        for (i = 0; i < 32; i = i + 1) begin
            if (n6 <= 32) assert(lm32[i] == (i < n6));
            assert(cm32[i] == (s5 == 0 || i < s5));
        end
        for (i = 0; i < 16; i = i + 1) begin
            if (s5 <= 16) assert(lm16[i] == (i < s5));
        end
    end

    // Pin group: `count` pins from `base`, wrapping at 16.
    wire [15:0] grp;
    \ferisc::bits::group_mask u_grp (.base_i(base), .count_i(s5), .output__(grp));
    always @* begin
        for (i = 0; i < 16; i = i + 1) assert(grp[i] == (((i - base) & 15) < s5));
    end

    // Shift counter add, capped at 32.
    wire [5:0] sat;
    \ferisc::bits::sat_add32 u_sat (.a_i(n6), .b_i(b6), .output__(sat));
    always @* begin
        assert(sat == ((n6 + b6 >= 32) ? 6'd32 : n6 + b6));
    end
endmodule
