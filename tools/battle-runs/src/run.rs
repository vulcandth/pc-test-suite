//! Pass the arguments to Cargo. Save the test output as it arrives.
use crate::history::Run;
use crate::{HEADER, NEXT_BATCH, Report};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, BufReader, Write},
    path::Path,
    process::{Command, ExitStatus, Stdio},
    time::Instant,
};

fn cargo(args: &[String], ignored: bool) -> Command {
    let mut cmd = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cmd.args(["test", "--locked", "--features", "rom", "--test", "battles"]);
    if ignored {
        // The regression alias sends its filters directly to the test program.
        cmd.args(["--release", "--", "--ignored"]);
        cmd.args(
            args.iter()
                .filter(|s| !matches!(s.as_str(), "--release" | "-r")),
        );
    } else {
        let explicit_profile = args.iter().take_while(|s| *s != "--").any(|s| {
            matches!(s.as_str(), "--release" | "-r" | "--profile") || s.starts_with("--profile=")
        });
        if !explicit_profile {
            cmd.arg("--release");
        }
        cmd.args(args);
    }
    cmd
}

fn status(s: ExitStatus) -> i32 {
    s.code().unwrap_or(1)
}

pub fn battle(root: &Path, command: &str, args: &[String], ignored: bool) -> Result<i32> {
    let mut child = cargo(args, ignored);
    if args.iter().any(|s| {
        matches!(
            s.as_str(),
            "--list" | "--no-run" | "--help" | "-h" | "--version"
        )
    }) {
        return Ok(status(child.status()?));
    }
    run(root, command, vec![child], None, Instant::now())
}

fn run(
    root: &Path,
    command: &str,
    processes: Vec<Command>,
    expected: Option<usize>,
    started: Instant,
) -> Result<i32> {
    let run = Run::create(root, command)?;
    let log_path = run.path.join("battles.log");
    let mut log = fs::File::create(&log_path)?;
    let header = format!(
        "{HEADER}{}",
        run.path.file_name().unwrap().to_string_lossy()
    );
    println!("{header}");
    writeln!(log, "{header}")?;
    let mut exit = 0;
    for (i, mut command) in processes.into_iter().enumerate() {
        if i != 0 {
            writeln!(log, "\n{NEXT_BATCH}")?;
            println!("\n{NEXT_BATCH}");
        }
        let mut child = command
            .env("PC_ARTIFACTS", std::path::absolute(&run.path)?)
            .stdout(Stdio::piped())
            .spawn()
            .context("start the battle tests")?;
        let mut source = BufReader::new(child.stdout.take().context("missing test output")?);
        let mut chunk = Vec::new();
        let mut console = io::stdout().lock();
        let copy = (|| -> io::Result<()> {
            use std::io::BufRead;
            while source.read_until(b'\n', &mut chunk)? != 0 {
                log.write_all(&chunk)?;
                console.write_all(&chunk)?;
                chunk.clear();
            }
            Ok(())
        })();
        if copy.is_err() {
            let _ = child.kill();
        }
        let code = status(child.wait()?);
        copy?;
        if code != 0 {
            exit = code;
        }
        if !matches!(code, 0 | 101) {
            break;
        }
    }
    drop(log);
    let text = fs::read_to_string(&log_path)?;
    let report = match Report::read(&text) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(
                "Run {} is incomplete. {e}. See {}",
                run.id,
                log_path.display()
            );
            return Ok(if exit == 0 { 1 } else { exit });
        }
    };
    ensure!(
        exit == if report.failed.is_empty() { 0 } else { 101 },
        "incomplete run {}. Check {}",
        run.id,
        log_path.display()
    );
    if let Some(n) = expected {
        ensure!(
            report.passed + report.failed.len() == n && report.ignored == 0,
            "run {} did not execute all {n} selected tests",
            run.id
        );
    }
    run.complete(&report, started.elapsed())?;
    eprintln!(
        "Run {}. {} passed, {} failed, {} ignored. See {}",
        run.id,
        report.passed,
        report.failed.len(),
        report.ignored,
        run.path.display()
    );
    if !report.failed.is_empty() {
        eprintln!(
            "Use cargo failures {} to list the failures. Use cargo rerun {} to repeat them.",
            run.id, run.id
        );
    }
    Ok(exit)
}

/// Keep the command line short enough for Windows. Do not divide a test name.
fn batches<'a>(names: &BTreeSet<&'a str>) -> Vec<Vec<&'a str>> {
    let mut chunks = Vec::new();
    let mut current = Vec::new();
    let mut size = 0;
    for &name in names {
        if !current.is_empty() && size + name.len() + 1 > 20000 {
            chunks.push(std::mem::take(&mut current));
            size = 0;
        }
        current.push(name);
        size += name.len() + 1;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn check_names(names: &BTreeSet<&str>, compiled: &str) -> Result<()> {
    let available = compiled
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .collect::<BTreeSet<_>>();
    let missing = names.difference(&available).copied().collect::<Vec<_>>();
    ensure!(
        missing.is_empty(),
        "unknown test names. No tests ran.\n{}",
        missing.join("\n")
    );
    Ok(())
}

pub fn rerun(root: &Path, command: &str, text: &str) -> Result<i32> {
    let names = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<BTreeSet<_>>();
    // With no filters the test program would run every test.
    if names.is_empty() {
        println!("The list is empty. No tests ran.");
        return Ok(0);
    }
    let prepare = || {
        let mut cmd = cargo(&[], false);
        cmd.args(["--", "--include-ignored"]);
        cmd
    };
    // The list command can compile the tests after a source change.
    let started = Instant::now();
    let compiled = prepare().arg("--list").stderr(Stdio::inherit()).output()?;
    if !compiled.status.success() {
        return Ok(status(compiled.status));
    }
    check_names(&names, std::str::from_utf8(&compiled.stdout)?)?;
    let processes = batches(&names)
        .into_iter()
        .map(|chunk| {
            let mut cmd = prepare();
            cmd.arg("--exact").args(chunk);
            cmd
        })
        .collect();
    run(root, command, processes, Some(names.len()), started)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(input: &[&str], ignored: bool) -> Vec<String> {
        let args = input.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        cargo(&args, ignored)
            .get_args()
            .skip_while(|s| *s != "battles")
            .skip(1)
            .map(|s| s.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn battle_and_replay_commands_select_release_once() {
        assert_eq!(options(&[], false), ["--release"]);
        let expected = ["--release", "moves::", "--", "--include-ignored"];
        assert_eq!(options(&expected[1..], false), expected);
        assert_eq!(options(&expected, false), expected);
    }

    #[test]
    fn the_ignored_filter_follows_the_build_options() {
        let expected = ["--release", "--", "--ignored", "items::"];
        assert_eq!(options(&["items::"], true), expected);
        assert_eq!(options(&["--release", "items::"], true), expected);
    }

    #[test]
    fn an_explicit_cargo_profile_still_works() {
        for args in [
            vec!["--profile", "test"],
            vec!["--profile=release"],
            vec!["-r"],
        ] {
            assert_eq!(options(&args, false), args);
        }
    }

    #[test]
    fn a_missing_or_short_name_cannot_select_another_test() {
        let names = "moves::a: test\nmoves::ab: test\nmoves::r#return::test: test\n";
        assert!(
            check_names(
                &BTreeSet::from(["moves::a", "moves::r#return::test"]),
                names
            )
            .is_ok()
        );
        assert!(check_names(&BTreeSet::from(["moves::"]), names).is_err());
        assert!(check_names(&BTreeSet::from(["moves::a", "--ignored"]), names).is_err());
    }

    #[test]
    fn a_long_list_keeps_each_name_once() {
        let all = (0..13000)
            .map(|n| format!("moves::long_name_{n}"))
            .collect::<Vec<_>>();
        let names = all.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let groups = batches(&names);
        assert!(groups.len() > 1);
        assert!(groups.iter().all(|b| b.join(" ").len() < 20000));
        assert!(groups.into_iter().flatten().eq(names));
    }

    #[test]
    fn an_empty_file_never_starts_the_suite() -> Result<()> {
        assert!(batches(&BTreeSet::new()).is_empty());
        assert_eq!(rerun(Path::new("unused"), "test", "\u{feff}\r\n ")?, 0);
        Ok(())
    }
}
