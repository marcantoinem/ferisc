//! State machine settings. A program carries the ones it depends on in its
//! [`Config`] (shift directions, pin group sizes, line coder), set with the
//! options of `#[program(...)]`. The host adds the ones that depend on the
//! board, [`Pins`], and the clock divider; [`Program::registers`] gives the
//! values of the control registers.
//!
//! [`Program::registers`]: crate::Program::registers

/// How a state machine shifts (`SHIFTCTRL`). The default is the reset value:
/// both directions right, no autopush or autopull, thresholds 32.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shift {
    /// Push ISR to the RX FIFO once `push_threshold` bits have been shifted in.
    pub autopush: bool,
    /// Refill OSR from the TX FIFO once `pull_threshold` bits have been shifted out.
    pub autopull: bool,
    /// ISR shifts right: data enters at the top.
    pub in_right: bool,
    /// OSR shifts right: the least significant bit goes out first.
    pub out_right: bool,
    /// 1 to 32.
    pub push_threshold: u8,
    /// 1 to 32.
    pub pull_threshold: u8,
    /// FIFO link: the TX FIFO takes its words from the RX FIFO of this state
    /// machine (0 to 3, its own included) instead of the host.
    pub tx_link: Option<u8>,
}

impl Default for Shift {
    fn default() -> Self {
        Shift {
            autopush: false,
            autopull: false,
            in_right: true,
            out_right: true,
            push_threshold: 32,
            pull_threshold: 32,
            tx_link: None,
        }
    }
}

impl Shift {
    pub fn shiftctrl(self) -> u32 {
        u32::from(self.autopush)
            | u32::from(self.autopull) << 1
            | u32::from(self.in_right) << 2
            | u32::from(self.out_right) << 3
            | self
                .tx_link
                .map_or(0, |source| 1 << 4 | u32::from(source & 3) << 5)
            | u32::from(self.push_threshold & 31) << 8
            | u32::from(self.pull_threshold & 31) << 16
    }
}

/// Line coder of one state machine (`CODECTRL`), off by default. See the
/// line coder section of `docs/architecture.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Coder {
    /// `out pins` sends coded bits.
    pub tx: bool,
    /// `in pins` receives coded bits.
    pub rx: bool,
    /// A zero toggles the line, a one keeps it.
    pub nrzi: bool,
    /// Stuff after a run of ones instead of a run of equal levels.
    pub stuff_ones: bool,
    /// Move the next sample to mid-period on every edge of the RX pin.
    pub resync: bool,
    /// Manchester code (IEEE 802.3): `bit_steps` is then half a bit period.
    pub manchester: bool,
    /// Run length that calls for a stuff bit, 0 for no stuffing (at most 7).
    pub stuff_len: u8,
    /// Bit period in state machine steps, 1 to 32.
    pub bit_steps: u8,
    /// CRC polynomial of up to 16 bits, top-aligned in 16 bits, without its
    /// leading term: the top half of `CRCPOLY`.
    pub crc_poly: u16,
    /// CRC of up to 32 bits instead of `crc_poly`, with the polynomial
    /// `crc_poly32`.
    pub crc32: bool,
    /// Polynomial of the CRC with `crc32`, top-aligned in 32 bits, without
    /// its leading term: CRC-32C is 0x1EDC6F41, CRC-17 of CAN FD
    /// 0x1685B << 15. 0 stands for the CRC-32 of IEEE 802.3 (0x04C11DB7).
    pub crc_poly32: u32,
}

impl Coder {
    pub fn codectrl(self) -> u32 {
        u32::from(self.tx)
            | u32::from(self.rx) << 1
            | u32::from(self.nrzi) << 2
            | u32::from(self.stuff_ones) << 3
            | u32::from(self.stuff_len & 7) << 4
            | u32::from(self.resync) << 7
            | u32::from((self.bit_steps.max(1) - 1) & 31) << 8
            | u32::from(self.manchester) << 13
    }

    /// Value of `CRCPOLY`: the polynomial of the CRC, of any width up to 32
    /// bits, top-aligned.
    pub fn crcpoly(self) -> u32 {
        if !self.crc32 {
            u32::from(self.crc_poly) << 16
        } else if self.crc_poly32 == 0 {
            CRC32_IEEE
        } else {
            self.crc_poly32
        }
    }
}

/// Polynomial of the CRC-32 of IEEE 802.3, the reset value of `CRCPOLY`.
pub const CRC32_IEEE: u32 = 0x04C1_1DB7;

/// `CLKDIV` for one step at `step_hz` with a system clock of `clk_hz`: the
/// step period, `clk_hz / step_hz` cycles rounded to 1/256 of a cycle, goes
/// in as `[15:0]` = whole cycles - 1 and `[23:16]` = the fraction. Steps then
/// come every `[15:0] + 1` or `[15:0] + 2` cycles, at the right rate on
/// average. `None` when the period is under one cycle or over 65,536.
pub fn clock_divider(clk_hz: u64, step_hz: u64) -> Option<u32> {
    if step_hz == 0 {
        return None;
    }
    // Period in 1/256 of a cycle, rounded to the nearest.
    let period = (u128::from(clk_hz) * 256 + u128::from(step_hz) / 2) / u128::from(step_hz);
    let whole = period >> 8;
    if !(1..=65_536).contains(&whole) {
        return None;
    }
    Some(((whole - 1) as u32) | ((period & 255) as u32) << 16)
}

/// What a program expects of its state machine besides its code. The side-set
/// width is [`Program::side_count`](crate::Program::side_count).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Config {
    pub shift: Shift,
    pub coder: Coder,
    /// Pins in the OUT group, 0 to 16.
    pub out_count: u8,
    /// Pins in the SET group, 0 to 5.
    pub set_count: u8,
    /// `jmp pin` tests this IRQ flag, 0 to 7, instead of a GPIO, and a
    /// taken jump clears it.
    pub jmp_irq: Option<u8>,
    /// A `wait` that stalls counts X down once per step and gives up when X
    /// is 0: `jmp(!x, ...)` right after it catches the timeout.
    pub wait_timeout: bool,
}

impl Config {
    /// What does not fit the registers, one message per problem.
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut check = |ok: bool, message: &str| {
            if !ok {
                problems.push(message.to_string());
            }
        };
        let shift = &self.shift;
        check(
            (1..=32).contains(&shift.push_threshold),
            "shift: push_threshold must be 1 to 32",
        );
        check(
            (1..=32).contains(&shift.pull_threshold),
            "shift: pull_threshold must be 1 to 32",
        );
        check(
            shift.tx_link.is_none_or(|source| source <= 3),
            "shift: tx_link must name state machine 0 to 3",
        );
        let coder = &self.coder;
        check(coder.stuff_len <= 7, "coder: stuff_len must be at most 7");
        check(
            !(coder.tx || coder.rx) || (1..=32).contains(&coder.bit_steps),
            "coder: bit_steps must be 1 to 32",
        );
        check(self.out_count <= 16, "out_count must be at most 16");
        check(self.set_count <= 5, "set_count must be at most 5");
        check(
            self.jmp_irq.is_none_or(|flag| flag <= 7),
            "jmp_irq must be at most 7",
        );
        problems
    }
}

/// Where a program's pin groups sit on the board, and the pin that `jmp pin`
/// tests: GPIO numbers 0 to 15. Group sizes come from the program.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pins {
    pub out_base: u8,
    pub set_base: u8,
    pub side_base: u8,
    pub in_base: u8,
    pub jmp_pin: u8,
}

/// Values of one state machine's control registers, from
/// [`Program::registers`](crate::Program::registers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registers {
    pub clkdiv: u32,
    pub execctrl: u32,
    pub shiftctrl: u32,
    pub pinctrl: u32,
    pub codectrl: u32,
    pub crcpoly: u32,
}
