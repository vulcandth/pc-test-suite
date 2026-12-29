//! Each run gets a directory. Its number remains valid after subsequent runs.
use crate::{Report, run_number};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn timestamp(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let mut days = seconds / 86400;
    let mut year = 1970;
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    loop {
        let n = 365 + u64::from(leap(year));
        if days < n {
            break;
        }
        days -= n;
        year += 1;
    }
    let mut month = 1;
    for n in [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ] {
        if days < n {
            break;
        }
        days -= n;
        month += 1;
    }
    format!(
        "{year:04}-{month:02}-{:02}_{:02}-{:02}-{:02}Z",
        days + 1,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

pub struct Run {
    pub id: u64,
    pub path: PathBuf,
}

impl Run {
    pub fn create(root: &Path, command: &str) -> Result<Self> {
        fs::create_dir_all(root)?;
        let stamp = timestamp(SystemTime::now().duration_since(UNIX_EPOCH)?);
        let mut id = history(root)?.last_key_value().map_or(0, |(&i, _)| i);
        loop {
            id = id.checked_add(1).context("no more run numbers available")?;
            // Reserve the number, even if two processes read different seconds.
            let pending = root.join(format!(".{id}.pending"));
            match fs::create_dir(&pending) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
            if history(root)?.contains_key(&id) {
                fs::remove_dir(&pending)?;
                continue;
            }
            let path = root.join(format!("{id:06}-{stamp}"));
            fs::rename(&pending, &path)?;
            fs::write(path.join("command.txt"), format!("{command}\n"))?;
            return Ok(Self { id, path });
        }
    }

    pub fn select(root: &Path, number: Option<u64>) -> Result<Self> {
        let mut runs = history(root)?;
        let (id, path) = if let Some(id) = number {
            (
                id,
                runs.remove(&id)
                    .with_context(|| format!("no run {id} in {}", root.display()))?,
            )
        } else {
            runs.pop_last()
                .with_context(|| format!("no runs in {}", root.display()))?
        };
        Ok(Self { id, path })
    }

    pub fn complete(&self, report: &Report<'_>, elapsed: Duration) -> Result<()> {
        let mut groups = BTreeMap::<_, usize>::new();
        for name in &report.failed {
            *groups
                .entry(name.split("::").next().unwrap_or(name))
                .or_default() += 1;
        }
        let mut summary = format!(
            "{} passed, {} failed, {} ignored in {:.2} s\n",
            report.passed,
            report.failed.len(),
            report.ignored,
            elapsed.as_secs_f64()
        );
        if !groups.is_empty() {
            summary.push_str("\nFailures by module\n");
            for (module, count) in groups {
                summary.push_str(&format!("{module}\t{count}\n"));
            }
        }
        fs::write(self.path.join("failures.txt"), report.names())?;
        // Publish the summary last. A stopped run cannot replace a complete result.
        fs::write(self.path.join("summary.tmp"), summary)?;
        fs::rename(self.path.join("summary.tmp"), self.path.join("summary.txt"))?;
        Ok(())
    }

    pub fn read(&self, file: &str) -> Result<String> {
        ensure!(
            self.path.join("summary.txt").is_file(),
            "run {} is incomplete. Use cargo runs to select a complete run",
            self.id
        );
        let path = self.path.join(file);
        fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))
    }

    pub fn failures(&self) -> Result<String> {
        let text = self.read("failures.txt")?;
        let log = self.read("battles.log")?;
        ensure!(
            Report::read(&log)?.names() == text,
            "the list for run {} has changed. Use --file for a different list",
            self.id
        );
        Ok(text)
    }
}

fn history(root: &Path) -> Result<BTreeMap<u64, PathBuf>> {
    let mut runs = BTreeMap::new();
    if !root.try_exists()? {
        return Ok(runs);
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if let Some(id) = entry.file_name().to_str().and_then(run_number)
            && entry.file_type()?.is_dir()
        {
            ensure!(
                runs.insert(id, entry.path()).is_none(),
                "duplicate run number {id} in {}",
                root.display()
            );
        }
    }
    Ok(runs)
}

pub fn show(root: &Path) -> Result<()> {
    let runs = history(root)?;
    if runs.is_empty() {
        println!("No runs in {}.", root.display());
    }
    for path in runs.into_values() {
        let command = fs::read_to_string(path.join("command.txt")).unwrap_or_default();
        let summary = fs::read_to_string(path.join("summary.txt")).unwrap_or_default();
        println!(
            "{}  {}  {}",
            path.file_name().unwrap().to_string_lossy(),
            summary.lines().next().unwrap_or("incomplete"),
            command.trim()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    fn scratch(test: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
        static INDEX: AtomicUsize = AtomicUsize::new(0);
        let root = loop {
            let n = INDEX.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("pc-runs-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        };
        let result = test(&root);
        fs::remove_dir_all(root)?;
        result
    }

    #[test]
    fn timestamps_use_utc_and_include_leap_days() {
        assert_eq!(timestamp(Duration::ZERO), "1970-01-01_00-00-00Z");
        assert_eq!(
            timestamp(Duration::from_secs(951782400 + 86399)),
            "2000-02-29_23-59-59Z"
        );
        assert_eq!(
            timestamp(Duration::from_secs(4107542400)),
            "2100-03-01_00-00-00Z"
        );
    }
    #[test]
    fn the_seventh_digit_is_part_of_the_run_number() -> Result<()> {
        scratch(|root| {
            fs::create_dir(root.join("999999-2025-01-02_03-04-05Z"))?;
            let run = Run::create(root, "cargo battle")?;
            assert_eq!(run.id, 1000000);
            assert_eq!(Run::select(root, None)?.id, run.id);
            assert_eq!(Run::select(root, Some(999999))?.id, 999999);
            Ok(())
        })
    }
    #[test]
    fn a_full_counter_cannot_replace_a_result() -> Result<()> {
        scratch(|root| {
            let path = root.join(format!("{}-2025-01-02_03-04-05Z", u64::MAX));
            fs::create_dir(&path)?;
            assert!(Run::create(root, "cargo battle").is_err());
            assert!(path.exists());
            Ok(())
        })
    }
    #[test]
    fn simultaneous_runs_reserve_separate_numbers() -> Result<()> {
        scratch(|root| {
            std::thread::scope(|scope| {
                let a = scope.spawn(|| Run::create(root, "test a"));
                let b = scope.spawn(|| Run::create(root, "test b"));
                assert_ne!(a.join().unwrap()?.id, b.join().unwrap()?.id);
                Ok::<_, anyhow::Error>(())
            })?;
            assert_eq!(history(root)?.len(), 2);
            Ok(())
        })
    }
    #[test]
    fn an_incomplete_run_does_not_supply_a_stale_list() -> Result<()> {
        scratch(|root| {
            fs::create_dir(root.join("old_failure-63-1"))?;
            let old = Run::create(root, "cargo battle")?;
            let log =
                "test r#return::a ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored;";
            fs::write(old.path.join("battles.log"), log)?;
            old.complete(&Report::read(log)?, Duration::ZERO)?;
            let new = Run::create(root, "cargo rerun")?;
            assert!(Run::select(root, None)?.failures().is_err());
            let ok = "test result: ok. 1 passed; 0 failed; 0 ignored;";
            fs::write(new.path.join("battles.log"), ok)?;
            new.complete(&Report::read(ok)?, Duration::ZERO)?;
            assert_eq!(Run::select(root, None)?.failures()?, "");
            assert_eq!(Run::select(root, Some(1))?.failures()?, "r#return::a\n");
            fs::write(old.path.join("failures.txt"), "other\n")?;
            assert!(old.failures().is_err());
            Ok(())
        })
    }
}
