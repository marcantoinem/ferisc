//! A program cut into the writes that load it.

use ferisc::Program;

/// Instructions that one burst writes: consecutive words of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImemBurst {
    pub page: u32,
    /// Word of the page where the burst starts.
    pub offset: u8,
    pub words: Vec<u32>,
}

impl ImemBurst {
    /// Words of the program memory seen at once through the host port.
    const PAGE_WORDS: usize = 32;

    /// The bursts that load `program` at its origin, in address order.
    pub fn from_program(program: &Program) -> Vec<Self> {
        let mut bursts: Vec<Self> = Vec::new();
        for (word, address) in program
            .instructions
            .iter()
            .zip(usize::from(program.origin)..)
        {
            let burst = Self::from_word(u32::from(*word), address);
            match bursts.last_mut() {
                Some(last) if last.page == burst.page => last.words.extend(burst.words),
                _ => bursts.push(burst),
            }
        }
        bursts
    }
}

impl ImemBurst {
    fn from_word(word: u32, address: usize) -> Self {
        ImemBurst {
            page: (address / Self::PAGE_WORDS) as u32,
            offset: (address % Self::PAGE_WORDS) as u8,
            words: vec![word],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferisc::Builder;

    fn nops_from(origin: u8, count: usize) -> Program {
        let mut builder = Builder::new(0);
        builder.place(origin);
        (0..count).for_each(|_| drop(builder.nop()));
        builder.finish().expect("a program")
    }

    #[test]
    fn a_program_splits_at_the_page_boundaries() {
        let words = nops_from(0, 70);
        let bursts = ImemBurst::from_program(&words);
        let shapes: Vec<_> = bursts
            .iter()
            .map(|b| (b.page, b.offset, b.words.len()))
            .collect();
        assert_eq!(shapes, [(0, 0, 32), (1, 0, 32), (2, 0, 6)]);
    }
}
