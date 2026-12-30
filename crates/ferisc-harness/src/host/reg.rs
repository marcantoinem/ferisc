//! The register map of the host port.

/// Address of a register, as docs/host-interface.md names it. Those with a
/// parameter exist once per state machine, 0 to 3. A plain address below 32
/// is a word of the program memory page in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg {
    pub address: u8,
}

impl Reg {
    pub const CTRL: Reg = Reg { address: 0x20 };
    pub const FSTAT: Reg = Reg { address: 0x21 };
    pub const IRQ: Reg = Reg { address: 0x22 };
    pub const IRQ_FORCE: Reg = Reg { address: 0x23 };
    pub const PADOUT: Reg = Reg { address: 0x24 };
    pub const PADIN: Reg = Reg { address: 0x25 };
    pub const ID: Reg = Reg { address: 0x26 };
    /// Sticky FIFO events, write 1 to clear: `[3:0]` host read an empty RX
    /// FIFO, `[11:8]` RX stall or drop, `[19:16]` host write to a full TX
    /// FIFO, `[27:24]` TX stall.
    pub const FDEBUG: Reg = Reg { address: 0x27 };
    /// `[2:0]` page of 32 words seen at 0..31, `[7:4]` state machines.
    pub const IMEM_PAGE: Reg = Reg { address: 0x4C };
    pub const HOST_CFG: Reg = Reg { address: 0x4D };
    /// The shared clock.
    pub const TIME: Reg = Reg { address: 0x4E };

    pub const fn txf(sm: u8) -> Reg {
        Reg { address: 0x28 + sm }
    }

    pub const fn rxf(sm: u8) -> Reg {
        Reg { address: 0x2C + sm }
    }

    pub const fn clkdiv(sm: u8) -> Reg {
        Reg {
            address: 0x30 + 4 * sm,
        }
    }

    pub const fn execctrl(sm: u8) -> Reg {
        Reg {
            address: 0x31 + 4 * sm,
        }
    }

    pub const fn shiftctrl(sm: u8) -> Reg {
        Reg {
            address: 0x32 + 4 * sm,
        }
    }

    pub const fn pinctrl(sm: u8) -> Reg {
        Reg {
            address: 0x33 + 4 * sm,
        }
    }

    pub const fn pc(sm: u8) -> Reg {
        Reg { address: 0x40 + sm }
    }

    pub const fn exec(sm: u8) -> Reg {
        Reg { address: 0x44 + sm }
    }

    pub const fn codectrl(sm: u8) -> Reg {
        Reg { address: 0x48 + sm }
    }

    /// Polynomial of the 32-bit CRC, IEEE 802.3 after reset.
    pub const fn crcpoly(sm: u8) -> Reg {
        Reg { address: 0x50 + sm }
    }
}

impl From<u8> for Reg {
    fn from(address: u8) -> Self {
        Reg { address }
    }
}
