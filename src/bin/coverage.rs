//! Verify the module list and the table of tests.
use anyhow::{Context, Result, ensure};
use pc_test_suite::Ability;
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
Select a name to open the tests and controls.\n\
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
    )
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    ensure!(
        args.is_empty() || args == ["--write"],
        "Use cargo coverage [--write]"
    );
    coverage(!args.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_and_modules_match_the_game() -> Result<()> {
        coverage(false)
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
    }
}
