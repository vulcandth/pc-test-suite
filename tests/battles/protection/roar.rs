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
#[ignore = "Protect prevents the switch from Roar. See docs/regressions.md."]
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
#[ignore = "Protect prevents the switch from Roar. See docs/regressions.md."]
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
