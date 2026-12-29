//! Read the results of a battle run. One run can have several test processes.
#![forbid(unsafe_code)]

mod cli;
mod history;
mod run;

pub use cli::execute;

use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub const HEADER: &str = "Battle run ";
// A saved console log can have LF or CRLF line endings.
pub const NEXT_BATCH: &str = "--- Next battle test process ---";

#[derive(Debug, Default)]
pub struct Report<'a> {
    pub passed: usize,
    pub ignored: usize,
    pub failed: BTreeSet<&'a str>,
}

impl<'a> Report<'a> {
    /// Check each complete result before combining the lists.
    pub fn read(log: &'a str) -> Result<Self> {
        let mut report = Self::default();
        for part in log.trim_start_matches('\u{feff}').split(NEXT_BATCH) {
            let mut summaries = part.lines().filter_map(|s| s.strip_prefix("test result: "));
            let summary = summaries.next().context("incomplete battle log")?;
            ensure!(summaries.next().is_none(), "use one battle run per log");
            let field = |suffix| -> Result<usize> {
                summary
                    .split(';')
                    .find_map(|s| s.trim().strip_suffix(suffix))
                    .and_then(|s| s.split_whitespace().next_back())
                    .and_then(|s| s.parse().ok())
                    .with_context(|| format!("invalid test count for{suffix}"))
            };
            let count = field(" failed")?;
            ensure!(
                summary.starts_with(if count == 0 { "ok. " } else { "FAILED. " }),
                "the result and the failure count disagree"
            );
            report.passed += field(" passed")?;
            report.ignored += field(" ignored")?;
            let previous = report.failed.len();
            let failures = part
                .lines()
                .filter_map(|s| s.strip_prefix("test ")?.strip_suffix(" ... FAILED"));
            for name in failures {
                ensure!(
                    !name.is_empty() && report.failed.insert(name),
                    "invalid or duplicate failure {name}"
                );
            }
            // The terse output format omits the names from the progress lines.
            if count != 0 && report.failed.len() == previous {
                let end = part
                    .rsplit_once("\nfailures:")
                    .context("missing failure list")?
                    .1;
                for name in end
                    .lines()
                    .take_while(|l| !l.starts_with("test result: "))
                    .filter_map(|l| l.strip_prefix("    "))
                {
                    ensure!(
                        !name.is_empty() && report.failed.insert(name),
                        "invalid or duplicate failure {name}"
                    );
                }
            }
            ensure!(
                report.failed.len() - previous == count,
                "the failure count does not match the test names"
            );
        }
        Ok(report)
    }

    pub fn names(&self) -> String {
        self.failed.iter().map(|s| format!("{s}\n")).collect()
    }
}

/// Find the run directory when the caller gives the parent directory.
/// A previous version of the test software wrote reports directly to the parent.
pub fn report_directory(root: &Path, log: &str) -> Result<PathBuf> {
    let Some(name) = log.lines().find_map(|line| line.strip_prefix(HEADER)) else {
        return Ok(root.to_owned());
    };
    ensure!(run_number(name).is_some(), "invalid run directory {name:?}");
    if root.file_name().is_some_and(|n| n == name) {
        Ok(root.to_owned())
    } else {
        Ok(root.join(name))
    }
}

pub fn run_number(name: &str) -> Option<u64> {
    let (id, stamp) = name.split_once('-')?;
    let template = b"0000-00-00_00-00-00Z";
    (stamp.len() == template.len()
        && stamp.bytes().zip(template).all(|(c, &p)| {
            if p == b'0' {
                c.is_ascii_digit()
            } else {
                c == p
            }
        })
        && id.bytes().all(|c| c.is_ascii_digit()))
    .then(|| id.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "test moves::a ... FAILED\ntest moves::b ... ok\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";

    #[test]
    fn the_list_includes_failures_without_screenshots() -> Result<()> {
        let with_bom = format!("\u{feff}{RUN}");
        let report = Report::read(&with_bom)?;
        assert_eq!(report.names(), "moves::a\n");
        assert_eq!(report.passed, 1);
        Ok(())
    }

    #[test]
    fn a_terse_log_keeps_the_final_failure_list() -> Result<()> {
        let log = "F.i\nfailures:\n\n    moves::a\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out;\n";
        let report = Report::read(log)?;
        assert_eq!(report.names(), "moves::a\n");
        assert_eq!(report.ignored, 1);
        Ok(())
    }

    #[test]
    fn the_batch_marker_is_required_between_results() -> Result<()> {
        let second = RUN.replace("moves::a", "moves::r#return::case");
        assert!(Report::read(&format!("{RUN}{second}")).is_err());
        let text = format!("{RUN}\n{NEXT_BATCH}\n{second}");
        let report = Report::read(&text)?;
        assert_eq!(report.passed, 2);
        assert_eq!(report.names(), "moves::a\nmoves::r#return::case\n");
        let windows = text.replace('\n', "\r\n");
        assert_eq!(Report::read(&windows)?.names(), report.names());
        assert!(Report::read(&format!("{RUN}{NEXT_BATCH}{RUN}")).is_err());
        assert!(Report::read(&format!("{RUN}{NEXT_BATCH}")).is_err());
        Ok(())
    }

    #[test]
    fn the_log_cannot_select_a_directory_outside_the_run() -> Result<()> {
        let root = Path::new("artifacts");
        let name = "000004-2026-12-29_20-38-56Z";
        let log = format!("Battle run {name}\n{RUN}");
        let expected = root.join(name);
        assert_eq!(report_directory(root, &log)?, expected);
        assert_eq!(report_directory(&expected, &log)?, expected);
        assert_eq!(report_directory(root, RUN)?, root);
        assert!(report_directory(root, "Battle run ../other\n").is_err());
        Ok(())
    }
}
