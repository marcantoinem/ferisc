//! Line codes.

/// A line code of the generic decoder and sender: each bit lasts one bit
/// time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineCode {
    /// The level is the bit.
    Nrz,
    /// A 0 toggles the line at the start of its bit (as USB).
    Nrzi,
    /// An edge in the middle of each bit, rising for a 1 (IEEE 802.3).
    Manchester,
    /// Falling for a 1.
    ManchesterInverted,
}

impl LineCode {
    /// The names of the codes in the page.
    pub const NAMES: [&'static str; 4] = ["nrz", "nrzi", "manchester", "manchester inverted"];

    /// A code by its name; `nrz` for another name.
    pub fn from_name(name: &str) -> Self {
        match name {
            "nrzi" => LineCode::Nrzi,
            _ if !name.starts_with("manchester") => LineCode::Nrz,
            _ if name.ends_with("inverted") => LineCode::ManchesterInverted,
            _ => LineCode::Manchester,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_its_code() {
        let codes = [
            LineCode::Nrz,
            LineCode::Nrzi,
            LineCode::Manchester,
            LineCode::ManchesterInverted,
        ];
        assert_eq!(LineCode::NAMES.map(LineCode::from_name), codes);
    }

    #[test]
    fn another_name_is_nrz() {
        assert_eq!(LineCode::from_name("null"), LineCode::Nrz);
    }
}
