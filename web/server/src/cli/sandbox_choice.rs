//! `--sandbox`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxChoice {
    /// bubblewrap when it works here, else none.
    Auto,
    Bwrap,
    None,
}

impl SandboxChoice {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "auto" => Some(SandboxChoice::Auto),
            "bwrap" => Some(SandboxChoice::Bwrap),
            "none" => Some(SandboxChoice::None),
            _ => None,
        }
    }
}
