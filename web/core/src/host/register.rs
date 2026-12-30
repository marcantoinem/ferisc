//! The register map.

/// What selects the register of one state machine.
type PerStateMachine = fn(u8) -> Register;

const FIXED: [(&str, Register); 10] = [
    ("ctrl", Register::CTRL),
    ("fstat", Register::FSTAT),
    ("irq", Register::IRQ),
    ("irq_force", Register::IRQ_FORCE),
    ("padout", Register::PADOUT),
    ("padin", Register::PADIN),
    ("id", Register::ID),
    ("fdebug", Register::FDEBUG),
    ("imem_page", Register::IMEM_PAGE),
    ("host_cfg", Register::HOST_CFG),
];

const INDEXED: [(&str, PerStateMachine); 10] = [
    ("txf", Register::txf),
    ("rxf", Register::rxf),
    ("clkdiv", Register::clkdiv),
    ("execctrl", Register::execctrl),
    ("shiftctrl", Register::shiftctrl),
    ("pinctrl", Register::pinctrl),
    ("pc", Register::pc),
    ("exec", Register::exec),
    ("codectrl", Register::codectrl),
    ("crcpoly", Register::crcpoly),
];

/// A register of the chip, by its address (as `Register` of
/// `crates/ferisc-harness`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Register(u8);

impl Register {
    pub const CTRL: Register = Register(0x20);
    pub const FSTAT: Register = Register(0x21);
    pub const IRQ: Register = Register(0x22);
    pub const IRQ_FORCE: Register = Register(0x23);
    pub const PADOUT: Register = Register(0x24);
    pub const PADIN: Register = Register(0x25);
    pub const ID: Register = Register(0x26);
    pub const FDEBUG: Register = Register(0x27);
    pub const IMEM_PAGE: Register = Register(0x4C);
    pub const HOST_CFG: Register = Register(0x4D);

    /// A word of the memory page that `IMEM_PAGE` selects.
    pub const fn memory_word(offset: u8) -> Register {
        Register(offset)
    }

    pub const fn txf(state_machine: u8) -> Register {
        Register(0x28 + state_machine)
    }

    pub const fn rxf(state_machine: u8) -> Register {
        Register(0x2C + state_machine)
    }

    pub const fn clkdiv(state_machine: u8) -> Register {
        Register(0x30 + 4 * state_machine)
    }

    pub const fn execctrl(state_machine: u8) -> Register {
        Register(0x31 + 4 * state_machine)
    }

    pub const fn shiftctrl(state_machine: u8) -> Register {
        Register(0x32 + 4 * state_machine)
    }

    pub const fn pinctrl(state_machine: u8) -> Register {
        Register(0x33 + 4 * state_machine)
    }

    pub const fn pc(state_machine: u8) -> Register {
        Register(0x40 + state_machine)
    }

    pub const fn exec(state_machine: u8) -> Register {
        Register(0x44 + state_machine)
    }

    pub const fn codectrl(state_machine: u8) -> Register {
        Register(0x48 + state_machine)
    }

    pub const fn crcpoly(state_machine: u8) -> Register {
        Register(0x50 + state_machine)
    }

    /// An address on the SPI link, its low 7 bits.
    pub fn from_address(address: u32) -> Register {
        Register((address & 0x7F) as u8)
    }

    /// A register by its name in lower case: `fstat`, or `clkdiv2` for the
    /// one of a state machine.
    pub fn from_name(name: &str) -> Option<Register> {
        let fixed = FIXED
            .iter()
            .find(|(fixed, _)| *fixed == name)
            .map(|&(_, register)| register);
        fixed.or_else(|| indexed_register(name))
    }

    pub fn to_address(self) -> u8 {
        self.0
    }
}

fn indexed_register(name: &str) -> Option<Register> {
    let state_machine = name.chars().last()?.to_digit(10)?;
    let family = &name[..name.len() - 1];
    let (_, register) = INDEXED.iter().find(|(indexed, _)| *indexed == family)?;
    (state_machine < 4).then(|| register(state_machine as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_register_is_found_by_its_name() {
        assert_eq!(Register::from_name("id"), Some(Register::ID));
        assert_eq!(Register::from_name("clkdiv2"), Some(Register(0x38)));
        assert_eq!(Register::from_name("crcpoly3"), Some(Register(0x53)));
    }

    #[test]
    fn another_name_is_refused() {
        for name in ["", "txf", "txf4", "nope", "id0"] {
            assert_eq!(Register::from_name(name), None, "{name}");
        }
    }

    #[test]
    fn an_address_has_seven_bits() {
        assert_eq!(Register::from_address(0xA6), Register::ID);
    }
}
