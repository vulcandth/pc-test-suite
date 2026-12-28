use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(MAGIKARP, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        mon(JOLTEON, [SPLASH]),
    )
}

#[test]
fn changes_speed_order() -> Result<()> {
    let mut b = battle()?;
    b.turn(RAIN_DANCE, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn does_not_change_speed_without_rain() -> Result<()> {
    let mut b = battle()?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn doubles_speed_during_rain_dance() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, 2 * b.player().speed);
    Ok(())
}

#[test]
fn keeps_normal_speed_in_clear_weather() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}
