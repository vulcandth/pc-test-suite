//! Build the list of sources for the expected results from the links in the guides.
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

#[derive(Default)]
struct Article {
    label: String,
    sections: BTreeSet<String>,
}

type Index = BTreeMap<String, Article>;

fn heading_id(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

// The guides use inline HTTPS citations. A page name can contain parentheses.
fn collect(index: &mut Index, file: &str, text: &str) -> Result<()> {
    let mut section = String::new();
    for (n, line) in text.lines().enumerate() {
        if let Some(title) = line.trim_start_matches('#').strip_prefix(' ')
            && line.starts_with('#')
        {
            section = format!("[{title}]({file}#{})", heading_id(title));
        }
        let mut rest = line;
        while let Some((before, after)) = rest.split_once("](https://") {
            let label = before.rsplit_once('[').context("missing link label")?.1;
            let mut depth = 0;
            let end = after
                .find(|c| match c {
                    '(' => {
                        depth += 1;
                        false
                    }
                    ')' if depth == 0 => true,
                    ')' => {
                        depth -= 1;
                        false
                    }
                    _ => false,
                })
                .with_context(|| format!("incomplete citation in {file}, line {}", n + 1))?;
            let url = &after[..end];
            ensure!(
                !section.is_empty() && !url.is_empty() && !url.contains(char::is_whitespace),
                "check the citation in {file}, line {}",
                n + 1
            );
            let entry = index.entry(url.to_owned()).or_default();
            if entry.label.is_empty() {
                entry.label = label.to_owned();
            }
            entry.sections.insert(section.clone());
            rest = &after[end + 1..];
        }
    }
    Ok(())
}

fn group(url: &str) -> &'static str {
    if let Some(path) = url.strip_prefix("github.com/Rangi42/polishedcrystal/") {
        return if path.starts_with("issues/") || path.starts_with("pull/") {
            "Issues and proposed changes"
        } else if path.contains(".asm") || path.starts_with("commit/") {
            "Game code and revisions"
        } else {
            "Polished Crystal documentation"
        };
    }
    match url.split('/').next().unwrap_or_default() {
        "wiki.pokemonwiki.com" | "archive.org" => "Japanese Pokémon Wiki",
        "www.polisheddex.app" => "PolishedDex",
        "docs.google.com" if url.contains("/spreadsheets/") => "Cartridge tests",
        "bulbapedia.bulbagarden.net" => "Bulbapedia",
        "pokemondb.net" => "Pokémon Database",
        "www.smogon.com" => "Smogon",
        "www.npmjs.com" if url.contains("@pkmn/sim") => "Pokémon Showdown and the simulator",
        "github.com"
            if url.starts_with("github.com/smogon/pokemon-showdown/")
                || url.starts_with("github.com/pkmn/ps/") =>
        {
            "Pokémon Showdown and the simulator"
        }
        _ => "Other references",
    }
}

fn title(url: &str, label: &str) -> String {
    if let Some((_, path)) = url.split_once("/wiki/") {
        return path
            .replace('_', " ")
            .replace("%28", "(")
            .replace("%29", ")");
    }
    if let Some((_, path)) = url.split_once("/blob/")
        && let Some((_, path)) = path.split_once('/')
    {
        return format!("`{path}`");
    }
    if group(url) == "Other references" {
        return format!("{} – {label}", url.split('/').next().unwrap_or_default());
    }
    label.to_owned()
}

pub(super) fn report() -> Result<String> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    let mut index = Index::new();
    for file in [
        "mechanics.md",
        "regressions.md",
        "failure-audit.md",
        "passing-audit.md",
        "cartridge-audit.md",
        "catalog-audit.md",
    ] {
        collect(&mut index, file, &fs::read_to_string(docs.join(file))?)?;
    }
    let mut groups = BTreeMap::new();
    for (url, article) in &index {
        let name = title(url, &article.label);
        let sections = article
            .sections
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        groups
            .entry(group(url))
            .or_insert_with(Vec::new)
            .push((name, url, sections));
    }
    let pages = index
        .keys()
        .map(|u| u.split('#').next())
        .collect::<BTreeSet<_>>();
    let mut text = format!(
        "# Sources for the battle tests\n\n\
         This index contains {} links to {} pages or files.\n\
         Each link appears once. Two sections of the same page can have different links.\n\
         The second column links to the rule or result that uses the source.\n\n\
         Check the Polished Crystal rules first. Use the Japanese Pokémon Wiki for the applicable generation.\n\
         Use the cartridge results only for the games and conditions that the entries specify.\n\
         PolishedDex describes the same game. The code shows what the game does.\n\
         Pokémon Showdown and `@pkmn/sim` use the same simulator.\n\
         Issue reports identify previous observations. They do not establish a rule.\n\n\
         Use `cargo coverage --write` to update the index.\n\n",
        index.len(),
        pages.len()
    );
    for (group, entries) in &groups {
        writeln!(
            text,
            "- [{group}](#{}) ({})",
            heading_id(group),
            entries.len()
        )?;
    }
    for (group, mut entries) in groups {
        entries.sort_by_cached_key(|(name, _, _)| name.to_lowercase());
        writeln!(
            text,
            "\n## {group}\n\n| Source | Test or rule |\n| --- | --- |"
        )?;
        for (name, url, sections) in entries {
            writeln!(text, "| [{name}](https://{url}) | {sections} |")?;
        }
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_repeated_links_and_retains_the_section() -> Result<()> {
        let mut index = Index::new();
        collect(
            &mut index,
            "rules.md",
            "## First, two\n[One](https://example.org/wiki/X_(move)#Effect) and [Two](https://example.org/wiki/X_(move))\n## Second\n[One](https://example.org/wiki/X_(move)#Effect)",
        )?;
        assert_eq!(index.len(), 2);
        let sections = &index["example.org/wiki/X_(move)#Effect"].sections;
        assert_eq!(sections.len(), 2);
        assert!(sections.contains("[First, two](rules.md#first-two)"));
        assert_eq!(index["example.org/wiki/X_(move)"].sections.len(), 1);
        Ok(())
    }

    #[test]
    fn rejects_an_incomplete_citation() {
        assert!(
            collect(
                &mut Index::new(),
                "test.md",
                "# A\n[X](https://example.org/X_(ability)"
            )
            .is_err()
        );
    }
}
