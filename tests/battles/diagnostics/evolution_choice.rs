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
    assert!(before != choice);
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
