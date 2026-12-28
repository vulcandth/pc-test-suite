use super::*;

fn setup(path: &Path, timing: Evolution) -> BattleBuilder {
    let subject = mon(ONIX, [QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .item(item::METAL_COAT);
    let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
    Battle::builder(subject, [target.clone(), target])
        .evolution(timing)
        .artifacts(path)
}

#[test]
fn an_unused_cancellation_does_not_carry_over_to_the_battle_exit() -> Result<()> {
    let mut b = setup(&scratch(), Evolution::AfterBattle).start()?;
    let error = b
        .cancel_evolution(1)
        .turn(QUICK_ATTACK, SPLASH)
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("unused evolution cancellation for player slots [1]"),
        "{error:#}"
    );
    Ok(())
}

#[test]
fn a_different_slot_cannot_use_the_cancellation() -> Result<()> {
    let mut b = setup(&scratch(), Evolution::DuringBattle).start()?;
    let error = b
        .cancel_evolution(2)
        .turn(QUICK_ATTACK, SPLASH)
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("unused evolution cancellation for player slots [2]"),
        "{error:#}"
    );
    b.messages().assert_contains("evolved into Steelix!");
    Ok(())
}

#[test]
fn a_second_cancellation_requires_a_second_evolution() -> Result<()> {
    let mut b = setup(&scratch(), Evolution::AfterBattle).start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    let error = b
        .cancel_evolution(1)
        .cancel_evolution(1)
        .finish()
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("unused evolution cancellation for player slots [1]"),
        "{error:#}"
    );
    b.messages().assert_has("Huh? Onix stopped evolving!");
    Ok(())
}

fn report(timing: Evolution) -> Result<()> {
    let path = failed_probe("evolution report", move |root| {
        let mut b = setup(root, timing).start()?;
        if timing == Evolution::DuringBattle {
            b.cancel_evolution(1).turn(QUICK_ATTACK, SPLASH)?;
        } else {
            b.turn(QUICK_ATTACK, SPLASH)?;
            b.turn(QUICK_ATTACK, SPLASH)?;
            b.cancel_evolution(1).finish()?;
        }
        panic!("evolution report");
    })?;
    let text = fs::read_to_string(path.join("failure.txt"))?;
    assert!(
        text.contains("Evolution: press B for player slot 1"),
        "{text}"
    );
    assert!(text.contains("Huh? Onix stopped evolving!"), "{text}");
    let before = read_image(&path.join("before-evolution.png"))?;
    let choice = read_image(&path.join("evolution-choice.png"))?;
    let cancelled = read_image(&path.join("evolution-cancelled.png"))?;
    assert!(before != choice);
    // A change in the sprite or the cursor alone does not confirm the stop.
    let text = 108 * 160..135 * 160;
    assert!(choice[text.clone()] != cancelled[text]);
    assert!((121..135).any(|y| {
        let row = &cancelled[y * 160 + 8..y * 160 + 152];
        row.iter().any(|p| p != &row[0])
    }));
    assert!(!path.join("evolution.png").exists());
    Ok(())
}

#[test]
fn a_turn_failure_keeps_the_evolution_choice() -> Result<()> {
    report(Evolution::DuringBattle)
}

#[test]
fn a_failure_after_victory_keeps_the_evolution_choice() -> Result<()> {
    report(Evolution::AfterBattle)
}

fn pair_report(timing: Evolution, cancel: &[u8]) -> Result<PathBuf> {
    failed_probe("second evolution", move |root| {
        let onix = mon(ONIX, [QUICK_ATTACK])
            .level(30)
            .xp_to_next(1)
            .item(item::METAL_COAT);
        let bulbasaur = mon(BULBASAUR, [QUICK_ATTACK]).level(15).xp_to_next(1);
        let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
        let mut b = Battle::builder([onix, bulbasaur], [target.clone(), target])
            .evolution(timing)
            .frame_budget(3600)
            .artifacts(root)
            .start()?;
        b.turn(switch(2), SPLASH)?;
        if timing == Evolution::AfterBattle {
            b.turn(QUICK_ATTACK, SPLASH)?;
            b.turn(QUICK_ATTACK, SPLASH)?;
        }
        for &slot in cancel {
            b.cancel_evolution(slot);
        }
        if timing == Evolution::DuringBattle {
            b.turn(QUICK_ATTACK, SPLASH)?;
            b.turn(QUICK_ATTACK, SPLASH)?;
        }
        b.finish()?;
        panic!("second evolution");
    })
}

fn check_pair(timing: Evolution, cancel: &[u8]) -> Result<()> {
    let path = pair_report(timing, cancel)?;
    let log = fs::read_to_string(path.join("trace.txt"))?;
    let mut accepted = 0;
    let mut stopped = 0;
    for (slot, name, next) in [(1, "Onix", "Steelix"), (2, "Bulbasaur", "Ivysaur")] {
        if cancel.contains(&slot) {
            stopped += 1;
            assert!(log.contains(&format!("{name} stopped evolving!")));
        } else {
            accepted += 1;
            assert!(log.contains(&format!("evolved into {next}!")));
        }
    }
    for (name, count) in [
        ("before-evolution", 2),
        ("evolution-choice", stopped),
        ("evolution-cancelled", stopped),
        ("evolution", accepted),
    ] {
        let first = path.join(format!("{name}.png"));
        let second = path.join(format!("{name}-02.png"));
        assert_eq!(first.exists(), count > 0, "{name}");
        assert_eq!(second.exists(), count == 2, "{name}");
        if count > 0 {
            check_image(&first)?;
        }
        if count == 2 {
            let one = read_image(&first)?;
            let two = read_image(&second)?;
            let text = 108 * 160..135 * 160;
            assert!(one[text.clone()] != two[text], "duplicate {name} text");
        }
    }
    Ok(())
}

#[test]
fn both_evolution_messages_survive_the_next_turn() -> Result<()> {
    check_pair(Evolution::DuringBattle, &[])
}

#[test]
fn both_evolution_messages_survive_the_battle_exit() -> Result<()> {
    check_pair(Evolution::AfterBattle, &[])
}

#[test]
fn a_later_evolution_preserves_the_first_cancellation() -> Result<()> {
    check_pair(Evolution::DuringBattle, &[1])
}

#[test]
fn a_later_cancellation_preserves_the_first_evolution() -> Result<()> {
    check_pair(Evolution::AfterBattle, &[2])
}

#[test]
fn both_cancellation_messages_survive_the_next_turn() -> Result<()> {
    check_pair(Evolution::DuringBattle, &[1, 2])
}

#[test]
fn both_cancellation_messages_survive_the_battle_exit() -> Result<()> {
    check_pair(Evolution::AfterBattle, &[1, 2])
}
