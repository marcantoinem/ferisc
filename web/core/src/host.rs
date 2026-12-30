//! The host, as the RP2350 of the demo board: the SPI protocol of
//! docs/host-interface.md in single mode, a port of src/harness.rs.

use crate::chip::Chip;

/// Register map (src/harness.rs, `reg`).
pub mod reg {
    pub const CTRL: u8 = 0x20;
    pub const FSTAT: u8 = 0x21;
    pub const IRQ: u8 = 0x22;
    pub const IRQ_FORCE: u8 = 0x23;
    pub const PADOUT: u8 = 0x24;
    pub const PADIN: u8 = 0x25;
    pub const ID: u8 = 0x26;
    pub const FDEBUG: u8 = 0x27;
    pub const IMEM_PAGE: u8 = 0x4C;
    pub const HOST_CFG: u8 = 0x4D;
    pub const fn txf(sm: u8) -> u8 {
        0x28 + sm
    }
    pub const fn rxf(sm: u8) -> u8 {
        0x2C + sm
    }
    pub const fn clkdiv(sm: u8) -> u8 {
        0x30 + 4 * sm
    }
    pub const fn execctrl(sm: u8) -> u8 {
        0x31 + 4 * sm
    }
    pub const fn shiftctrl(sm: u8) -> u8 {
        0x32 + 4 * sm
    }
    pub const fn pinctrl(sm: u8) -> u8 {
        0x33 + 4 * sm
    }
    pub const fn pc(sm: u8) -> u8 {
        0x40 + sm
    }
    pub const fn exec(sm: u8) -> u8 {
        0x44 + sm
    }
    pub const fn codectrl(sm: u8) -> u8 {
        0x48 + sm
    }
    pub const fn crcpoly(sm: u8) -> u8 {
        0x50 + sm
    }

    /// Registers by name, for the console: `fstat`, `clkdiv2`.
    pub fn by_name(name: &str) -> Option<u8> {
        let fixed = [
            ("ctrl", CTRL),
            ("fstat", FSTAT),
            ("irq", IRQ),
            ("irq_force", IRQ_FORCE),
            ("padout", PADOUT),
            ("padin", PADIN),
            ("id", ID),
            ("fdebug", FDEBUG),
            ("imem_page", IMEM_PAGE),
            ("host_cfg", HOST_CFG),
        ];
        if let Some(&(_, a)) = fixed.iter().find(|(n, _)| *n == name) {
            return Some(a);
        }
        type PerSm = fn(u8) -> u8;
        let indexed: [(&str, PerSm); 10] = [
            ("txf", txf),
            ("rxf", rxf),
            ("clkdiv", clkdiv),
            ("execctrl", execctrl),
            ("shiftctrl", shiftctrl),
            ("pinctrl", pinctrl),
            ("pc", pc),
            ("exec", exec),
            ("codectrl", codectrl),
            ("crcpoly", crcpoly),
        ];
        let digit = name.chars().last()?.to_digit(10)?;
        let base = &name[..name.len() - 1];
        let (_, f) = indexed.iter().find(|(n, _)| *n == base)?;
        (digit < 4).then(|| f(digit as u8))
    }
}

/// System clock half periods per SCK half period: 4 is SCK at clk / 8,
/// what the datasheet guarantees.
const HALF: usize = 4;

pub struct Host<'a, C: Chip> {
    pub chip: &'a mut C,
}

impl<C: Chip> Host<'_, C> {
    pub fn ticks(&mut self, cycles: usize) {
        for _ in 0..2 * cycles {
            self.chip.half_tick();
        }
    }

    fn pins(&mut self, sck: bool, csn: bool, mosi: u32, halves: usize) {
        self.chip.set_host(u32::from(sck) | u32::from(csn) << 1 | (mosi & 1) << 2);
        for _ in 0..halves {
            self.chip.half_tick();
        }
    }

    /// One SCK period per bit, MSB first: MOSI changes while SCK is low,
    /// MISO is sampled just before the rising edge.
    fn clock(&mut self, out: u32, edges: u32) -> u32 {
        let mut input = 0u32;
        for n in (0..edges).rev() {
            let bit = if n < 32 { out >> n & 1 } else { 0 };
            self.pins(false, false, bit, HALF);
            input = input << 1 | self.chip.miso() & 1;
            self.pins(true, false, bit, HALF);
        }
        input
    }

    pub fn transaction(&mut self, write: bool, addr: u8, words: &[u32]) -> Vec<u32> {
        self.pins(false, false, 0, HALF);
        self.clock(u32::from(write) << 7 | u32::from(addr & 0x7F), 8);
        if !write {
            self.clock(0, 8); // dummy edges
        }
        let read = words.iter().map(|&w| self.clock(w, 32)).collect();
        self.pins(false, false, 0, HALF);
        self.pins(false, true, 0, 2 * 4); // CS high for 4 cycles
        if self.chip.clk() {
            self.chip.half_tick();
        }
        read
    }

    pub fn write(&mut self, addr: u8, value: u32) {
        self.transaction(true, addr, &[value]);
    }

    pub fn read(&mut self, addr: u8) -> u32 {
        self.transaction(false, addr, &[0])[0]
    }

    /// Loads `words` at `origin` in the memories of the state machines in `mask`.
    pub fn load(&mut self, mask: u8, words: &[u32], origin: usize) {
        let mut address = origin;
        let mut rest = words;
        while !rest.is_empty() {
            let (page, offset) = (address / 32, address % 32);
            let n = rest.len().min(32 - offset);
            self.write(reg::IMEM_PAGE, u32::from(mask & 15) << 4 | page as u32);
            self.transaction(true, offset as u8, &rest[..n]);
            address += n;
            rest = &rest[n..];
        }
        self.write(reg::IMEM_PAGE, 0xF0);
    }

    pub fn exec(&mut self, sm: u8, word: u32) {
        self.write(reg::exec(sm), word);
        self.ticks(4);
    }

    /// CTRL: restart the state machines in `restart`, enable those in `enable`.
    pub fn control(&mut self, enable: u8, restart: u8) {
        self.write(reg::CTRL, u32::from(restart & 15) << 4 | u32::from(enable & 15));
    }

    pub fn tx_full(&mut self, sm: u8) -> bool {
        self.read(reg::FSTAT) >> (16 + sm) & 1 == 1
    }

    pub fn rx_empty(&mut self, sm: u8) -> bool {
        self.read(reg::FSTAT) >> (8 + sm) & 1 == 1
    }
}

#[cfg(test)]
mod tests {
    use super::reg;

    #[test]
    fn registers_by_name() {
        assert_eq!(reg::by_name("id"), Some(0x26));
        assert_eq!(reg::by_name("clkdiv2"), Some(0x38));
        assert_eq!(reg::by_name("crcpoly3"), Some(0x53));
        assert_eq!(reg::by_name("txf4"), None);
        assert_eq!(reg::by_name("nope"), None);
    }
}
