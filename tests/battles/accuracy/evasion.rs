use super::*;
use ability::*;

fn keen_eye() -> Mon {
    mon(PIDGEY, [SPLASH, FOCUS_BLAST]).ability(KEEN_EYE)
}

fn big_pecks() -> Mon {
    mon(PIDGEY, [SPLASH, FOCUS_BLAST]).ability(BIG_PECKS)
}

fn illuminate() -> Mon {
    mon(STARMIE, [SPLASH, FOCUS_BLAST]).ability(ILLUMINATE)
}

fn natural_cure() -> Mon {
    mon(STARMIE, [SPLASH, FOCUS_BLAST]).ability(NATURAL_CURE)
}

fn minds_eye() -> Mon {
    mon(URSALUNA, [SPLASH, FOCUS_BLAST])
        .form(form::BLOODMOON)
        .ability(MINDS_EYE)
}

fn guts() -> Mon {
    mon(URSALUNA, [SPLASH, FOCUS_BLAST]).ability(GUTS)
}

fn unaware() -> Mon {
    mon(CLEFABLE, [SPLASH, FOCUS_BLAST]).ability(UNAWARE)
}

fn magic_guard() -> Mon {
    mon(CLEFABLE, [SPLASH, FOCUS_BLAST]).ability(MAGIC_GUARD)
}

// Shuckle can use Double Team with or without Contrary.
fn focus(attacker: Mon, ability: Ability, roll: u8, limit: u8, hit: bool) -> Result<()> {
    let mut b = Battle::new(
        attacker,
        mon(SHUCKLE, [DOUBLE_TEAM, SPLASH]).ability(ability),
    )?;
    b.turn(SPLASH, DOUBLE_TEAM)?;
    assert_eq!(
        b.opponent().stage(Evasion),
        if ability == CONTRARY { -1 } else { 1 }
    );
    let t = b.accuracy_roll(Player, roll).turn(FOCUS_BLAST, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn keen_eye_ignores_an_evasion_boost() -> Result<()> {
    focus(keen_eye(), GLUTTONY, 69, 70, true)
}

#[test]
#[ignore = "A decrease in evasion increases the accuracy of Focus Blast. See docs/regressions.md."]
fn keen_eye_ignores_an_evasion_drop() -> Result<()> {
    focus(keen_eye(), CONTRARY, 70, 70, false)
}

#[test]
fn keen_eye_does_not_make_focus_blast_infallible() -> Result<()> {
    focus(keen_eye(), GLUTTONY, 70, 70, false)
}

#[test]
fn big_pecks_uses_an_evasion_boost() -> Result<()> {
    focus(big_pecks(), GLUTTONY, 69, 52, false)
}

#[test]
fn big_pecks_uses_an_evasion_drop() -> Result<()> {
    focus(big_pecks(), CONTRARY, 70, 93, true)
}

#[test]
fn illuminate_ignores_an_evasion_boost() -> Result<()> {
    focus(illuminate(), GLUTTONY, 69, 70, true)
}

#[test]
#[ignore = "A decrease in evasion increases the accuracy of Focus Blast. See docs/regressions.md."]
fn illuminate_ignores_an_evasion_drop() -> Result<()> {
    focus(illuminate(), CONTRARY, 70, 70, false)
}

#[test]
fn illuminate_does_not_make_focus_blast_infallible() -> Result<()> {
    focus(illuminate(), GLUTTONY, 70, 70, false)
}

#[test]
fn natural_cure_uses_an_evasion_boost() -> Result<()> {
    focus(natural_cure(), GLUTTONY, 69, 52, false)
}

#[test]
fn natural_cure_uses_an_evasion_drop() -> Result<()> {
    focus(natural_cure(), CONTRARY, 70, 93, true)
}

#[test]
fn minds_eye_ignores_an_evasion_boost() -> Result<()> {
    focus(minds_eye(), GLUTTONY, 69, 70, true)
}

#[test]
#[ignore = "A decrease in evasion increases the accuracy of Focus Blast. See docs/regressions.md."]
fn minds_eye_ignores_an_evasion_drop() -> Result<()> {
    focus(minds_eye(), CONTRARY, 70, 70, false)
}

#[test]
fn minds_eye_does_not_make_focus_blast_infallible() -> Result<()> {
    focus(minds_eye(), GLUTTONY, 70, 70, false)
}

#[test]
fn guts_uses_an_evasion_boost() -> Result<()> {
    focus(guts(), GLUTTONY, 69, 52, false)
}

#[test]
fn guts_uses_an_evasion_drop() -> Result<()> {
    focus(guts(), CONTRARY, 70, 93, true)
}

#[test]
fn unaware_ignores_an_evasion_boost() -> Result<()> {
    focus(unaware(), GLUTTONY, 69, 70, true)
}

#[test]
fn unaware_ignores_an_evasion_drop() -> Result<()> {
    focus(unaware(), CONTRARY, 70, 70, false)
}

#[test]
fn unaware_does_not_make_focus_blast_infallible() -> Result<()> {
    focus(unaware(), GLUTTONY, 70, 70, false)
}

#[test]
fn magic_guard_uses_an_evasion_boost() -> Result<()> {
    focus(magic_guard(), GLUTTONY, 69, 52, false)
}

#[test]
fn magic_guard_uses_an_evasion_drop() -> Result<()> {
    focus(magic_guard(), CONTRARY, 70, 93, true)
}

fn target(
    attacker: Ability,
    defender: Ability,
    stage: i8,
    roll: u8,
    limit: u8,
    hit: bool,
) -> Result<()> {
    let mut b = Battle::builder(
        mon(GYARADOS, [ZAP_CANNON]).ability(attacker),
        mon(CLEFABLE, [SPLASH]).ability(defender),
    )
    .stage(Player, Accuracy, stage)
    .start()?;
    let t = b.accuracy_roll(Player, roll).turn(ZAP_CANNON, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn unaware_ignores_an_accuracy_boost() -> Result<()> {
    target(MOXIE, UNAWARE, 1, 50, 50, false)
}

#[test]
fn magic_guard_preserves_an_accuracy_boost() -> Result<()> {
    target(MOXIE, MAGIC_GUARD, 1, 50, 66, true)
}

#[test]
fn mold_breaker_restores_the_accuracy_boost() -> Result<()> {
    target(MOLD_BREAKER, UNAWARE, 1, 50, 66, true)
}

#[test]
fn unaware_ignores_an_accuracy_drop() -> Result<()> {
    target(MOXIE, UNAWARE, -1, 49, 50, true)
}

#[test]
fn magic_guard_preserves_an_accuracy_drop() -> Result<()> {
    target(MOXIE, MAGIC_GUARD, -1, 49, 37, false)
}

#[test]
fn mold_breaker_restores_the_accuracy_drop() -> Result<()> {
    target(MOLD_BREAKER, UNAWARE, -1, 49, 37, false)
}

fn identify(setup: Move, evasion: i8, roll: u8, limit: u8, hit: bool) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [setup, ZAP_CANNON]), mon(SNORLAX, [SPLASH]))
        .stage(Opponent, Evasion, evasion)
        .start()?;
    b.turn(setup, SPLASH)?;
    let t = b.accuracy_roll(Player, roll).turn(ZAP_CANNON, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn foresight_ignores_an_evasion_boost() -> Result<()> {
    identify(FORESIGHT, 1, 49, 50, true)
}

#[test]
fn an_unidentified_target_keeps_the_evasion_boost() -> Result<()> {
    identify(SPLASH, 1, 49, 37, false)
}

#[test]
fn foresight_preserves_an_evasion_drop() -> Result<()> {
    identify(FORESIGHT, -1, 50, 66, true)
}

#[test]
fn an_unidentified_target_keeps_the_evasion_drop() -> Result<()> {
    identify(SPLASH, -1, 50, 66, true)
}

#[test]
fn foresight_does_not_guarantee_a_hit() -> Result<()> {
    identify(FORESIGHT, 1, 50, 50, false)
}

#[test]
fn a_neutral_target_also_evades_on_50() -> Result<()> {
    identify(SPLASH, 0, 50, 50, false)
}
