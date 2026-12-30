//! A program in assembler.

use super::example::Example;
use super::example_builder::ExampleBuilder;
use super::example_check::ExampleCheck;
use super::example_machine::{ExampleMachine, ExampleProgram};
use super::tx_queue::TxQueue;
use ferisc::config::Pins;

/// Builds the example `counter`.
pub struct CounterExampleBuilder;

impl ExampleBuilder for CounterExampleBuilder {
    fn build(&self) -> Example {
        Example {
            id: "counter",
            title: "Counter with the host FIFOs",
            about: "The host queues numbers in the TX FIFO of SM0; the program counts each one down \
                 on GPIO 8 to 11 and pushes it back. The check reads them back from RX FIFO 0.",
            machines: vec![ExampleMachine {
                state_machine: 0,
                program: ExampleProgram::Assembler {
                    title: "counter",
                    text: COUNTER.to_string(),
                },
                clkdiv: 0,
                pins: Pins {
                    out_base: 8,
                    ..Pins::default()
                },
                start_up: &[],
            }],
            pads: vec![],
            tx: vec![TxQueue {
                state_machine: 0,
                words: vec![5, 12, 3],
            }],
            run_cycles: 400,
            rows: vec![8, 9, 10, 11],
            decoders: vec![],
            device: None,
            checks: vec![ExampleCheck::Rx {
                state_machine: 0,
                field: "word",
                expect: "5 12 3".into(),
            }],
            experiments: vec![],
        }
    }
}

const COUNTER: &str = "\
; Counter, in assembler (the other examples are in Rust or listings): the host writes a number N to the TX FIFO, the program counts
; X from N down to 0, showing the low 4 bits of X on GPIO 8 to 11, then
; pushes N back to the RX FIFO as an acknowledgement.
.out_count 4
.wrap_target
    pull                ; wait for a word from the host: OSR = N
    mov x, osr          ; X = N
    mov isr, osr        ; keep N to send back
loop:
    mov pins, x [7]     ; OUT pins = X (low 4 bits)
    jmp x-- loop        ; jump while X != 0, then X = X - 1
    mov pins, x         ; X is 0 here
    push                ; RX FIFO <- ISR = N
.wrap
";
