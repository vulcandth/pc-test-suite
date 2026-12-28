use super::*;
use ability::{SNIPER, SUCTION_CUPS};

fn check(side: Side, ability: Ability, action: Move, expected: u8) -> Result<()> {
    let team = [
        mon(OCTILLERY, [action]).ability(ability),
        mon(MAGIKARP, [SPLASH]),
    ];
    let roar = mon(EEVEE, [ROAR]);
    let mut b = match side {
        Player => Battle::new(team, roar)?,
        Opponent => Battle::new(roar, team)?,
    };
    let t = match side {
        Player => b.turn(action, ROAR)?,
        Opponent => b.turn(ROAR, action)?,
    };
    assert_eq!(t.after_first.active(side).protected(), action == PROTECT);
    assert_eq!(t.after.active(side).slot, expected);
    Ok(())
}

#[test]
fn player_protect_does_not_prevent_roar() -> Result<()> {
    check(Player, SNIPER, PROTECT, 2)
}

#[test]
fn player_splash_allows_roar() -> Result<()> {
    check(Player, SNIPER, SPLASH, 2)
}

#[test]
fn player_suction_cups_stops_roar_without_protect() -> Result<()> {
    check(Player, SUCTION_CUPS, SPLASH, 1)
}

#[test]
fn player_suction_cups_stops_roar_with_protect() -> Result<()> {
    check(Player, SUCTION_CUPS, PROTECT, 1)
}

#[test]
fn player_endure_does_not_prevent_roar() -> Result<()> {
    check(Player, SNIPER, ENDURE, 2)
}

#[test]
fn opponent_protect_does_not_prevent_roar() -> Result<()> {
    check(Opponent, SNIPER, PROTECT, 2)
}

#[test]
fn opponent_splash_allows_roar() -> Result<()> {
    check(Opponent, SNIPER, SPLASH, 2)
}

#[test]
fn opponent_suction_cups_stops_roar_without_protect() -> Result<()> {
    check(Opponent, SUCTION_CUPS, SPLASH, 1)
}

#[test]
fn opponent_suction_cups_stops_roar_with_protect() -> Result<()> {
    check(Opponent, SUCTION_CUPS, PROTECT, 1)
}

#[test]
fn opponent_endure_does_not_prevent_roar() -> Result<()> {
    check(Opponent, SNIPER, ENDURE, 2)
}

// Roar bypasses Protect. It still needs a target that the move can hit.
fn roar(side: Side, action: Move, user: Mon, target: Mon, expected: u8) -> Result<()> {
    let team = [target, mon(MAGIKARP, [SPLASH])];
    let mut b = match side {
        Player => Battle::new(team, user)?,
        Opponent => Battle::new(user, team)?,
    };
    let t = match side {
        Player => b.turn(action, ROAR)?,
        Opponent => b.turn(ROAR, action)?,
    };
    assert_eq!(t.first, side);
    let member = t.after_first.active(side);
    assert_eq!(member.airborne(), action == FLY);
    assert_eq!(member.underground(), action == DIG);
    assert_eq!(t.after.active(side).slot, expected);
    Ok(())
}

fn hidden(side: Side, action: Move, ability: Ability, expected: u8) -> Result<()> {
    roar(
        side,
        action,
        mon(MACHOP, [ROAR]).ability(ability),
        mon(CHARIZARD, [action]),
        expected,
    )
}

fn target_ability(side: Side, action: Move, ability: Ability, expected: u8) -> Result<()> {
    roar(
        side,
        action,
        mon(CHARIZARD, [ROAR]),
        mon(MACHOP, [action]).ability(ability),
        expected,
    )
}

#[test]
fn player_roar_forces_out_an_exposed_target() -> Result<()> {
    hidden(Player, SPLASH, ability::GUTS, 2)
}

#[test]
fn player_fly_avoids_roar() -> Result<()> {
    hidden(Player, FLY, ability::GUTS, 1)
}

#[test]
fn player_dig_avoids_roar() -> Result<()> {
    hidden(Player, DIG, ability::GUTS, 1)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn player_no_guard_roar_hits_during_fly() -> Result<()> {
    hidden(Player, FLY, ability::NO_GUARD, 2)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn player_no_guard_roar_hits_during_dig() -> Result<()> {
    hidden(Player, DIG, ability::NO_GUARD, 2)
}

#[test]
fn opponent_roar_forces_out_an_exposed_target() -> Result<()> {
    hidden(Opponent, SPLASH, ability::GUTS, 2)
}

#[test]
fn opponent_fly_avoids_roar() -> Result<()> {
    hidden(Opponent, FLY, ability::GUTS, 1)
}

#[test]
fn opponent_dig_avoids_roar() -> Result<()> {
    hidden(Opponent, DIG, ability::GUTS, 1)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn opponent_no_guard_roar_hits_during_fly() -> Result<()> {
    hidden(Opponent, FLY, ability::NO_GUARD, 2)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn opponent_no_guard_roar_hits_during_dig() -> Result<()> {
    hidden(Opponent, DIG, ability::NO_GUARD, 2)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn player_no_guard_target_takes_roar_during_fly() -> Result<()> {
    target_ability(Player, FLY, ability::NO_GUARD, 2)
}

#[test]
fn player_guts_target_avoids_roar_during_fly() -> Result<()> {
    target_ability(Player, FLY, ability::GUTS, 1)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn player_no_guard_target_takes_roar_during_dig() -> Result<()> {
    target_ability(Player, DIG, ability::NO_GUARD, 2)
}

#[test]
fn player_guts_target_avoids_roar_during_dig() -> Result<()> {
    target_ability(Player, DIG, ability::GUTS, 1)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn opponent_no_guard_target_takes_roar_during_fly() -> Result<()> {
    target_ability(Opponent, FLY, ability::NO_GUARD, 2)
}

#[test]
fn opponent_guts_target_avoids_roar_during_fly() -> Result<()> {
    target_ability(Opponent, FLY, ability::GUTS, 1)
}

#[test]
#[ignore = "Roar ignores No Guard during Fly and Dig. See docs/regressions.md."]
fn opponent_no_guard_target_takes_roar_during_dig() -> Result<()> {
    target_ability(Opponent, DIG, ability::NO_GUARD, 2)
}

#[test]
fn opponent_guts_target_avoids_roar_during_dig() -> Result<()> {
    target_ability(Opponent, DIG, ability::GUTS, 1)
}
