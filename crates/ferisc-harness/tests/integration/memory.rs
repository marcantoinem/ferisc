//! Reset, and the program memories.

use crate::bench::*;

#[test]
fn reset_state_and_id() -> TestResult {
    Harness::with_chip(|mut h| {
        assert_eq!(h.uio_oe(), 0, "all bidirectional pins start as inputs");
        assert_eq!(h.uio_out(), 0);
        assert_eq!(h.uo(), 0);
        assert_eq!(h.read(Reg::ID), Chip::ID);
        assert_eq!(h.read(Reg::CTRL), 0);
        assert_eq!(h.read(Reg::execctrl(2)), 31 << 8, "wrap_top resets to 31");
        assert_eq!(h.read(Reg::shiftctrl(3)), 0b1100, "both shifts right");
        // Every FIFO empty.
        assert_eq!(h.read(Reg::FSTAT), 0x0F00_0F00);
    })
}

#[test]
fn program_memory_roundtrip() -> TestResult {
    Harness::with_chip(|mut h| {
        let words: Vec<u32> = (0..32u32).map(|i| (i * 0x1357 + 0x2468) & 0xFFFF).collect();
        h.write_burst(0, &words);
        assert_eq!(h.read_burst(0, 32), words);
        // Configuration registers keep only their defined bits.
        h.write(Reg::pinctrl(1), 0xFFFF_FFFF);
        assert_eq!(h.read(Reg::pinctrl(1)), 0x0F7F_FFFF);
        h.write(Reg::clkdiv(0), 0x1234_5678);
        assert_eq!(h.read(Reg::clkdiv(0)), 0x34_5678);
    })
}

#[test]
fn program_memory_per_state_machine() -> TestResult {
    Harness::with_chip(|mut h| {
        assert_eq!(h.read(Reg::IMEM_PAGE), 0xF0, "page 0 of every memory");
        // Page 0 of SM0 and SM1 differ; page 5 of SM2.
        let a: Vec<u32> = (0..32u32).map(|i| 0x1000 + i).collect();
        let b: Vec<u32> = (0..32u32).map(|i| 0x2000 + i).collect();
        let c: Vec<u32> = (0..32u32).map(|i| 0x3000 + i).collect();
        h.write_burst(0, &a);
        h.write(Reg::IMEM_PAGE, 0x20);
        h.write_burst(0, &b);
        h.write(Reg::IMEM_PAGE, 0x45);
        h.write_burst(0, &c);
        h.write(Reg::IMEM_PAGE, 0x10);
        assert_eq!(h.read_burst(0, 32), a);
        h.write(Reg::IMEM_PAGE, 0x20);
        assert_eq!(h.read_burst(0, 32), b);
        h.write(Reg::IMEM_PAGE, 0x45);
        assert_eq!(h.read_burst(0, 32), c);
        // Reads come from the lowest selected memory.
        h.write(Reg::IMEM_PAGE, 0xC0);
        assert_eq!(h.read_burst(0, 32), a, "SM2 page 0 got the broadcast");
        assert_eq!(h.read(Reg::IMEM_PAGE), 0xC0);
    })
}

#[test]
fn long_program_and_far_jumps() -> TestResult {
    // SM0 runs code past word 31: a counted loop in page 1 sets GPIO 8, then
    // `out pc, 8` jumps to word 100 (page 3), which clears it and waits.
    let program = code! {
        set_count = 1;
        x = 3;
        for _ in 1..36 {
            nop();
        }
        while { dec(x) } {} // word 36
        set(pins, 1);
        pull();
        shift_out(pc, 8);
        for _ in 40..100 {
            nop();
        }
        set(pins, 0); // word 100
        loop {}
    };
    assert_eq!(program.len(), 102);
    assert_eq!(program.instructions[100], instr!(set(pins, 0)));
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(
            0,
            &program,
            SmSetup {
                pins: Pins {
                    set_base: 8,
                    ..Pins::default()
                },
                ..SmSetup::default()
            },
        );
        h.enable(1);
        h.ticks(100);
        assert_eq!(h.uo() & 1, 1, "reached the code in page 1");
        assert_eq!(h.read(Reg::pc(0)), 38, "waiting on pull");
        h.write(Reg::txf(0), 100);
        h.ticks(10);
        assert_eq!(h.uo() & 1, 0, "cleared by the code at word 100");
        assert_eq!(h.read(Reg::pc(0)), 101);
    })
}

#[test]
fn host_access_to_a_running_memory() -> TestResult {
    // An echo loop keeps working while the host reads and rewrites its memory.
    let program = echo();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup::default());
        h.enable(1);
        let words: Vec<u32> = program.instructions.iter().map(|&i| u32::from(i)).collect();
        for w in 0..12u32 {
            h.write(Reg::txf(0), w);
            assert_eq!(h.read_burst(0, 3), words);
            h.write_burst(0, &words);
            assert_eq!(h.read(Reg::rxf(0)), w);
        }
    })
}
