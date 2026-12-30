//! What the frontend refuses while it builds a program, and why.

use crate::isa::Cond;
use crate::programs::{quadrature, sda2506, uart};
use crate::timing::{Contract, Timing, Violation};
use crate::{Builder, code, program};

#[test]
#[should_panic(expected = "set_count must be at most 5")]
fn setup_values_are_checked() {
    code! { set_count = 6; nop(); };
}

#[test]
#[should_panic(expected = "jmp_irq must be at most 7")]
fn jmp_irq_is_checked() {
    code! { jmp_irq = 8; nop(); };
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

/// A jump at word 40 back to word 0 would leave its 32-word page.
#[test]
fn jumps_cannot_leave_their_page() {
    let mut b = Builder::new(0);
    let top = b.here();
    for _ in 0..40 {
        b.nop();
    }
    b.jmp(Cond::XDec, top);
    b.nop();
    let error = b.finish().unwrap_err();
    assert!(
        error.to_string().contains("leaves the 32-word page"),
        "{error}"
    );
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
#[should_panic(expected = "leaves the 32-word page")]
fn layouts_from_parameters_are_checked_when_built() {
    counted_with_a_length(40);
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

mod broken {
    use crate::prelude::*;

    /// `uart::tx` with its data bits one step too long.
    #[program(out_count = 1, set_count = 1)]
    pub fn uart_tx_late() {
        loop {
            pull();
            set(pins, 0).delay(6);
            x = 7;
            for _ in 0..=x {
                shift_out(pins, 1).delay(7);
            }
            set(pins, 1).delay(6);
        }
    }

    /// `uart::tx` with its data bits one step too long, through a value the
    /// macro cannot follow (`black_box`): checked when built.
    #[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit]))]
    pub fn uart_tx_late_by(steps_per_bit: u8) {
        let late = std::hint::black_box(steps_per_bit);
        loop {
            pull();
            set(pins, 0).delay(steps_per_bit - 1);
            x = 7;
            for _ in 0..=x {
                shift_out(pins, 1).delay(late);
            }
            set(pins, 1).delay(steps_per_bit - 1);
        }
    }

    /// A bit whose two branches differ by a step.
    #[program(out_count = 1, set_count = 1)]
    pub fn uneven_branches() {
        loop {
            shift_out(x, 1);
            if x == 0 {
                set(pins, 0).delay(3);
            } else {
                set(pins, 1).delay(4);
            }
        }
    }
}

#[test]
fn late_edges_are_caught() {
    let t = Timing::from_program(&broken::uart_tx_late());
    assert_eq!(t.intervals, [8, 9].into(), "the data bits are 9 steps, the start and stop bits 8");
    let t = Timing::from_program(&broken::uneven_branches());
    assert!(t.intervals.len() > 1, "{:?}", t.intervals);
}

/// The loader refuses a program whose timing breaks its contract, and says
/// where: a data bit one step late, a branch one step longer than its
/// twin, a delay loop where the protocol has none.
#[test]
fn late_programs_are_refused() {
    let uart = Contract::new(&[8]);
    uart.certify(&uart::tx(8)).expect("uart::tx(8) keeps 8 steps a bit");
    let refusal = uart.certify(&broken::uart_tx_late()).expect_err("a late data bit");
    assert!(matches!(refusal.violations[..], [Violation::Interval { steps: 9, .. }]), "{refusal}");
    assert!(refusal.to_string().contains("9 steps apart"), "{refusal}");

    // Its bits are 6 steps on one branch, 8 on the other.
    let refusal = Contract::new(&[6]).certify(&broken::uneven_branches()).expect_err("uneven branches");
    assert!(matches!(refusal.violations[..], [Violation::Interval { steps: 8, .. }]), "{refusal}");

    // A busy wait counted by Y: refused unless the protocol has gaps set by data.
    let sda = sda2506::writer(4, 2);
    let contract = Contract::new(&[1, 2, 4, 22]);
    let refusal = contract.certify(&sda).expect_err("a data-set gap");
    assert!(matches!(refusal.violations[..], [Violation::DataDependent { .. }]), "{refusal}");
    contract.data_dependent().certify(&sda).expect("with data-set gaps");

    // A jump table is refused without the waiver.
    let refusal = Contract::new(&[]).certify(&quadrature::counter()).expect_err("computed jump");
    assert!(refusal.violations.iter().any(|v| matches!(v, Violation::ComputedJump { .. })), "{refusal}");
}

/// A program built with values the macro did not sweep is still checked
/// against its contract, when it is built.
#[test]
#[should_panic(expected = "breaks its timing contract")]
fn late_programs_are_refused_when_built() {
    let _ = broken::uart_tx_late_by(8);
}
