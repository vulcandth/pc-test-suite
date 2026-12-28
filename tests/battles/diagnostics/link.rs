use super::*;

fn pair(root: &Path) -> LinkBattleBuilder {
    LinkBattle::builder(mon(RAICHU, [TACKLE]), mon(SNORLAX, [SPLASH])).artifacts(root)
}

fn consoles(dirs: Vec<PathBuf>) -> Result<[PathBuf; 2]> {
    assert_eq!(dirs.len(), 2, "expected two link reports");
    let mut pair = [None, None];
    for dir in dirs {
        let trace = fs::read_to_string(dir.join("trace.txt"))?;
        let role = trace.lines().find_map(|l| l.strip_prefix("Link console: "));
        let side = match role {
            Some("Player") => Player,
            Some("Opponent") => Opponent,
            _ => panic!("unknown console {role:?}"),
        };
        let failure = fs::read_to_string(dir.join("failure.txt"))?;
        assert!(failure.contains(&format!("{side:?} console.")), "{failure}");
        assert!(trace.contains("Link bytes: "), "{trace}");
        assert!(
            pair[side as usize].replace(dir).is_none(),
            "duplicate {side:?} report"
        );
    }
    Ok(pair.map(Option::unwrap))
}

#[test]
fn a_link_timeout_reports_both_locations() -> Result<()> {
    let root = scratch();
    let error = pair(&root)
        .frame_budget(2)
        .start()
        .err()
        .expect("two frames are insufficient");
    assert!(format!("{error:#}").contains("timed out after 2 frames"));
    for dir in consoles(reports(&root)?)? {
        let failure = fs::read_to_string(dir.join("failure.txt"))?;
        for line in ["Player at ", "Opponent at ", "link battle timed out"] {
            assert!(failure.contains(line), "{failure}");
        }
        assert!(dir.join("failure.png").is_file());
        assert!(dir.join("settled.png").is_file());
        assert!(!dir.join("link-result.png").exists());
    }
    Ok(())
}

#[test]
fn a_message_failure_keeps_both_views_of_the_move() -> Result<()> {
    let dirs = failed_probes("missing message", |root| {
        let mut b = pair(root).start()?;
        b.turn(TACKLE, SPLASH)?;
        b.messages(Opponent).assert_has("message probe");
        Ok(())
    })?;
    let [a, b] = consoles(dirs)?;
    for (dir, text) in [(a, "Raichu used Tackle!"), (b, "Foe Raichu used Tackle!")] {
        let report = fs::read_to_string(dir.join("failure.txt"))?;
        assert!(report.contains("Link action: "), "{report}");
        assert!(report.contains("Link random: "), "{report}");
        assert!(report.contains(text), "{report}");
        assert!(fs::read_to_string(dir.join("messages.txt"))?.contains(text));
        for file in ["failure.png", "settled.png", "hit.png"] {
            check_image(&dir.join(file))?;
        }
        assert!(!dir.join("link-record.png").exists());
    }
    Ok(())
}

#[test]
fn a_link_failure_keeps_both_result_screens_and_scores() -> Result<()> {
    let dirs = failed_probes("link score probe", |root| {
        let mut b = pair(root).start()?;
        b.turn(TACKLE, Forfeit)?;
        b.finish()?;
        panic!("link score probe");
    })?;
    let [a, b] = consoles(dirs)?;
    let mut results = Vec::new();
    for (dir, score, other, message) in [
        (
            a,
            "wins: 1, losses: 0, draws: 0",
            "0x5678",
            "The foe Snorlax fled!",
        ),
        (
            b,
            "wins: 0, losses: 1, draws: 0",
            "0x1234",
            "Got away safely!",
        ),
    ] {
        let report = fs::read_to_string(dir.join("failure.txt"))?;
        assert!(
            report.contains(&format!("Link score: LinkScore {{ {score} }}")),
            "{report}"
        );
        assert!(
            report.contains(&format!(
                "Link record: trainer {other}, LinkScore {{ {score} }}"
            )),
            "{report}"
        );
        let messages = fs::read_to_string(dir.join("messages.txt"))?;
        assert!(messages.contains(message), "{messages}");
        assert!(messages.contains("Finish\n"));
        let result = read_image(&dir.join("link-result.png"))?;
        let record = read_image(&dir.join("link-record.png"))?;
        assert!(result != record);
        results.push(result);
    }
    assert!(results[0] != results[1]);
    Ok(())
}
