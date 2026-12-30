//! The options.

use super::sandbox_choice::SandboxChoice;
use std::path::PathBuf;
use std::time::Duration;

/// What the command line asks for, with the defaults for the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// `address:port`.
    pub listen: String,
    /// The page.
    pub dist: PathBuf,
    /// Worker crates and vendored dependencies.
    pub data: PathBuf,
    /// The ferisc repository.
    pub repo: PathBuf,
    pub worker_count: usize,
    pub sandbox: SandboxChoice,
    pub build_timeout: Duration,
    pub run_timeout: Duration,
}

impl Options {
    /// `None` when an option is unknown, or its value is missing or does not
    /// read.
    pub fn from_arguments(arguments: impl IntoIterator<Item = String>) -> Option<Self> {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut options = Options {
            listen: "127.0.0.1:8080".to_string(),
            dist: PathBuf::new(),
            data: PathBuf::new(),
            repo: source.canonicalize().unwrap_or(source),
            worker_count: 2,
            sandbox: SandboxChoice::Auto,
            build_timeout: Duration::from_secs(120),
            run_timeout: Duration::from_secs(10),
        };
        let (mut dist, mut data) = (None, None);
        let mut arguments = arguments.into_iter();
        while let Some(name) = arguments.next() {
            // An unknown option is one whatever follows it.
            let value = arguments.next()?;
            match name.as_str() {
                "--listen" => options.listen = value,
                "--dist" => dist = Some(PathBuf::from(value)),
                "--data" => data = Some(PathBuf::from(value)),
                "--repo" => options.repo = PathBuf::from(value),
                "--workers" => options.worker_count = value.parse::<usize>().ok()?.max(1),
                "--sandbox" => options.sandbox = SandboxChoice::from_name(&value)?,
                "--build-timeout" => options.build_timeout = seconds(&value)?,
                "--run-timeout" => options.run_timeout = seconds(&value)?,
                _ => return None,
            }
        }
        options.dist = dist.unwrap_or_else(|| options.repo.join("web/dist"));
        options.data = data.unwrap_or_else(|| options.repo.join("web/server/data"));
        Some(options)
    }
}

fn seconds(value: &str) -> Option<Duration> {
    value.parse().ok().map(Duration::from_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(arguments: &str) -> Option<Options> {
        Options::from_arguments(arguments.split_whitespace().map(str::to_string))
    }

    #[test]
    fn every_option_is_read() {
        let options = read(
            "--listen 0.0.0.0:80 --dist /page --data /data --repo /repo --workers 4 \
             --sandbox none --build-timeout 30 --run-timeout 3",
        );
        let expected = Options {
            listen: "0.0.0.0:80".to_string(),
            dist: "/page".into(),
            data: "/data".into(),
            repo: "/repo".into(),
            worker_count: 4,
            sandbox: SandboxChoice::None,
            build_timeout: Duration::from_secs(30),
            run_timeout: Duration::from_secs(3),
        };
        assert_eq!(options, Some(expected));
    }

    #[test]
    fn the_page_and_the_data_are_in_the_repository() {
        let options = read("--repo /repo").expect("it reads");
        assert_eq!(options.dist, PathBuf::from("/repo/web/dist"));
        assert_eq!(options.data, PathBuf::from("/repo/web/server/data"));
    }

    #[test]
    fn there_is_a_worker_at_least() {
        assert_eq!(
            read("--workers 0").map(|options| options.worker_count),
            Some(1)
        );
    }

    #[test]
    fn what_does_not_read_is_refused() {
        for arguments in [
            "--port 80",
            "--help",
            "--listen",
            "--workers two",
            "--sandbox jail",
            "--run-timeout -1",
        ] {
            assert_eq!(read(arguments), None, "{arguments}");
        }
    }
}
