//! What every module starts from: the programs, a chip on its harness,
//! and the community decoders.

pub(crate) use ferisc::config::Pins;
pub(crate) use ferisc::{instr, programs};
pub(crate) use ferisc_harness::{Chip, Harness, JoybusPad, Probe, Reg, Sigrok, SmSetup};
pub(crate) use std::cell::RefCell;
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::process::Command;
pub(crate) use std::rc::Rc;
pub(crate) use std::sync::OnceLock;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The fetched decoders, fetching them on first use.
pub(crate) fn decoders() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let dir = std::env::var_os("OUTSIDE_DECODERS")
            .map_or_else(|| root.join("software/target/outside-decoders"), PathBuf::from);
        if !dir.join("pdm/pd.py").exists() {
            let status = Command::new("bash")
                .arg(root.join("chip/harness/outside_decoders.sh"))
                .env("OUT", &dir)
                .status()
                .expect("chip/harness/outside_decoders.sh");
            assert!(status.success(), "fetching the outside decoders");
        }
        dir
    })
}

/// [`Sigrok::decode_with`] the outside decoders.
pub(crate) fn judge(name: &str, samples: &[u16], samplerate: u64, stack: &str, annotations: &str) -> Vec<String> {
    Sigrok::decode_with(decoders(), name, samples, samplerate, stack, annotations)
}
