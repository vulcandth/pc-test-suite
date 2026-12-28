//! Verify the module list and the table of tests.
use anyhow::{Context, Result, ensure};
use pc_test_suite::{Ability, Item, Move};
use std::{collections::BTreeSet, env, fmt::Write, fs, path::Path};

fn module_names(index: &str) -> BTreeSet<&str> {
    index
        .lines()
        .filter_map(|line| {
            let name = line.trim().strip_prefix("mod ")?.strip_suffix(';')?;
            Some(name.strip_prefix("r#").unwrap_or(name))
        })
        .collect()
}

fn test_counts(source: &str) -> Result<(usize, usize)> {
    let tests = source.lines().filter(|l| l.trim() == "#[test]").count();
    let separate = source
        .lines()
        .filter(|l| l.trim().starts_with("#[ignore"))
        .count();
    ensure!(tests >= 2, "Add a test and a control");
    ensure!(
        separate < tests,
        "The usual command must run at least one test"
    );
    Ok((tests - separate, separate))
}

fn report(
    group: &str,
    title: &str,
    example: &str,
    names: impl Iterator<Item = String>,
) -> Result<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/battles");
    let index = fs::read_to_string(root.join(format!("{group}.rs")))?;
    let modules = module_names(&index);
    let scope = if group == "items" {
        "The list includes items with a held effect and Exp. Share.\nSee [the item rules](mechanics.md#items-and-field-conditions) for the selection limits.\n\n"
    } else {
        ""
    };
    let mut rows = String::new();
    let mut count = 0;
    let mut total = 0;
    let mut known = 0;
    for name in names.collect::<BTreeSet<_>>() {
        let module = name.to_ascii_lowercase();
        ensure!(
            modules.contains(module.as_str()),
            "Add {module} to {group}.rs"
        );
        let path = format!("{group}/{module}.rs");
        let source = fs::read_to_string(root.join(&path)).with_context(|| path.clone())?;
        let (normal, separate) = test_counts(&source).with_context(|| path.clone())?;
        writeln!(
            rows,
            "| [`{name}`](../tests/battles/{path}) | {normal} | {separate} |"
        )?;
        count += 1;
        total += normal;
        known += separate;
    }
    ensure!(
        modules.len() == count,
        "Check the extra modules in {group}.rs"
    );
    Ok(format!(
        "# {title} tests\n\n\
The table has {count} entries from the [game constants](../src/ids.rs).\n\
{scope}Select a name to open the tests and controls.\n\
Each row gives the number of tests in the specified module.\n\
A test can include more than one battle.\n\
The table does not measure all possible interactions.\n\n\
Use `cargo battle {group}::{example}::` to check one module.\n\
Use `cargo battle {group}::` for the {total} usual tests.\n\
Use `cargo regressions {group}::` for the {known} [separate tests](regressions.md).\n\
Use `cargo coverage --write` to update this table.\n\n\
| Game constant | Usual tests | Separate tests |\n\
| --- | ---: | ---: |\n{rows}"
    ))
}

fn verify(group: &str, text: &str, write: bool) -> Result<()> {
    let path = format!("docs/{group}.md");
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(&path);
    if write {
        fs::write(file, text)?;
    } else {
        ensure!(
            fs::read_to_string(file)?.replace("\r\n", "\n") == text,
            "Use `cargo coverage --write` to update {path}"
        );
    }
    Ok(())
}

fn coverage(write: bool) -> Result<()> {
    let abilities = Ability::ALL
        .iter()
        .filter(|a| a.id() != 0)
        .map(|a| format!("{a:?}"));
    verify(
        "abilities",
        &report("abilities", "Ability", "chlorophyll", abilities)?,
        write,
    )?;
    let moves = Move::ALL
        .iter()
        .filter(|m| m.id() != 0)
        .map(|m| format!("{m:?}"));
    verify("moves", &report("moves", "Move", "tackle", moves)?, write)?;
    let items = Item::HELD_ITEMS.iter().map(|i| format!("{i:?}"));
    verify(
        "items",
        &report("items", "Held item", "leftovers", items)?,
        write,
    )
}

fn regression_rows<'a>(report: &'a str, revision: &str) -> Result<BTreeSet<&'a str>> {
    ensure!(
        revision.len() == 40 && revision.bytes().all(|c| c.is_ascii_hexdigit()),
        "invalid game commit"
    );
    let short = &revision[..8];
    let link =
        format!("[game-{short}]: https://github.com/Rangi42/polishedcrystal/commit/{revision}");
    ensure!(
        report.lines().any(|line| line == link),
        "add the full game commit to docs/regressions.md"
    );
    let mut names = BTreeSet::new();
    let mut failures = false;
    for row in report.lines() {
        if row.starts_with("| Failed check |") {
            failures = true;
            continue;
        }
        if !row.starts_with('|') {
            failures = false;
        }
        if !failures || row.starts_with("| ---") {
            continue;
        }
        let (data, test) = row
            .split_once("<!-- test ")
            .with_context(|| format!("missing test name in {row}"))?;
        let name = test
            .strip_suffix(" --> |")
            .context("invalid test name in the regression table")?;
        ensure!(
            data.ends_with(&format!("| [{short}][game-{short}] ")),
            "recheck {name} on {revision} before you update its commit"
        );
        ensure!(names.insert(name), "duplicate regression row for {name}");
    }
    ensure!(
        report.contains(&format!("**{} checks failed", names.len())),
        "update the total in docs/regressions.md"
    );
    Ok(names)
}

fn check_regressions(log: &str) -> Result<()> {
    let revision = include_str!("../../scripts/game-revision.txt").trim();
    let report =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/regressions.md"))?;
    let mut remaining = regression_rows(&report, revision)?;
    for line in log.lines() {
        let Some((name, result)) = line
            .strip_prefix("test ")
            .and_then(|s| s.split_once(" ... "))
        else {
            continue;
        };
        ensure!(
            remaining.remove(name),
            "add the regression {name} to docs/regressions.md"
        );
        ensure!(
            result == "FAILED",
            "check {name} again and update its report. Result: {result}"
        );
    }
    ensure!(
        remaining.is_empty(),
        "the report has tests that did not run: {remaining:?}"
    );
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => coverage(false),
        [write] if write == "--write" => coverage(true),
        [option, file] if option == "--regressions" => {
            check_regressions(&fs::read_to_string(file)?)
        }
        _ => anyhow::bail!("Use cargo coverage [--write | --regressions LOG]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_modules_match_the_game() -> Result<()> {
        coverage(false)
    }

    #[test]
    fn each_regression_has_a_commit_and_a_test() -> Result<()> {
        let revision = include_str!("../../scripts/game-revision.txt").trim();
        let report = include_str!("../../docs/regressions.md");
        let names = regression_rows(report, revision)?;
        let mut log = String::new();
        for name in names {
            writeln!(log, "test {name} ... FAILED")?;
        }
        check_regressions(&log)?;
        assert!(check_regressions(&log.replacen("FAILED", "ok", 1)).is_err());
        assert!(check_regressions("test undocumented ... FAILED").is_err());
        assert!(check_regressions("").is_err());
        let stale = report.replace("][game-", "][old-");
        assert!(regression_rows(&stale, revision).is_err());
        Ok(())
    }

    #[test]
    fn one_test_is_insufficient() {
        assert!(test_counts("#[test]\nfn example() {}\n").is_err());
    }

    #[test]
    fn comments_do_not_count_as_tests() {
        assert!(test_counts("// #[test]\n#[test]\nfn example() {}\n").is_err());
    }

    #[test]
    fn separate_tests_have_their_own_count() -> Result<()> {
        assert_eq!(
            test_counts("#[test]\nfn a() {}\n#[test]\n#[ignore]\nfn b() {}")?,
            (1, 1)
        );
        Ok(())
    }

    #[test]
    fn a_rust_keyword_can_be_a_game_constant() {
        assert!(module_names("mod r#static;").contains("static"));
        assert!(module_names("mod r#return;").contains("return"));
    }
}
