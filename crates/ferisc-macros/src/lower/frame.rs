//! Where `break` and `continue` go.

use proc_macro2::Ident;
use syn::{Error, Expr, Label, Lifetime};

/// What a `break` or a `continue` can leave.
pub enum FrameKind {
    /// A labeled block, which only takes `break`.
    Block { end: Ident },
    /// A loop of jumps, with the target of its `continue`.
    Loop { end: Ident, next: Ident },
    /// A loop unrolled by Rust at build time.
    Unrolled,
}

/// A loop or a labeled block being compiled.
pub struct Frame {
    pub name: Option<String>,
    pub kind: FrameKind,
}

impl Frame {
    pub fn from_label(label: Option<&Label>, kind: FrameKind) -> Self {
        Frame {
            name: label.map(|label| label.name.ident.to_string()),
            kind,
        }
    }

    /// Whether a jump with this label, or none, is about this frame.
    pub fn is_named(&self, label: Option<&Lifetime>) -> bool {
        match label {
            Some(label) => self.name.as_deref() == Some(&label.ident.to_string()),
            // Without a label, blocks are transparent.
            None => !matches!(self.kind, FrameKind::Block { .. }),
        }
    }

    /// Where the `break` at `at` goes.
    pub fn break_target(&self, at: &Expr) -> syn::Result<Ident> {
        match &self.kind {
            FrameKind::Block { end } | FrameKind::Loop { end, .. } => Ok(end.clone()),
            FrameKind::Unrolled => Err(unrolled(at, "break")),
        }
    }

    /// Where the `continue` at `at` goes.
    pub fn continue_target(&self, at: &Expr) -> syn::Result<Ident> {
        match &self.kind {
            FrameKind::Loop { next, .. } => Ok(next.clone()),
            FrameKind::Unrolled => Err(unrolled(at, "continue")),
            FrameKind::Block { .. } => Err(Error::new_spanned(
                at,
                "`continue` needs a loop, this label names a block",
            )),
        }
    }
}

fn unrolled(at: &Expr, keyword: &str) -> Error {
    Error::new_spanned(
        at,
        format!("`{keyword}` cannot target a loop that is unrolled at build time"),
    )
}
