//! The Rust frontend against the text assembler: each program written both
//! ways must give the same machine code and the same wrap addresses.

// Instruction words are grouped by field: opcode, delay/side-set, operands.
#![allow(clippy::unusual_byte_groupings)]

use ferisc::asm::Listing;
use ferisc::config::{Coder, Config, Pins, Shift};
use ferisc::{Program, code, fragment, instr, program, programs};

#[track_caller]
fn same(rust: Program, asm: &str) {
    let asm = Listing::from_text(asm).assemble().unwrap();
    let listing = format!("frontend:\n{rust}\nassembler:\n{asm}");
    assert_eq!(rust.instructions, asm.instructions, "{listing}");
    assert_eq!(
        (rust.wrap_bottom, rust.wrap_top),
        (asm.wrap_bottom, asm.wrap_top),
        "{listing}"
    );
    assert_eq!(rust.side_count, asm.side_count, "{listing}");
}

#[test]
fn every_instruction() {
    same(
        code! {
            set(pins, 0b101);
            set(pindirs, 1).delay(7);
            x = 31;
            y = 0;
            shift_out(pins, 8);
            shift_out(x, 32);
            shift_out(pc, 5);
            shift_out(pindirs, 1);
            shift_out(null, 3);
            shift_out(isr, 4);
            shift_in(pins, 1);
            shift_in(osr, 32);
            shift_in(null, 7);
            push();
            push().if_full();
            push().noblock();
            pull();
            pull().if_empty().noblock();
            x = osr;
            x = !osr;
            y = reverse(isr);
            isr = x;
            osr = null;
            pins = y;
            pc = x;
            x = status;
            wait(pin(2));
            wait(!gpio(15));
            wait(irq(7) == 1);
            irq_set(4);
            irq_clear(3);
            nop();
        },
        "
        set pins, 0b101
        set pindirs, 1 [7]
        set x, 31
        set y, 0
        out pins, 8
        out x, 32
        out pc, 5
        out pindirs, 1
        out null, 3
        out isr, 4
        in pins, 1
        in osr, 32
        in null, 7
        push
        push iffull
        push noblock
        pull
        pull ifempty noblock
        mov x, osr
        mov x, ~osr
        mov y, ::isr
        mov isr, x
        mov osr, null
        mov pins, y
        mov pc, x
        mov x, status
        wait 1 pin 2
        wait 0 gpio 15
        wait 1 irq 7
        irq 4
        irq clear 3
        nop
        ",
    );
}

#[test]
fn side_set_and_delay() {
    same(
        code! {
            side_set = 2;
            nop().side(3).delay(1);
            #[side(1)]
            #[delay(7)]
            x = 4;
            (y = x).side(0);
        },
        ".side_set 2\nnop side 3 [1]\nset x, 4 side 1 [7]\nmov y, x side 0",
    );
    assert_eq!(instr!(set(pindirs, 1).delay(7)), 0b111_00111_100_00001);
}

#[test]
fn final_loop_wraps_for_free() {
    same(
        code! {
            set(pindirs, 1);
            loop {
                set(pins, 1);
                set(pins, 0);
            }
        },
        "set pindirs, 1\n.wrap_target\nset pins, 1\nset pins, 0\n.wrap",
    );
    // A loop that is left, or that is not last, needs its jump.
    same(
        code! {
            loop {
                pull();
                if x == 0 {
                    break;
                }
            }
            push();
        },
        "top: pull\njmp !x done\njmp top\ndone: push",
    );
    // An idle loop is one jump to itself.
    same(
        code! { irq_set(0); loop {} },
        "irq 0\n.wrap_target\nhang: jmp hang\n.wrap",
    );
}

#[test]
fn counted_and_conditional_loops() {
    same(
        code! {
            x = 7;
            #[delay(2)]
            for _ in 0..=x {
                shift_out(pins, 1);
            }
            while dec(y) {
                shift_in(pins, 1);
            }
            while { nop(); x != y } {}
            while x != 0 {
                x = !x;
            }
            while { nop(); jmp_pin().delay(1) } {}
            while { nop(); !jmp_pin() } {}
            irq_set(0);
        },
        "
            set x, 7
        bits:
            out pins, 1
            jmp x-- bits [2]
            jmp check
        body:
            in pins, 1
        check:
            jmp y-- body
        again:
            nop
            jmp x!=y again
        test:
            jmp !x after
            mov x, ~x
            jmp test
        after:
            nop
            jmp pin after [1]
        low:
            nop
            jmp pin out
            jmp low
        out:
            irq 0
        ",
    );
}

#[test]
fn if_else() {
    same(
        code! {
            if jmp_pin() {
                push();
            } else {
                irq_set(4);
            }
            if x != 0 {
                x = 1;
            }
            if x == 0 {
                x = 2;
            }
            if !osr_empty() {
                shift_out(pins, 1);
            } else if dec(y) {
                nop();
            }
            set(pins, 0);
        },
        "
            jmp pin high
            irq 4
            jmp next
        high:
            push
        next:
            jmp !x zero
            set x, 1
        zero:
            jmp !x two
            jmp past
        two:
            set x, 2
        past:
            jmp !osre shift
            jmp y-- count
            jmp end
        count:
            nop
            jmp end
        shift:
            out pins, 1
        end:
            set pins, 0
        ",
    );
}

#[test]
fn break_continue_and_labels() {
    let program = code! {
        'frame: loop {
            pull();
            'bits: loop {
                shift_out(pins, 1);
                if osr_empty() {
                    continue 'frame;
                }
                if jmp_pin() {
                    break 'bits;
                }
                #[delay(3)]
                continue;
            }
            irq_set(1);
            return;
        }
    };
    assert_eq!((program.label("frame"), program.label("bits")), (0, 1));
    same(
        program,
        "
        frame:
            pull
        bits:
            out pins, 1
            jmp !osre more
            jmp frame
        more:
            jmp pin done
            jmp bits [3]
        done:
            irq 1
            jmp frame
        ",
    );
}

/// Shifts one bit out with the clock low, then raises the clock.
#[fragment]
fn clock_bit(hold: u8) {
    shift_out(pins, 1).side(0).delay(hold);
    nop().side(1).delay(hold);
}

#[program(side_set = 1)]
fn unrolled(bits: usize, lsb_first: bool) {
    #[side(0)]
    pull();
    for bit in 0..bits {
        // Longer first bit, decided while the program is built.
        clock_bit(if bit == 0 { 3 } else { 1 });
    }
    match lsb_first {
        true => irq_set(0).side(0),
        false => {
            irq_set(1).side(0);
        }
    }
    if bits > 2 {
        nop().side(0);
    }
}

#[test]
fn build_time_values_unroll_and_select() {
    same(
        unrolled(2, true),
        ".side_set 1\npull side 0\nout pins, 1 side 0 [3]\nnop side 1 [3]\nout pins, 1 side 0 [1]\nnop side 1 [1]\nirq 0 side 0",
    );
    let long = unrolled(3, false);
    assert_eq!(long.len(), 9);
    assert_eq!(
        long.instructions[7],
        Listing::from_text(".side_set 1\nirq 1 side 0").assemble().unwrap().instructions[0]
    );
    // Match guards pick an arm at build time too.
    let pick = |n: u8| {
        code! {
            match n {
                n if n > 2 => irq_set(2),
                0 | 1 => irq_set(1),
                _ => irq_set(0),
            }
        }
    };
    same(pick(5), "irq 2");
    same(pick(1), "irq 1");
    same(pick(2), "irq 0");
}

#[test]
fn protocol_programs() {
    same(
        programs::uart::tx(8),
        "
        .wrap_target
            pull
            set pins, 0      [6]
            set x, 7
        bitloop:
            out pins, 1      [6]
            jmp x-- bitloop
            set pins, 1      [6]
        .wrap
        ",
    );
    same(
        programs::uart::rx(8, 4),
        "
        .wrap_target
        start:
            wait 0 pin 0
            set x, 7          [10]
        bitloop:
            in pins, 1
            jmp x-- bitloop   [6]
            jmp pin good_stop
            irq 4
            wait 1 pin 0
            jmp start
        good_stop:
            push
        .wrap
        ",
    );
    same(
        programs::spi::master(3, 2, 8),
        ".side_set 1\nout pins, 1 side 0 [2]\nin pins, 1 side 1 [1]",
    );
}

/// The line coder programs, against the assembler versions they replace.
#[test]
fn line_coder_programs() {
    same(
        programs::can::tx(),
        "
        .wrap_target
            set pins, 1        [31]
            out x, 32          [31]
        bits:
            out pins, 1
            jmp x-- bits
            mov osr, crc
            set x, 14
        crc_bits:
            out pins, 1
            jmp x-- crc_bits
            set pins, 1
            set pins, 1        [5]
            in pins, 1
            push               [31]
            out null, 32       [31]
        .wrap
        ",
    );
    same(
        programs::can::rx(1),
        "
        .wrap_target
        rx:
            set pins, 1
            mov crc, null
            wait 0 pin 0       [4]
            set x, 18
        head:
            in pins, 1
            jmp x-- head
            mov osr, isr
            out y, 4
            set x, 14
        bits:
            in pins, 1
            jmp x-- bits
            set x, 7
            jmp y-- bits
            set pins, 1
            push
            mov x, crc
            jmp !x ack         [1]
            irq 1              [30]
            jmp rx
        ack:
            mov pins, null     [8]
        .wrap
        ",
    );
    same(
        programs::hdlc::tx(),
        "
        .wrap_target
            out x, 32
            set pins, 0
            set pins, 1        [23]
            set pins, 0
            mov crc, ~null
        body:
            out pins, 1
            jmp x-- body
            mov osr, ~crc
            set x, 15
        fcs:
            out pins, 1
            jmp x-- fcs
            set pins, 0
            set pins, 1        [23]
            set pins, 0
            set pins, 1
            out null, 32
        .wrap
        ",
    );
    same(
        programs::usb::half_duplex(10, 3, 2),
        "
        .wrap_target
        top:
            mov x, ~status
            jmp !x watch
            set pins, 1
            set pindirs, 3
            pull
            out x, 32
        bits:
            out pins, 1
            jmp x-- bits
            set pins, 0
            set pins, 0
            irq 2
            set pins, 1        [9]
            set pindirs, 0
        watch:
            mov isr, null
            in pins, 2         [2]
            in pins, 2
            mov x, isr
            jmp x-- top
            irq 2
            wait 1 pin 0
        .wrap
        ",
    );
}

#[test]
fn programs_carry_their_setup() {
    // Everything but the board's pins and the clock divider comes with the program.
    let hdlc = programs::hdlc::tx().registers(
        24,
        Pins {
            out_base: 8,
            set_base: 8,
            ..Pins::default()
        },
    );
    assert_eq!(hdlc.clkdiv, 24);
    assert_eq!(
        hdlc.codectrl, 0x0359,
        "tx_code, stuff_ones, stuff_len 5, 4 steps per bit"
    );
    assert_eq!(hdlc.crcpoly, 0x1021_0000, "CRC 0x1021");
    assert_eq!(hdlc.shiftctrl, 0b1110, "autopull, both directions right");
    assert_eq!(
        hdlc.pinctrl,
        8 | 1 << 4 | 8 << 9 | 1 << 13,
        "OUT and SET: one pin at GPIO 8"
    );
    assert_eq!(
        programs::usb::half_duplex(10, 3, 2).config.coder.to_codectrl(),
        0x0000_096D
    );
    let spi = programs::spi::master(3, 2, 12).registers(
        0,
        Pins {
            out_base: 9,
            side_base: 10,
            in_base: 9,
            jmp_pin: 3,
            ..Pins::default()
        },
    );
    assert_eq!(
        spi.shiftctrl,
        0b0011 | 12 << 8 | 12 << 16,
        "autopush, autopull, both left, 12-bit frames"
    );
    assert_eq!(
        spi.pinctrl,
        9 | 1 << 4 | 10 << 16 | 1 << 20 | 9 << 24,
        "side-set width from side_set = 1"
    );
    assert_eq!(spi.execctrl >> 16, 3, "jmp pin");
    let rx = programs::ethernet::rx(1, 0);
    assert_eq!(rx.config.jmp_irq, Some(5), "the receiver's line error flag");
    assert_eq!(
        rx.registers(
            0,
            Pins {
                jmp_pin: 3,
                ..Pins::default()
            }
        )
        .execctrl
            >> 16,
        5 | 1 << 4,
        "jmp pin tests IRQ flag 5"
    );

    // `code!` takes the same options as statements, before the program.
    let bits = 8;
    let program = code! {
        side_set = 1;
        out_count = 2;
        shift(autopull, out_right = false, pull_threshold = bits);
        coder(tx, nrzi, bit_steps = 4);
        nop().side(0);
    };
    let expected = Config {
        shift: Shift {
            autopull: true,
            out_right: false,
            pull_threshold: 8,
            ..Shift::default()
        },
        coder: Coder {
            tx: true,
            nrzi: true,
            bit_steps: 4,
            ..Coder::default()
        },
        out_count: 2,
        set_count: 0,
        jmp_irq: None,
        wait_timeout: false,
    };
    assert_eq!(program.config, expected);
    assert_eq!(program.relocated_by_words(4).config, expected);
    // A whole value works too.
    let coder = Coder {
        rx: true,
        bit_steps: 10,
        ..Coder::default()
    };
    assert_eq!(code! { coder = coder; nop(); }.config.coder, coder);
    assert_eq!(code! { nop(); }.config, Config::default(), "reset values");
    let linked = code! { shift(tx_link = 2, autopull); nop(); };
    assert_eq!(linked.config.shift.tx_link, Some(2));
    assert_eq!(
        linked.registers(0, Pins::default()).shiftctrl,
        0b101_1110,
        "tx_link is SHIFTCTRL[6:4]"
    );
}

#[test]
#[should_panic(expected = "set_count must be at most 5")]
fn setup_values_are_checked() {
    code! { set_count = 6; nop(); };
}

#[test]
fn wait_timeout_option() {
    let bare = code! { wait_timeout; wait(irq(1)); };
    assert!(bare.config.wait_timeout);
    assert_eq!(bare.execctrl(0) >> 21 & 1, 1, "EXECCTRL[21]");
    assert!(!code! { wait_timeout = false; nop(); }.config.wait_timeout);
    assert!(!code! { nop(); }.config.wait_timeout, "off by default");
    assert_eq!(code! { nop(); }.execctrl(0) >> 21, 0);
    #[ferisc::program(wait_timeout, jmp_irq = 2)]
    fn both() {
        wait(gpio(3) == 1);
    }
    let both = both();
    assert!(both.config.wait_timeout);
    assert_eq!(
        both.execctrl(0) >> 16,
        0b11_0010,
        "flag 2, jmp_irq and wait_timeout"
    );
}

#[test]
#[should_panic(expected = "jmp_irq must be at most 7")]
fn jmp_irq_is_checked() {
    code! { jmp_irq = 8; nop(); };
}

#[test]
fn listing_round_trips() {
    for program in [
        programs::uart::tx(8),
        programs::uart::rx(8, 4),
        programs::spi::master(3, 2, 8),
        programs::can::tx(),
        programs::can::rx(1),
        programs::hdlc::tx(),
        programs::usb::rx(10, 2),
        programs::usb::half_duplex(10, 3, 2),
        programs::ethernet::tx(),
        programs::ethernet::rx(1, 0),
        unrolled(3, false),
    ] {
        let again = Listing::from_text(&program.to_string()).assemble().unwrap();
        assert_eq!(again.instructions, program.instructions, "{program}");
        assert_eq!(
            (again.wrap_bottom, again.wrap_top),
            (program.wrap_bottom, program.wrap_top),
            "{program}"
        );
    }
}

#[test]
fn relocation() {
    let hang = code! { x = 20; while { dec(x) } {} irq_set(1); loop {} };
    let moved = hang.relocated_by_words(3);
    assert_eq!(
        moved.instructions,
        Listing::from_text("nop\nnop\nnop\nset x, 20\nl: jmp x-- l\nirq 1\nh: jmp h").assemble()
            .unwrap()
            .instructions[3..]
    );
    assert_eq!((moved.wrap_bottom, moved.wrap_top, moved.origin), (6, 6, 3));
}

#[test]
#[should_panic(expected = "`set(pins, level)`: set value must be at most 31, got 32")]
fn build_time_values_are_checked() {
    let level = 32;
    code! { set(pins, level); };
}

#[test]
#[should_panic(expected = "this jump needs a side value")]
fn generated_jumps_need_a_side_too() {
    code! { side_set = 1; nop().side(0); loop { nop().side(1); if jmp_pin() { break; } } nop().side(0); };
}

#[test]
#[should_panic(expected = "instruction memory holds 256")]
fn programs_must_fit() {
    code! { for _ in 0..257 { nop(); } };
}

#[test]
fn jumps_stay_in_their_page() {
    // A jump at word 40 back to word 0 would leave its 32-word page.
    let mut b = ferisc::Builder::new(0);
    let top = b.here();
    for _ in 0..40 {
        b.nop();
    }
    b.jmp(ferisc::isa::Cond::XDec, top);
    b.nop();
    let error = b.finish().unwrap_err();
    assert!(
        error.to_string().contains("leaves the 32-word page"),
        "{error}"
    );
    // Within page 1 the target field holds the offset in the page.
    let program = code! { for _ in 0..33 { nop(); } x = 3; while { dec(x) } {} irq_set(1); };
    assert_eq!(
        program.instructions[34],
        Listing::from_text("jmp x-- 2").assemble().unwrap().instructions[0],
        "{program}"
    );
    // Relocation keeps each target in its jump's page.
    assert_eq!(
        program.relocated_by_words(8).instructions[34],
        program.instructions[34] + 8
    );
}

/// The same layout as the `compile_fail` examples of the docs, within one
/// page: parameters that only fill operands leave it checkable, and it builds.
#[program(side_set = 1)]
fn counted_within_a_page(count: u8, delay: u8) {
    loop {
        set(x, count).side(0);
        while dec(x).side(0) {
            for _ in 0..20 {
                nop().side(1).delay(delay);
            }
        }
    }
}

/// A parameter sets the length: the macro cannot check the layout, and
/// building the program does.
#[program]
fn counted_with_a_length(len: usize) {
    loop {
        x = 3;
        while dec(x) {
            for _ in 0..len {
                nop();
            }
        }
    }
}

#[test]
fn operands_from_parameters_keep_the_compile_time_check() {
    // `set`, the jump to the test, the body and `jmp x--`.
    assert_eq!(counted_within_a_page(3, 1).len(), 23);
    assert_eq!(counted_with_a_length(20).len(), 23);
}

#[test]
#[should_panic(expected = "leaves the 32-word page")]
fn layouts_from_parameters_are_checked_when_built() {
    counted_with_a_length(40);
}

#[test]
fn place_pads_to_an_address() {
    // The `if` loses a jump in the clean-ups: padding is counted afterwards.
    let program = code! {
        x = 1;
        if x != 0 {
            irq_set(0);
        }
        place(8);
        y = 2;
        pc = y;
    };
    assert_eq!(program.instructions[8], instr!(y = 2), "{program}");
    assert_eq!(program.len(), 10);
    let nop = instr!(nop());
    assert!(
        program.instructions[3..8].iter().all(|&word| word == nop),
        "{program}"
    );
    // Padding keeps the side-set value of the instruction before it.
    let program = code! { side_set = 1; set(pins, 0).side(1); place(3); nop().side(0); };
    assert_eq!(
        program.instructions[1..3],
        [instr!(side_set = 1; nop().side(1)); 2],
        "{program}"
    );
}

#[test]
fn place_starts_a_page() {
    // A table on page 1, reached by running off the end of page 0.
    let program = code! {
        place(32);
        'a: {
            'b: {
                for _ in 0..4 {
                    break 'a;
                }
            }
            nop();
        }
        loop {}
    };
    assert_eq!(program.len(), 38);
    // 37 is word 5 of page 1.
    assert_eq!(
        program.instructions[32..36],
        [Listing::from_text("jmp 5").assemble().unwrap().instructions[0]; 4],
        "{program}"
    );
}

#[test]
#[should_panic(expected = "place(1): the code before it already takes 2 words")]
fn place_cannot_go_back() {
    code! { nop(); nop(); place(1); nop(); };
}

#[test]
#[should_panic(expected = "cannot move")]
fn computed_jumps_do_not_relocate() {
    code! { pull(); shift_out(pc, 8); }.relocated_by_words(4);
}
