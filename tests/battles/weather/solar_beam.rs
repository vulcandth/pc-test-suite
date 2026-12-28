use super::*;

// The base power is 120 in clear weather. A penalty of 50 percent gives 60.
fn beam(side: Side, setup: Move, held: Item, charge: bool, expected: u16) -> Result<()> {
    let user = mon(RAICHU, [SPLASH, SOLAR_BEAM])
        .ability(ability::NO_GUARD)
        .item(held);
    let other = observer(MEW, setup);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, setup)?;
    let action = if charge {
        let t = play(&mut b, side, SOLAR_BEAM, SPLASH)?;
        assert!(t.after.active(side).charging());
        assert!(t.hits.is_empty());
        Continue
    } else {
        SOLAR_BEAM.into()
    };
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.before.weather, weather(setup));
    let attacker = t.after.active(side);
    assert!(!attacker.charging());
    assert_eq!(
        attacker.item,
        if setup == SUNNY_DAY {
            held
        } else {
            item::NO_ITEM
        }
    );
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

#[test]
fn player_solar_beam_in_clear_weather() -> Result<()> {
    beam(Player, SPLASH, item::NO_ITEM, true, 54)
}

#[test]
fn player_solar_beam_with_herb_in_clear_weather() -> Result<()> {
    beam(Player, SPLASH, item::POWER_HERB, false, 54)
}

#[test]
fn player_solar_beam_in_sun() -> Result<()> {
    beam(Player, SUNNY_DAY, item::NO_ITEM, false, 54)
}

#[test]
fn player_solar_beam_with_herb_in_sun() -> Result<()> {
    beam(Player, SUNNY_DAY, item::POWER_HERB, false, 54)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_in_rain() -> Result<()> {
    beam(Player, RAIN_DANCE, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_with_herb_in_rain() -> Result<()> {
    beam(Player, RAIN_DANCE, item::POWER_HERB, false, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_in_sand() -> Result<()> {
    beam(Player, SANDSTORM, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_with_herb_in_sand() -> Result<()> {
    beam(Player, SANDSTORM, item::POWER_HERB, false, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_in_hail() -> Result<()> {
    beam(Player, HAIL, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn player_solar_beam_with_herb_in_hail() -> Result<()> {
    beam(Player, HAIL, item::POWER_HERB, false, 28)
}

#[test]
fn opponent_solar_beam_in_clear_weather() -> Result<()> {
    beam(Opponent, SPLASH, item::NO_ITEM, true, 54)
}

#[test]
fn opponent_solar_beam_with_herb_in_clear_weather() -> Result<()> {
    beam(Opponent, SPLASH, item::POWER_HERB, false, 54)
}

#[test]
fn opponent_solar_beam_in_sun() -> Result<()> {
    beam(Opponent, SUNNY_DAY, item::NO_ITEM, false, 54)
}

#[test]
fn opponent_solar_beam_with_herb_in_sun() -> Result<()> {
    beam(Opponent, SUNNY_DAY, item::POWER_HERB, false, 54)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_in_rain() -> Result<()> {
    beam(Opponent, RAIN_DANCE, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_with_herb_in_rain() -> Result<()> {
    beam(Opponent, RAIN_DANCE, item::POWER_HERB, false, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_in_sand() -> Result<()> {
    beam(Opponent, SANDSTORM, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_with_herb_in_sand() -> Result<()> {
    beam(Opponent, SANDSTORM, item::POWER_HERB, false, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_in_hail() -> Result<()> {
    beam(Opponent, HAIL, item::NO_ITEM, true, 28)
}

#[test]
#[ignore = "Solar Beam keeps full power in rain, sand, and hail. See docs/regressions.md."]
fn opponent_solar_beam_with_herb_in_hail() -> Result<()> {
    beam(Opponent, HAIL, item::POWER_HERB, false, 28)
}
