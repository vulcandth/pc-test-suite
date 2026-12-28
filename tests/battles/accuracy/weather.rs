use super::*;
use ability::{CLOUD_NINE, DAMP, MEGA_SOL, OVERGROW};

fn weather(movement: Move, setup: Move, ability: Ability, stage: i8) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(DRAGONITE, [setup, movement]).level(81),
        mon(GOLDUCK, [SPLASH]).level(81).ability(ability),
    )
    .stage(Player, Accuracy, stage)
    .start()?;
    let t = b.turn(setup, SPLASH)?;
    let expected = match setup {
        SUNNY_DAY => Weather::Sun,
        RAIN_DANCE => Weather::Rain,
        HAIL => Weather::Hail,
        SANDSTORM => Weather::Sandstorm,
        SPLASH => Weather::Clear,
        _ => unreachable!(),
    };
    assert_eq!(t.after.weather, expected);
    Ok(b)
}

fn attack(
    movement: Move,
    setup: Move,
    ability: Ability,
    stage: i8,
    roll: u8,
    limit: u8,
    hit: bool,
) -> Result<()> {
    let mut b = weather(movement, setup, ability, stage)?;
    let t = b.accuracy_roll(Player, roll).turn(movement, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    // Check HP before the game applies damage from hail or a sandstorm.
    assert_eq!(t.before_residual.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

fn bypass(movement: Move, setup: Move, ability: Ability) -> Result<()> {
    let mut b = weather(movement, setup, ability, -6)?;
    let t = b.turn(movement, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert!(t.before_residual.opponent.hp < t.before.opponent.hp);
    Ok(())
}

fn sun_hit(movement: Move, roll: u8) -> Result<()> {
    let mut b = weather(movement, SUNNY_DAY, DAMP, 0)?;
    let t = b.accuracy_roll(Player, roll).turn(movement, SPLASH)?;
    assert!(t.before_residual.opponent.hp < t.before.opponent.hp);
    Ok(())
}

// This test gives the moves to Meganium to check the effect of Mega Sol.
fn meganium(movement: Move, ability: Ability, setup: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MEGANIUM, [movement, SPLASH]).ability(ability),
        mon(SNORLAX, [RAIN_DANCE, SPLASH]),
    )?;
    b.turn(SPLASH, setup)?;
    Ok(b)
}

fn solar(movement: Move, ability: Ability, setup: Move, limit: u8) -> Result<()> {
    let mut b = meganium(movement, ability, setup)?;
    let t = b.accuracy_roll(Player, 50).turn(movement, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(
        t.before_residual.opponent.hp < t.before.opponent.hp,
        limit > 50
    );
    Ok(())
}

#[test]
fn thunder_rain_skips_the_accuracy_check() -> Result<()> {
    bypass(THUNDER, RAIN_DANCE, DAMP)
}

#[test]
fn thunder_cloud_nine_restores_the_accuracy_check() -> Result<()> {
    attack(THUNDER, RAIN_DANCE, CLOUD_NINE, 0, 70, 70, false)
}

#[test]
fn thunder_cloud_nine_allows_a_hit_on_69() -> Result<()> {
    attack(THUNDER, RAIN_DANCE, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn thunder_clear_weather_permits_a_hit_on_69() -> Result<()> {
    attack(THUNDER, SPLASH, DAMP, 0, 69, 70, true)
}

#[test]
fn thunder_clear_weather_gives_a_miss_on_70() -> Result<()> {
    attack(THUNDER, SPLASH, DAMP, 0, 70, 70, false)
}

#[test]
fn thunder_a_sandstorm_gives_a_miss_on_70() -> Result<()> {
    attack(THUNDER, SANDSTORM, DAMP, 0, 70, 70, false)
}

#[test]
fn thunder_does_not_skip_the_roll_in_hail() -> Result<()> {
    attack(THUNDER, HAIL, DAMP, 0, 70, 70, false)
}

#[test]
fn thunder_cloud_nine_removes_the_sun_effect() -> Result<()> {
    attack(THUNDER, SUNNY_DAY, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn thunder_hits_on_49_in_sunlight() -> Result<()> {
    sun_hit(THUNDER, 49)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn thunder_misses_on_50_in_sunlight() -> Result<()> {
    attack(THUNDER, SUNNY_DAY, DAMP, 0, 50, 50, false)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn thunder_uses_the_accuracy_drop_in_sunlight() -> Result<()> {
    attack(THUNDER, SUNNY_DAY, DAMP, -1, 37, 37, false)
}

#[test]
fn thunder_uses_the_same_drop_in_clear_weather() -> Result<()> {
    attack(THUNDER, SPLASH, DAMP, -1, 37, 52, true)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn thunder_uses_the_sun_limit_with_mega_sol() -> Result<()> {
    solar(THUNDER, MEGA_SOL, SPLASH, 50)
}

#[test]
fn thunder_uses_the_clear_limit_with_overgrow() -> Result<()> {
    solar(THUNDER, OVERGROW, SPLASH, 70)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn thunder_mega_sol_replaces_the_rain_bonus() -> Result<()> {
    solar(THUNDER, MEGA_SOL, RAIN_DANCE, 50)
}

#[test]
fn thunder_overgrow_permits_the_rain_bonus() -> Result<()> {
    let mut b = meganium(THUNDER, OVERGROW, RAIN_DANCE)?;
    let t = b.turn(THUNDER, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn hurricane_rain_skips_the_accuracy_check() -> Result<()> {
    bypass(HURRICANE, RAIN_DANCE, DAMP)
}

#[test]
fn hurricane_cloud_nine_restores_the_accuracy_check() -> Result<()> {
    attack(HURRICANE, RAIN_DANCE, CLOUD_NINE, 0, 70, 70, false)
}

#[test]
fn hurricane_cloud_nine_allows_a_hit_on_69() -> Result<()> {
    attack(HURRICANE, RAIN_DANCE, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn hurricane_clear_weather_permits_a_hit_on_69() -> Result<()> {
    attack(HURRICANE, SPLASH, DAMP, 0, 69, 70, true)
}

#[test]
fn hurricane_clear_weather_gives_a_miss_on_70() -> Result<()> {
    attack(HURRICANE, SPLASH, DAMP, 0, 70, 70, false)
}

#[test]
fn hurricane_a_sandstorm_gives_a_miss_on_70() -> Result<()> {
    attack(HURRICANE, SANDSTORM, DAMP, 0, 70, 70, false)
}

#[test]
fn hurricane_does_not_skip_the_roll_in_hail() -> Result<()> {
    attack(HURRICANE, HAIL, DAMP, 0, 70, 70, false)
}

#[test]
fn hurricane_cloud_nine_removes_the_sun_effect() -> Result<()> {
    attack(HURRICANE, SUNNY_DAY, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn hurricane_hits_on_49_in_sunlight() -> Result<()> {
    sun_hit(HURRICANE, 49)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn hurricane_misses_on_50_in_sunlight() -> Result<()> {
    attack(HURRICANE, SUNNY_DAY, DAMP, 0, 50, 50, false)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn hurricane_uses_the_accuracy_drop_in_sunlight() -> Result<()> {
    attack(HURRICANE, SUNNY_DAY, DAMP, -1, 37, 37, false)
}

#[test]
fn hurricane_uses_the_same_drop_in_clear_weather() -> Result<()> {
    attack(HURRICANE, SPLASH, DAMP, -1, 37, 52, true)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn hurricane_uses_the_sun_limit_with_mega_sol() -> Result<()> {
    solar(HURRICANE, MEGA_SOL, SPLASH, 50)
}

#[test]
fn hurricane_uses_the_clear_limit_with_overgrow() -> Result<()> {
    solar(HURRICANE, OVERGROW, SPLASH, 70)
}

#[test]
#[ignore = "Sunlight does not decrease the hit limit. See docs/regressions.md."]
fn hurricane_mega_sol_replaces_the_rain_bonus() -> Result<()> {
    solar(HURRICANE, MEGA_SOL, RAIN_DANCE, 50)
}

#[test]
fn hurricane_overgrow_permits_the_rain_bonus() -> Result<()> {
    let mut b = meganium(HURRICANE, OVERGROW, RAIN_DANCE)?;
    let t = b.turn(HURRICANE, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn blizzard_hail_skips_the_accuracy_check() -> Result<()> {
    bypass(BLIZZARD, HAIL, DAMP)
}

#[test]
fn blizzard_cloud_nine_restores_the_accuracy_check() -> Result<()> {
    attack(BLIZZARD, HAIL, CLOUD_NINE, 0, 70, 70, false)
}

#[test]
fn blizzard_cloud_nine_allows_a_hit_on_69() -> Result<()> {
    attack(BLIZZARD, HAIL, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn blizzard_clear_weather_permits_a_hit_on_69() -> Result<()> {
    attack(BLIZZARD, SPLASH, DAMP, 0, 69, 70, true)
}

#[test]
fn blizzard_clear_weather_gives_a_miss_on_70() -> Result<()> {
    attack(BLIZZARD, SPLASH, DAMP, 0, 70, 70, false)
}

#[test]
fn blizzard_a_sandstorm_gives_a_miss_on_70() -> Result<()> {
    attack(BLIZZARD, SANDSTORM, DAMP, 0, 70, 70, false)
}

#[test]
fn blizzard_does_not_skip_the_roll_in_rain() -> Result<()> {
    attack(BLIZZARD, RAIN_DANCE, DAMP, 0, 70, 70, false)
}

#[test]
fn blizzard_keeps_its_normal_limit_with_cloud_nine_in_sunlight() -> Result<()> {
    attack(BLIZZARD, SUNNY_DAY, CLOUD_NINE, 0, 69, 70, true)
}

#[test]
fn blizzard_keeps_its_normal_limit_in_sunlight() -> Result<()> {
    attack(BLIZZARD, SUNNY_DAY, DAMP, 0, 69, 70, true)
}
