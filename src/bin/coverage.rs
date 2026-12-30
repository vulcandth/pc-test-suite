//! Verify the test modules, the tables, and the source index.
#[path = "coverage/diagnostics.rs"]
mod diagnostics;
#[path = "coverage/sources.rs"]
mod sources;

use anyhow::{Context, Result, ensure};
use pc_test_suite::{Ability, Item, Move};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::Path,
};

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
    } else if group == "bag" {
        "The list includes items with a Use command in the battle Bag.\nSee [the Bag rules](mechanics.md#bag-items) for the selection limits.\n\n"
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
    )?;
    let bag = Item::BAG_ITEMS.iter().map(|i| format!("{i:?}"));
    verify("bag", &report("bag", "Bag item", "potion", bag)?, write)?;
    verify("sources", &sources::report()?, write)
}

fn regression_rows<'a>(report: &'a str, revision: &str) -> Result<BTreeMap<&'a str, &'a str>> {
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
    let mut names = BTreeMap::new();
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
        let (name, observed) = test
            .strip_suffix(" --> |")
            .and_then(|s| s.split_once(" --> <!-- observed "))
            .context("missing test name or observation in the regression table")?;
        ensure!(
            !name.is_empty() && !observed.is_empty(),
            "empty regression record in {row}"
        );
        ensure!(
            data.ends_with(&format!("| [{short}][game-{short}] ")),
            "recheck {name} on {revision} before you update its commit"
        );
        ensure!(
            names.insert(name, observed).is_none(),
            "duplicate regression row for {name}"
        );
    }
    check_summary(report, names.len(), short, revision)?;
    Ok(names)
}

// A correct grand total can hide two incorrect group counts.
#[derive(Default)]
struct RegressionGroup {
    expected: usize,
    actual: usize,
    has_cause: bool,
}

fn check_summary(report: &str, total: usize, short: &str, revision: &str) -> Result<()> {
    let heading = format!(
        "**{total} checks failed on [reference game {short}](https://github.com/Rangi42/polishedcrystal/commit/{revision}).**"
    );
    ensure!(
        report.lines().any(|line| line == heading),
        "check the total and game commit in docs/regressions.md"
    );
    let game_source = format!("](https://github.com/Rangi42/polishedcrystal/blob/{revision}/");
    let mut counts = BTreeMap::new();
    let mut current = None;
    for line in report.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            current = Some(title);
        } else if current.is_none()
            && let Some(row) = line.strip_prefix("| [")
        {
            let (title, rest) = row.split_once("](#").context("missing group link")?;
            let (_, rest) = rest.split_once(") | ").context("missing group count")?;
            let (count, _) = rest
                .split_once(" | ")
                .context("missing group description")?;
            let count = count.parse::<usize>()?;
            ensure!(count > 0, "remove the empty group {title}");
            ensure!(
                counts
                    .insert(
                        title,
                        RegressionGroup {
                            expected: count,
                            ..Default::default()
                        },
                    )
                    .is_none(),
                "duplicate summary row for {title}"
            );
        } else if line.contains("<!-- test ") {
            let title = current.context("test outside a group")?;
            let group = counts
                .get_mut(title)
                .with_context(|| format!("missing summary row for {title}"))?;
            group.actual += 1;
        } else if let Some(title) = current
            && let Some(group) = counts.get_mut(title)
            && let Some(reason) = line
                .strip_prefix("**Cause.** ")
                .or_else(|| line.strip_prefix("**Likely cause.** "))
        {
            ensure!(!reason.trim().is_empty(), "empty cause for {title}");
            ensure!(
                reason.contains(&game_source),
                "link the cause for {title} to the game source at {revision}"
            );
            group.has_cause = true;
        }
    }
    for (title, group) in counts {
        ensure!(
            group.actual == group.expected,
            "{title} has {} failed checks. The summary gives {}",
            group.actual,
            group.expected
        );
        ensure!(group.has_cause, "add a cause or a likely cause for {title}");
    }
    Ok(())
}

// Cargo gives a status line and a separate output block for each failure.
// Ignore file paths, line numbers, process IDs, and the order of the tests.
fn observation(output: &str) -> Result<String> {
    let mut lines = output.lines().map(str::trim);
    if !lines.any(|s| s.starts_with("thread '") && s.contains("panicked at ")) {
        let cause = output
            .lines()
            .map(str::trim)
            .map(|line| match line.split_once(": ") {
                Some((index, cause)) if index.parse::<usize>().is_ok() => cause,
                _ => line,
            })
            .find(|s| {
                s.starts_with("game crash, code ")
                    || s.starts_with("game crash in link trade, code ")
                    || s.starts_with("game crash in link battle, code ")
                    || s.starts_with("emulator stopped (Fault) at PC=")
            })
            .context("no assertion, game crash or CPU fault in the failure output")?;
        return Ok(cause.to_owned());
    }
    let message = lines.next().context("empty panic message")?;
    if !message.starts_with("assertion `left == right` failed") {
        return Ok(message.to_owned());
    }
    let actual = lines
        .next()
        .and_then(|line| line.strip_prefix("left: "))
        .context("missing left value")?;
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("right: "))
        .context("missing right value")?;
    Ok(format!("{actual}, expected {expected}"))
}

fn compare_results(
    log: &str,
    mut records: BTreeMap<&str, &str>,
    ordinary: Option<BTreeSet<&str>>,
) -> Result<()> {
    let full_counts = ordinary.as_ref().map(|set| (set.len(), records.len()));
    let mut ordinary = ordinary.unwrap_or_default();
    let mut names = records.keys().copied().collect::<BTreeSet<_>>();
    let mut passed = BTreeSet::new();
    for line in log.lines() {
        let Some((name, result)) = line
            .strip_prefix("test ")
            .and_then(|s| s.split_once(" ... "))
        else {
            continue;
        };
        if ordinary.remove(name) {
            ensure!(result == "ok", "ordinary test {name} gave {result}");
            continue;
        }
        ensure!(names.remove(name), "unexpected or duplicate test {name}");
        match result {
            "FAILED" => {}
            "ok" => {
                passed.insert(name);
                records.remove(name);
            }
            _ => anyhow::bail!("unexpected result for {name}: {result}"),
        }
    }
    ensure!(
        names.is_empty(),
        "the report has tests that did not run: {names:?}"
    );
    if let Some(name) = ordinary.first() {
        anyhow::bail!(
            "missing {} ordinary tests, including {name}",
            ordinary.len()
        );
    }

    let mut changed = BTreeMap::new();
    for section in log.split("\n---- ").skip(1) {
        let Some((name, output)) = section.split_once(" stdout ----") else {
            continue;
        };
        let expected = records
            .remove(name)
            .with_context(|| format!("unexpected failure block for {name}"))?;
        match observation(output) {
            Ok(actual) if actual == expected => {}
            Ok(actual) => {
                changed.insert(
                    name,
                    format!("The report gives [{expected}]. The run gives [{actual}]."),
                );
            }
            Err(error) => {
                changed.insert(name, format!("Check the test output. {error}"));
            }
        }
    }
    ensure!(
        records.is_empty(),
        "missing failure details for {:?}",
        records.keys()
    );
    if !passed.is_empty() || !changed.is_empty() {
        // A pass can also mean that the game skipped the condition under test.
        let mut report = format!(
            "Review {} passes and {} changed failures. Check the setup before you remove a row.",
            passed.len(),
            changed.len()
        );
        for name in passed {
            write!(&mut report, "\n  PASS  {name}")?;
        }
        for (name, detail) in changed {
            write!(&mut report, "\n  CHANGE  {name}  {detail}")?;
        }
        anyhow::bail!(report);
    }
    if let Some((passes, failures)) = full_counts {
        let outcome = if failures == 0 { "ok" } else { "FAILED" };
        let expected = format!(
            "test result: {outcome}. {passes} passed; {failures} failed; 0 ignored; 0 measured; 0 filtered out;"
        );
        let mut summaries = log.lines().filter(|line| line.starts_with("test result: "));
        ensure!(
            summaries
                .next()
                .is_some_and(|line| line.starts_with(&expected))
                && summaries.next().is_none(),
            "expected one complete battle run with {passes} passes and {failures} failures"
        );
    }
    Ok(())
}

fn check_regressions(log: &str) -> Result<()> {
    let revision = include_str!("../../scripts/game-revision.txt").trim();
    let report =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/regressions.md"))?;
    compare_results(log, regression_rows(&report, revision)?, None)
}
// Rust filters use a substring. A nested module can change an unrelated filter.
fn test_list(text: &str) -> Result<BTreeSet<&str>> {
    let text = text.trim_start_matches('\u{feff}');
    let mut names = BTreeSet::new();
    for name in text.lines().filter_map(|line| line.strip_suffix(": test")) {
        ensure!(
            !name.is_empty() && names.insert(name),
            "invalid or duplicate test name: {name}"
        );
    }
    ensure!(!names.is_empty(), "empty test list");
    Ok(names)
}

fn compiled_counts<'a>(
    group: &str,
    all: &BTreeSet<&'a str>,
    separate: &BTreeSet<&str>,
) -> Result<BTreeMap<&'a str, (usize, usize)>> {
    let filter = format!("{group}::");
    let mut counts = BTreeMap::new();
    for &name in all.iter().filter(|name| name.contains(&filter)) {
        let member = name
            .strip_prefix(&filter)
            .with_context(|| format!("the filter {filter} also selects {name}"))?;
        let (module, _) = member
            .split_once("::")
            .with_context(|| format!("missing module: {name}"))?;
        let key = module.strip_prefix("r#").unwrap_or(module);
        let row = counts.entry(key).or_insert((0, 0));
        if separate.contains(name) {
            row.1 += 1;
        } else {
            row.0 += 1;
        }
    }
    Ok(counts)
}

fn compiled(all: &str, separate: &str, full_run: Option<&str>) -> Result<()> {
    coverage(false)?;
    let all = test_list(all)?;
    let separate = test_list(separate)?;
    ensure!(
        separate.is_subset(&all),
        "the full test list omits a separate test"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let revision = include_str!("../../scripts/game-revision.txt").trim();
    let report = fs::read_to_string(root.join("docs/regressions.md"))?;
    let records = regression_rows(&report, revision)?;
    let expected = records.keys().copied().collect::<BTreeSet<_>>();
    ensure!(
        separate == expected,
        "check the separate test names: {:?}",
        separate.symmetric_difference(&expected).collect::<Vec<_>>()
    );
    let root = root.join("tests/battles");
    for group in ["abilities", "moves", "items", "bag"] {
        let mut actual = compiled_counts(group, &all, &separate)?;
        let index = fs::read_to_string(root.join(format!("{group}.rs")))?;
        for module in module_names(&index) {
            let file = root.join(group).join(format!("{module}.rs"));
            let expected = test_counts(&fs::read_to_string(&file)?)?;
            let got = actual.remove(module);
            ensure!(
                got == Some(expected),
                "{group}::{module} compiled {got:?}, expected {expected:?}"
            );
        }
        ensure!(
            actual.is_empty(),
            "unexpected compiled modules for {group}: {actual:?}"
        );
    }
    println!(
        "{} compiled tests, including {} separate checks. All four indexes match.",
        all.len(),
        separate.len()
    );
    if let Some(log) = full_run {
        let ordinary = all.difference(&separate).copied().collect();
        compare_results(log, records, Some(ordinary))?;
        println!("All ordinary tests passed. All separate results match the report.");
    }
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
        [option, file, root] if option == "--artifacts" => {
            diagnostics::verify(&fs::read_to_string(file)?, Path::new(root))
        }
        [option, all, separate] if option == "--compiled" => compiled(
            &fs::read_to_string(all)?,
            &fs::read_to_string(separate)?,
            None,
        ),
        [option, log, all, separate] if option == "--full" => compiled(
            &fs::read_to_string(all)?,
            &fs::read_to_string(separate)?,
            Some(&fs::read_to_string(log)?),
        ),
        _ => anyhow::bail!(
            "Use cargo coverage [--write | --regressions LOG | --artifacts LOG DIR | --compiled ALL SEPARATE | --full LOG ALL SEPARATE]"
        ),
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
    fn each_regression_has_a_commit_and_an_observation() -> Result<()> {
        let revision = include_str!("../../scripts/game-revision.txt").trim();
        let report = include_str!("../../docs/regressions.md");
        let records = regression_rows(report, revision)?;
        assert!(!records.is_empty());
        let stale = report.replace("][game-", "][old-");
        assert!(regression_rows(&stale, revision).is_err());
        assert!(regression_rows(&report.replacen("<!-- observed ", "", 1), revision).is_err());
        Ok(())
    }

    #[test]
    fn the_group_counts_must_match_even_when_the_total_is_correct() -> Result<()> {
        let report = "**3 checks failed on [reference game abcd](https://github.com/Rangi42/polishedcrystal/commit/abcdef).**
| [One](#one) | 1 | First group |
| [Two](#two) | 2 | Second group |
## One
**Cause.** The [first move](https://github.com/Rangi42/polishedcrystal/blob/abcdef/move.asm#L2) clears the status.
| A <!-- test a --> |
## Two
**Likely cause.** The [game](https://github.com/Rangi42/polishedcrystal/blob/abcdef/item.asm#L3) reads the wrong slot.
| B <!-- test b --> |
| C <!-- test c --> |";
        let check = |text: &str| check_summary(text, 3, "abcd", "abcdef");
        check(report)?;
        let missing = report.replace("**Cause.**", "**Note.**");
        assert!(check(&missing).unwrap_err().to_string().contains("One"));
        let empty = report.replace("**Likely cause.** ", "**Likely cause.**   \n");
        assert!(check(&empty).is_err());
        let old = report.replace("/blob/abcdef/item.asm", "/blob/123456/item.asm");
        assert!(check(&old).unwrap_err().to_string().contains("Two"));
        let wrong = report
            .replace("(#one) | 1", "(#one) | 2")
            .replace("(#two) | 2", "(#two) | 1");
        assert!(check(&wrong).is_err());
        assert!(check(&report.replace("## One", "## Missing")).is_err());
        assert!(check(&report.replace("[Two]", "[One]")).is_err());
        assert!(check(&report.replace("game abcd", "game 1234")).is_err());
        Ok(())
    }

    #[test]
    fn one_run_reports_all_passes_and_changed_failures() {
        let records = BTreeMap::from([
            ("a", "no effect"),
            ("b", "item remains"),
            ("c", "wrong text"),
            ("d", "wrong order"),
            ("e", "same failure"),
        ]);
        let log = "test c ... ok\ntest e ... FAILED\ntest b ... FAILED\ntest a ... ok\ntest d ... FAILED\n\n\
            ---- d stdout ----\nError: unknown turn\n\n\
            ---- b stdout ----\nthread 'b' panicked at tests/b.rs:7:4:\nwrong item\n\n\
            ---- e stdout ----\nthread 'e' panicked at tests/e.rs:7:4:\nsame failure\n";
        let error = compare_results(log, records, None).unwrap_err().to_string();
        assert!(error.contains("2 passes and 2 changed failures"), "{error}");
        assert!(error.contains("PASS  a\n  PASS  c"), "{error}");
        assert!(
            error.contains(
                "CHANGE  b  The report gives [item remains]. The run gives [wrong item]."
            ),
            "{error}"
        );
        assert!(error.contains("CHANGE  d"), "{error}");
        assert!(!error.contains("same failure"));
    }

    #[test]
    fn a_known_name_does_not_hide_a_different_failure() -> Result<()> {
        let records = BTreeMap::from([("bag::case", "Some(15), expected Some(45)")]);
        let log = "test bag::case ... FAILED\n\n---- bag::case stdout ----\n\n\
            thread 'bag::case' (42) panicked at tests/case.rs:1:1:\n\
            assertion `left == right` failed: DUSK_BALL\n  left: Some(15)\n right: Some(45)\n";
        compare_results(log, records.clone(), None)?;
        compare_results(&log.replace('\n', "\r\n"), records.clone(), None)?;
        for changed in [
            log.replace("FAILED", "ok"),
            log.replace("Some(15)", "Some(16)"),
            log.replace("Some(45)", "Some(60)"),
            log.replace("bag::case", "undocumented"),
            "test bag::case ... FAILED\n".into(),
            "test bag::case ... FAILED\n---- bag::case stdout ----\nError: invalid team\n".into(),
            format!("{log}{log}"),
            String::new(),
        ] {
            assert!(compare_results(&changed, records.clone(), None).is_err());
        }
        Ok(())
    }

    #[test]
    fn a_full_run_requires_every_control_and_the_exact_failures() -> Result<()> {
        let records = BTreeMap::from([("case", "item remains")]);
        let compare =
            |log: &str| compare_results(log, records.clone(), Some(BTreeSet::from(["control"])));
        let results = "test case ... FAILED\ntest control ... ok\n\n\
            ---- case stdout ----\nthread 'case' panicked at tests/case.rs:1:1:\nitem remains\n";
        let summary = "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s\n";
        let log = format!("{results}{summary}");
        compare(&log)?;
        compare(&log.replace('\n', "\r\n"))?;
        assert!(compare_results(&log, records.clone(), None).is_err());
        for invalid in [
            results.to_owned(),
            format!("{log}{summary}"),
            format!("test control ... ok\n{log}"),
            log.replace("test control ... ok\n", ""),
            log.replace("control", "unknown"),
            log.replace("... ok", "... FAILED"),
            log.replace("... ok", "... ignored"),
            log.replace("... FAILED", "... ok"),
            log.replace("item remains", "unexpected message"),
            log.replace("1 passed", "2 passed"),
            log.replace("0 filtered", "1 filtered"),
        ] {
            assert!(compare(&invalid).is_err(), "{invalid}");
        }
        Ok(())
    }

    #[test]
    fn a_cpu_fault_keeps_the_program_counter_and_stack_pointer() -> Result<()> {
        let fault = "emulator stopped (Fault) at PC=ce19 SP=c0f4";
        assert_eq!(
            observation(&format!(
                "Error: turn 1\nCaused by:\n    0: after CheckSpeed\n    1: {fault}\n"
            ))?,
            fault
        );
        assert!(
            observation("Error: turn 1\nCaused by:\n    0: emulator stopped (Budget)").is_err()
        );
        Ok(())
    }

    #[test]
    fn a_crash_or_a_text_failure_has_its_own_message() -> Result<()> {
        for mode in ["battle", "trade"] {
            let crash = format!("game crash in link {mode}, code 2");
            let output = format!(
                "Error: Player console.\nCaused by:\n0: 0 cable bytes\n1: player console\n2: {crash}\n"
            );
            assert_eq!(observation(&output)?, crash);
        }
        assert_eq!(
            observation("Error: turn 1\nCaused by:\n    game crash, code 1\n")?,
            "game crash, code 1"
        );
        assert_eq!(
            observation("thread 'test' panicked at x.rs:1:1:\nunexpected message\n")?,
            "unexpected message"
        );
        Ok(())
    }
    #[test]
    fn the_list_keeps_raw_names_and_counts_separate_cases() -> Result<()> {
        let all = test_list(
            "\u{feff}moves::r#return::low: test\r\nmoves::r#return::high: test\r\n\n2 tests, 0 benchmarks\n",
        )?;
        let separate = test_list("moves::r#return::low: test\n")?;
        assert_eq!(
            compiled_counts("moves", &all, &separate)?,
            BTreeMap::from([("return", (1, 1))])
        );
        Ok(())
    }

    #[test]
    fn a_group_filter_cannot_select_a_different_module() -> Result<()> {
        let all = test_list("moves::tackle::damage: test\nai::moves::choice: test")?;
        assert!(compiled_counts("moves", &all, &BTreeSet::new()).is_err());
        assert!(compiled_counts("items", &all, &BTreeSet::new())?.is_empty());
        Ok(())
    }

    #[test]
    fn an_empty_list_or_a_duplicate_name_is_an_error() {
        assert!(test_list("0 tests, 0 benchmarks\n").is_err());
        assert!(test_list("a: test\na: test\n").is_err());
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
