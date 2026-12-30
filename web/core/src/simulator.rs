//! The entry of the page.

use crate::chip::ChipDriver;
use crate::request_router::RequestRouter;

/// A board with a chip on it, as the page drives it: one request, one
/// answer, both in JSON.
///
/// # Guarantees
///
/// - A request that does not read answers with an error and leaves the board
///   as it was.
pub struct Simulator<C: ChipDriver> {
    router: RequestRouter<C>,
}

impl<C: ChipDriver> Simulator<C> {
    pub fn new(chip: C) -> Self {
        Simulator {
            router: RequestRouter::new(chip),
        }
    }

    /// Answers one request.
    ///
    /// | `op` | request | answer |
    /// | --- | --- | --- |
    /// | `examples` | | the example setups |
    /// | `catalog` | | `{decoders, devices, help, no_server}`: what the page offers |
    /// | `assemble` | `sm`: `{program, clkdiv, pins}` | a [`BuildAnswer`](crate::BuildAnswer) |
    /// | `disassemble` | `word`, `side` | text |
    /// | `run` | `config` | the run of a setup: load, stimulus, run, checks (see `bench`) |
    /// | `console` | `text`, `breakpoint` | `{lines, clear, stopped}` |
    /// | `tx` | `sm`, `text` | console lines `{text, cls}` |
    /// | `rx` | `sm` | console lines |
    /// | `decode` | `setup`, `begin`, `end` | frames `{start, end, text, kind, value?, color?}` |
    /// | `play` | `device` | cycles the device sends for |
    /// | `late` | `built` | `{listing, address}` of the program one step late where a pin moves, or `{error}` |
    ///
    /// # Panics
    ///
    /// When a setup names a state machine over 3, or a program has a word of
    /// a reserved encoding.
    pub fn answer(&mut self, request: &[u8]) -> String {
        self.router.route(request)
    }
}
