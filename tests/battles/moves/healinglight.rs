use pc_test_suite::prelude::*;

fn heal(weather: Move, amount: u16) -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [HEALINGLIGHT, SPLASH]).hp(10),
        mon(SNORLAX, [weather, GROWL]),
    )?;
    b.turn(SPLASH, weather)?;
    let t = b.turn(HEALINGLIGHT, GROWL)?;
    assert_eq!(b.player().max_hp, 120);
    assert_eq!(b.player().hp - t.before.player.hp, amount);
    Ok(())
}

#[test]
fn clear_weather_restores_half() -> Result<()> {
    heal(SPLASH, 60)
}

#[test]
fn sun_restores_two_thirds() -> Result<()> {
    heal(SUNNY_DAY, 80)
}

#[test]
fn rain_restores_one_quarter() -> Result<()> {
    heal(RAIN_DANCE, 30)
}
