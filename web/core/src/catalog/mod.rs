//! What the page offers: decoders and devices, with their parameters.

#[allow(clippy::module_inception)] // `Catalog` is what the module is about
mod catalog;
mod param;

pub use catalog::Catalog;
