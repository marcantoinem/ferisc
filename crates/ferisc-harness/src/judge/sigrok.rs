//! sigrok's protocol decoders.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `sigrok-cli` and libsigrokdecode, from `nix develop .#sim`.
///
/// A recording is a [`capture`](crate::Harness::capture); its sample rate is
/// the one that turns the test's step rate into the protocol's real one, so
/// the decoders check the timing too. A decoder stack and an annotation
/// filter are written as for `sigrok-cli -P` and `-A`.
///
/// # Assumptions
///
/// - `sigrok-cli` is on the path.
/// - No two decodings with the same `name` run at once.
///
/// # Guarantees
///
/// - The recording stays in `target/tmp/`, under `name`.
/// - With `SIGROK_SHOW` set, what the decoders wrote is printed.
pub struct Sigrok;

impl Sigrok {
    /// The text of the annotations, in order.
    ///
    /// # Panics
    ///
    /// When `sigrok-cli` or a decoder fails.
    pub fn decode(
        name: &str,
        samples: &[u16],
        samplerate: u64,
        stack: &str,
        annotations: &str,
    ) -> Vec<String> {
        let (text, errors) = Self::annotate(name, samples, samplerate, stack, annotations);
        Self::check_finished(&errors);
        text
    }

    /// As [`decode`](Self::decode), for a decoder that stops with an error
    /// of its own part of the way: the annotations before that.
    ///
    /// # Panics
    ///
    /// When `sigrok-cli` fails.
    pub fn decode_until_error(
        name: &str,
        samples: &[u16],
        samplerate: u64,
        stack: &str,
        annotations: &str,
    ) -> Vec<String> {
        Self::annotate(name, samples, samplerate, stack, annotations).0
    }

    /// As [`decode`](Self::decode), with the decoders of the folder
    /// `decoders` besides sigrok's own. `stack` starts with one of them, and
    /// only its annotations count: some also print to standard output.
    ///
    /// # Panics
    ///
    /// As [`decode`](Self::decode).
    pub fn decode_with(
        decoders: &Path,
        name: &str,
        samples: &[u16],
        samplerate: u64,
        stack: &str,
        annotations: &str,
    ) -> Vec<String> {
        // Through a session file: some of these decoders read the sample
        // rate when they start, which a raw input only gives them later.
        let file = Self::save("outside", name, samples);
        let session = file.with_extension("sr");
        Self::run(
            Self::read_raw(&file, samplerate).arg("-o").arg(&session),
            name,
        );
        let mut command = Command::new("sigrok-cli");
        command
            .env("SIGROKDECODE_DIR", decoders)
            .env("PYTHONIOENCODING", "utf-8")
            // SciPy for the PDM decoder, from `nix develop .#sim`.
            .envs(std::env::var_os("SIGROK_SCIPY").map(|scipy| ("PYTHONPATH", scipy)))
            .arg("-i")
            .arg(&session)
            .args(["-P", stack, "-A", annotations]);
        let decoder = stack.split(':').next().unwrap_or_default();
        let (text, errors) = Self::run(&mut command, name);
        Self::check_finished(&errors);
        text.lines()
            .filter_map(|line| {
                line.strip_prefix(decoder)?
                    .strip_prefix('-')?
                    .split_once(": ")
            })
            .map(|(_, text)| text.to_string())
            .collect()
    }
}

impl Sigrok {
    /// The text of the annotations, and what the decoders complained of.
    fn annotate(
        name: &str,
        samples: &[u16],
        samplerate: u64,
        stack: &str,
        annotations: &str,
    ) -> (Vec<String>, String) {
        let file = Self::save("sigrok", name, samples);
        let mut command = Self::read_raw(&file, samplerate);
        let (text, errors) = Self::run(command.args(["-P", stack, "-A", annotations]), name);
        let text = text
            .lines()
            .map(|line| line.split_once(": ").map_or(line, |(_, text)| text))
            .map(str::to_string)
            .collect();
        (text, errors)
    }

    /// `sigrok-cli` succeeds even when a decoder stopped with an error.
    fn check_finished(errors: &str) {
        assert!(
            !errors.contains("Traceback"),
            "the decoder failed: {errors}"
        );
    }

    /// Writes a recording as raw 16-channel samples.
    fn save(folder: &str, name: &str, samples: &[u16]) -> PathBuf {
        let folder = Self::target_tmp().join(folder);
        std::fs::create_dir_all(&folder).expect("a folder for the recordings");
        let file = folder.join(format!("{name}.bin"));
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        std::fs::write(&file, bytes).expect("a file for the recording");
        file
    }

    /// `target/tmp`, from the path of the test: `target/<profile>/deps/<test>`.
    fn target_tmp() -> PathBuf {
        let test = std::env::current_exe().expect("the path of the test");
        let target = test.ancestors().nth(3).expect("the test is in target/");
        target.join("tmp")
    }

    fn read_raw(file: &Path, samplerate: u64) -> Command {
        let mut command = Command::new("sigrok-cli");
        let format = format!("binary:numchannels=16:samplerate={samplerate}");
        command.args(["-I", &format, "-i"]).arg(file);
        command
    }

    /// What `command` writes to standard output and to standard error.
    fn run(command: &mut Command, name: &str) -> (String, String) {
        let output = command
            .output()
            .expect("sigrok-cli: run the tests in `nix develop .#sim`");
        let errors = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "sigrok-cli: {errors}");
        let text = String::from_utf8(output.stdout).expect("UTF-8 annotations");
        if std::env::var_os("SIGROK_SHOW").is_some() {
            println!("{name}:\n{text}");
        }
        (text, errors)
    }
}
