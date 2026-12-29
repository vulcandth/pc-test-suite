//! Keep a history of battle runs and repeat the selected failures.

use crate::{Report, history, run};
use anyhow::{Context, Result, bail, ensure};
use history::Run;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn input(path: &str) -> Result<String> {
    let data = fs::read(path).with_context(|| format!("read {path}"))?;
    // Windows PowerShell can write UTF-16 when the user redirects output.
    if let Some(bytes) = data.strip_prefix(&[0xff, 0xfe]) {
        let (words, tail) = bytes.as_chunks::<2>();
        ensure!(tail.is_empty(), "incomplete UTF-16 file {path}");
        return Ok(String::from_utf16(
            &words
                .iter()
                .copied()
                .map(u16::from_le_bytes)
                .collect::<Vec<_>>(),
        )?);
    }
    Ok(String::from_utf8(data)?)
}

fn flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(index) = args.iter().position(|a| a == name) {
        args.remove(index);
        true
    } else {
        false
    }
}

fn select(root: &Path, args: &[String]) -> Result<Run> {
    let id = match args {
        [] => None,
        [id] => Some(id.parse().context("give a run number from cargo runs")?),
        _ => bail!("give one run number from cargo runs"),
    };
    Run::select(root, id)
}

pub fn execute() -> Result<i32> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let root = env::var_os("PC_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts".into());
    if args.is_empty()
        || matches!(args.as_slice(), [_, option] if matches!(option.as_str(), "-h" | "--help"))
    {
        println!(
            "cargo battle [FILTER] [-- --include-ignored]
cargo regressions [FILTER]
cargo runs
cargo failures [NUMBER] [--summary]
cargo failures --log LOG
cargo rerun [NUMBER] [--release]
cargo rerun --file LIST [--release]

Without a number, use the last run. Use cargo runs to find an earlier run.
The list must contain one full test name on each line."
        );
        return Ok(0);
    }
    let command = format!("cargo {}", args.join(" "));
    let action = args.remove(0);
    match action.as_str() {
        "battle" | "regressions" => {
            return run::battle(&root, &command, &args, action == "regressions");
        }
        "runs" if args.is_empty() => history::show(&root)?,
        "failures" => {
            if let [option, path] = args.as_slice()
                && option == "--log"
            {
                let text = input(path)?;
                print!("{}", Report::read(&text)?.names());
            } else {
                let summary = flag(&mut args, "--summary");
                let run = select(&root, &args)?;
                if summary {
                    print!("{}", run.read("summary.txt")?);
                } else {
                    let names = run.failures()?;
                    if names.is_empty() {
                        eprintln!("No tests failed in run {}.", run.id);
                    }
                    print!("{names}");
                }
            }
        }
        "rerun" => {
            let release = flag(&mut args, "--release");
            if let [option, path] = args.as_slice()
                && option == "--file"
            {
                return run::rerun(&root, &command, &input(path)?, release);
            }
            let previous = select(&root, &args)?;
            let release = release
                || previous
                    .read("command.txt")?
                    .split_whitespace()
                    .any(|s| s == "--release");
            let command = format!(
                "cargo rerun {}{}",
                previous.id,
                if release { " --release" } else { "" }
            );
            return run::rerun(&root, &command, &previous.failures()?, release);
        }
        _ => {
            bail!("use cargo battle, cargo regressions, cargo runs, cargo failures or cargo rerun")
        }
    }
    Ok(0)
}
