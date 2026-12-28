use super::*;

fn effort(start: [u8; 6], held: Item, expected: u8) -> Result<()> {
    let b = level_up(mon(MEW, [QUICK_ATTACK]).evs(start).item(held))?;
    assert_eq!(
        b.evs(Player, 1)?,
        [start[0], start[1], start[2], expected, start[4], start[5]]
    );
    Ok(())
}

#[test]
fn speed_can_reach_252() -> Result<()> {
    effort([0, 0, 0, 251, 0, 0], item::NO_ITEM, 252)
}

#[test]
fn speed_cannot_exceed_252() -> Result<()> {
    effort([0, 0, 0, 252, 0, 0], item::NO_ITEM, 252)
}

#[test]
fn a_large_bonus_stops_at_252() -> Result<()> {
    effort([0, 0, 0, 250, 0, 0], item::POWER_ANKLET, 252)
}

#[test]
fn a_smaller_total_gets_the_full_bonus() -> Result<()> {
    effort([0, 0, 0, 240, 0, 0], item::POWER_ANKLET, 249)
}

#[test]
fn the_total_can_reach_510() -> Result<()> {
    effort([252, 252, 0, 5, 0, 0], item::NO_ITEM, 6)
}

#[test]
fn the_total_cannot_exceed_510() -> Result<()> {
    effort([252, 252, 0, 6, 0, 0], item::NO_ITEM, 6)
}

#[test]
fn the_total_limit_trims_a_bonus() -> Result<()> {
    effort([252, 252, 0, 0, 0, 0], item::POWER_ANKLET, 6)
}

#[test]
fn the_bonus_fits_exactly_at_510() -> Result<()> {
    effort([252, 249, 0, 0, 0, 0], item::POWER_ANKLET, 9)
}

#[test]
fn level_100_still_gains_effort() -> Result<()> {
    let b = level_up(mon(MEW, [QUICK_ATTACK]).level(100))?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn no_effort_at_level_100_without_a_knockout() -> Result<()> {
    let mut b = trainer(mon(MEW, [SPLASH]).level(100))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?, [0; 6]);
    Ok(())
}

#[test]
fn a_successful_capture_gives_speed() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), target())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn a_failed_capture_gives_no_effort() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(b.evs(Player, 1)?, [0; 6]);
    Ok(())
}
