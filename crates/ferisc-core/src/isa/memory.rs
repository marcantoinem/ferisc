//! The size of instruction memory.

/// Words in one state machine's program memory.
pub const MEMORY_WORDS: usize = 256;
/// `jmp` reaches the 32-word page of the instruction: its target field holds
/// the address within that page.
pub const PAGE_WORDS: usize = 32;
