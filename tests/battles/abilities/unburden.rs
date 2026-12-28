use pc_test_suite::prelude::*;

#[test]
fn doubles_speed_after_the_berry_is_used() -> Result<()> {
    let mut b = Battle::new(
        mon(HITMONLEE, [SPLASH])
            .ability(ability::UNBURDEN)
            .item(item::ORAN_BERRY)
            .hp(20),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, 2 * b.player().speed);
    Ok(())
}

#[test]
fn no_boost_when_the_berry_remains() -> Result<()> {
    let mut b = Battle::new(
        mon(HITMONLEE, [SPLASH])
            .ability(ability::UNBURDEN)
            .item(item::ORAN_BERRY),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}

#[test]
fn no_boost_when_the_user_starts_without_an_item() -> Result<()> {
    let mut b = Battle::new(
        mon(HITMONLEE, [SPLASH]).ability(ability::UNBURDEN).hp(20),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}
