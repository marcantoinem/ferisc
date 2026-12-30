//! Which state machines run the program.

/// The two state machines of a pair, and which of them still count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Copies {
    pub main: u8,
    pub spare: u8,
    /// One bit per state machine.
    pub alive: u8,
}

impl Copies {
    pub fn new(main: u8, spare: u8) -> Self {
        assert!(
            main < 4 && spare < 4 && main != spare,
            "two different state machines"
        );
        Copies {
            main,
            spare,
            alive: 1 << main | 1 << spare,
        }
    }

    /// One bit for each copy, alive or not.
    pub fn both(self) -> u8 {
        1 << self.main | 1 << self.spare
    }

    /// Both copies alive.
    pub fn joined(self) -> Self {
        Copies {
            alive: self.both(),
            ..self
        }
    }

    /// Only `sm` alive.
    pub fn alone(self, sm: u8) -> Self {
        Copies {
            alive: 1 << sm,
            ..self
        }
    }

    /// The copies without `sm`.
    pub fn without(self, sm: u8) -> Self {
        assert!(self.both() >> sm & 1 == 1, "SM{sm} is not a copy");
        assert!(self.alive != 1 << sm, "SM{sm} is the last copy");
        self.alone(self.other(sm))
    }

    /// The copy that is not `sm`.
    pub fn other(self, sm: u8) -> u8 {
        match sm == self.main {
            true => self.spare,
            false => self.main,
        }
    }

    /// The copy that no longer counts.
    pub fn retired(self) -> u8 {
        assert_ne!(self.alive, self.both(), "no copy is retired");
        self.other(self.alive.trailing_zeros() as u8)
    }

    /// The copies alive, the main one first.
    pub fn alive_sms(self) -> impl Iterator<Item = u8> {
        [self.main, self.spare]
            .into_iter()
            .filter(move |sm| self.alive >> sm & 1 == 1)
    }

    /// Whether the FIFO flags of both copies agree in this value of `FSTAT`.
    pub fn agree_in(self, fstat: u32) -> bool {
        let flags = |sm: u8| fstat >> sm & 0x0101_0101;
        flags(self.main) == flags(self.spare)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retiring_a_copy_leaves_the_other() {
        let copies = Copies::new(2, 1).without(2);
        assert_eq!(copies.alive_sms().collect::<Vec<_>>(), [1]);
        assert_eq!(copies.retired(), 2);
        assert_eq!(copies.joined(), Copies::new(2, 1));
    }

    #[test]
    #[should_panic(expected = "SM1 is the last copy")]
    fn the_last_copy_stays() {
        let _ = Copies::new(0, 1).without(0).without(1);
    }

    #[test]
    #[should_panic(expected = "SM3 is not a copy")]
    fn another_state_machine_is_not_retired() {
        let _ = Copies::new(0, 1).without(3);
    }

    #[test]
    #[should_panic(expected = "no copy is retired")]
    fn two_running_copies_have_none_to_load() {
        Copies::new(0, 1).retired();
    }

    #[test]
    #[should_panic(expected = "two different state machines")]
    fn a_state_machine_is_not_its_own_spare() {
        Copies::new(1, 1);
    }
}
