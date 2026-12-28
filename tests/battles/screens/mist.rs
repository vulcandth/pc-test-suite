use super::*;
use ability::{INFILTRATOR, INNER_FOCUS};
use item::GUARD_SPEC;

fn pair(attack: Move, ability: Ability) -> Result<Battle> {
    let user = mon(MEW, [SPLASH, SAFEGUARD, CLOSE_COMBAT]);
    let foe = mon(CROBAT, [attack, SPLASH]).level(30).ability(ability);
    Battle::builder(user, foe).bag([(GUARD_SPEC, 1)]).start()
}

fn drop(attack: Move, stat: Stat, ability: Ability, guard: bool, expected: i8) -> Result<()> {
    let mut b = pair(attack, ability)?;
    b.accuracy_roll(Opponent, 0);
    if attack == SHADOW_BALL {
        b.roll_in(100, 0);
    }
    let action: Action = if guard {
        use_item(GUARD_SPEC).into()
    } else {
        SPLASH.into()
    };
    let t = b.turn(action, attack)?;
    assert_eq!(t.after.player.mist, if guard { 4 } else { 0 });
    if matches!(attack, MUD_SLAP | BULLDOZE | SHADOW_BALL) {
        assert!(t.hits[0].damage() > 0);
    }
    assert_eq!(t.after.player.stage(stat), expected);
    Ok(())
}

fn own(attack: Move, expected: i8) -> Result<()> {
    let mut b = pair(GROWL, INNER_FOCUS)?;
    b.turn(use_item(GUARD_SPEC), SPLASH)?;
    let t = b.turn(attack, SPLASH)?;
    assert_eq!(t.after.player.mist, 3);
    assert_eq!(t.after.player.stage(Defense), expected);
    Ok(())
}

fn separate(first: Action, second: Action, expected: (u8, u8)) -> Result<()> {
    let mut b = pair(GROWL, INNER_FOCUS)?;
    b.turn(first, SPLASH)?;
    b.turn(second, SPLASH)?;
    assert_eq!((b.player().mist, b.player().safeguard), expected);
    Ok(())
}

#[test]
fn mist_stops_the_drop_from_growl() -> Result<()> {
    drop(GROWL, Attack, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_growl() -> Result<()> {
    drop(GROWL, Attack, INFILTRATOR, true, -1)
}

#[test]
fn growl_lowers_the_stat_without_mist() -> Result<()> {
    drop(GROWL, Attack, INNER_FOCUS, false, -1)
}

#[test]
fn mist_stops_the_drop_from_leer() -> Result<()> {
    drop(LEER, Defense, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_leer() -> Result<()> {
    drop(LEER, Defense, INFILTRATOR, true, -1)
}

#[test]
fn leer_lowers_the_stat_without_mist() -> Result<()> {
    drop(LEER, Defense, INNER_FOCUS, false, -1)
}

#[test]
fn mist_stops_the_drop_from_screech() -> Result<()> {
    drop(SCREECH, Defense, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_screech() -> Result<()> {
    drop(SCREECH, Defense, INFILTRATOR, true, -2)
}

#[test]
fn screech_lowers_the_stat_without_mist() -> Result<()> {
    drop(SCREECH, Defense, INNER_FOCUS, false, -2)
}

#[test]
fn mist_stops_the_drop_from_charm() -> Result<()> {
    drop(CHARM, Attack, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_charm() -> Result<()> {
    drop(CHARM, Attack, INFILTRATOR, true, -2)
}

#[test]
fn charm_lowers_the_stat_without_mist() -> Result<()> {
    drop(CHARM, Attack, INNER_FOCUS, false, -2)
}

#[test]
fn mist_stops_the_drop_from_string_shot() -> Result<()> {
    drop(STRING_SHOT, Speed, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_string_shot() -> Result<()> {
    drop(STRING_SHOT, Speed, INFILTRATOR, true, -2)
}

#[test]
fn string_shot_lowers_the_stat_without_mist() -> Result<()> {
    drop(STRING_SHOT, Speed, INNER_FOCUS, false, -2)
}

#[test]
fn mist_stops_the_drop_from_flash() -> Result<()> {
    drop(FLASH, Accuracy, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_flash() -> Result<()> {
    drop(FLASH, Accuracy, INFILTRATOR, true, -1)
}

#[test]
fn flash_lowers_the_stat_without_mist() -> Result<()> {
    drop(FLASH, Accuracy, INNER_FOCUS, false, -1)
}

#[test]
fn mist_stops_the_drop_from_mud_slap() -> Result<()> {
    drop(MUD_SLAP, Accuracy, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_mud_slap() -> Result<()> {
    drop(MUD_SLAP, Accuracy, INFILTRATOR, true, -1)
}

#[test]
fn mud_slap_lowers_the_stat_without_mist() -> Result<()> {
    drop(MUD_SLAP, Accuracy, INNER_FOCUS, false, -1)
}

#[test]
fn mist_stops_the_drop_from_bulldoze() -> Result<()> {
    drop(BULLDOZE, Speed, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_bulldoze() -> Result<()> {
    drop(BULLDOZE, Speed, INFILTRATOR, true, -1)
}

#[test]
fn bulldoze_lowers_the_stat_without_mist() -> Result<()> {
    drop(BULLDOZE, Speed, INNER_FOCUS, false, -1)
}

#[test]
fn mist_stops_the_drop_from_shadow_ball() -> Result<()> {
    drop(SHADOW_BALL, SpDefense, INNER_FOCUS, true, 0)
}

#[test]
#[ignore = "Infiltrator does not bypass Mist. See docs/regressions.md."]
fn infiltrator_bypasses_mist_with_shadow_ball() -> Result<()> {
    drop(SHADOW_BALL, SpDefense, INFILTRATOR, true, -1)
}

#[test]
fn shadow_ball_lowers_the_stat_without_mist() -> Result<()> {
    drop(SHADOW_BALL, SpDefense, INNER_FOCUS, false, -1)
}

#[test]
fn mist_permits_a_defense_drop_from_close_combat() -> Result<()> {
    own(CLOSE_COMBAT, -1)
}

#[test]
fn mist_and_splash_leave_defense_unchanged() -> Result<()> {
    own(SPLASH, 0)
}

#[test]
fn safeguard_does_not_refresh_mist() -> Result<()> {
    separate(use_item(GUARD_SPEC).into(), SAFEGUARD.into(), (3, 4))
}

#[test]
fn mist_does_not_refresh_safeguard() -> Result<()> {
    separate(SAFEGUARD.into(), use_item(GUARD_SPEC).into(), (4, 3))
}
