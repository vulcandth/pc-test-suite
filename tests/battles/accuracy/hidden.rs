use super::*;

fn avoid(setup: Move, movement: Move) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [setup]), mon(SNORLAX, [movement]))?;
    let t = b.turn(setup, movement)?;
    assert_eq!(t.first, Player);
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.before.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn fly_avoids_aerial_ace() -> Result<()> {
    avoid(FLY, AERIAL_ACE)
}

#[test]
fn dig_avoids_aerial_ace() -> Result<()> {
    avoid(DIG, AERIAL_ACE)
}

#[test]
fn fly_avoids_swift() -> Result<()> {
    avoid(FLY, SWIFT)
}

#[test]
fn dig_avoids_swift() -> Result<()> {
    avoid(DIG, SWIFT)
}

#[test]
fn fly_avoids_feint_attack() -> Result<()> {
    avoid(FLY, FEINT_ATTACK)
}

#[test]
fn dig_avoids_feint_attack() -> Result<()> {
    avoid(DIG, FEINT_ATTACK)
}

#[test]
fn fly_avoids_aura_sphere() -> Result<()> {
    avoid(FLY, AURA_SPHERE)
}

#[test]
fn dig_avoids_aura_sphere() -> Result<()> {
    avoid(DIG, AURA_SPHERE)
}

#[test]
fn fly_avoids_disarm_voice() -> Result<()> {
    avoid(FLY, DISARM_VOICE)
}

#[test]
fn dig_avoids_disarm_voice() -> Result<()> {
    avoid(DIG, DISARM_VOICE)
}

#[test]
fn fly_avoids_tackle() -> Result<()> {
    avoid(FLY, TACKLE)
}

#[test]
fn dig_avoids_tackle() -> Result<()> {
    avoid(DIG, TACKLE)
}

#[test]
fn fly_avoids_body_slam() -> Result<()> {
    avoid(FLY, BODY_SLAM)
}

#[test]
fn dig_avoids_body_slam() -> Result<()> {
    avoid(DIG, BODY_SLAM)
}

#[test]
fn fly_avoids_stomp() -> Result<()> {
    avoid(FLY, STOMP)
}

#[test]
fn dig_avoids_stomp() -> Result<()> {
    avoid(DIG, STOMP)
}

#[test]
fn fly_avoids_earthquake() -> Result<()> {
    avoid(FLY, EARTHQUAKE)
}

#[test]
fn fly_avoids_magnitude() -> Result<()> {
    avoid(FLY, MAGNITUDE)
}

#[test]
fn dig_avoids_gust() -> Result<()> {
    avoid(DIG, GUST)
}

#[test]
fn dig_avoids_thunder() -> Result<()> {
    avoid(DIG, THUNDER)
}

#[test]
fn dig_avoids_hurricane() -> Result<()> {
    avoid(DIG, HURRICANE)
}

#[test]
fn dig_avoids_bulldoze() -> Result<()> {
    avoid(DIG, BULLDOZE)
}

fn reach(setup: Move, movement: Move, stage: i8, roll: u8, hit: bool) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [setup]), mon(SNORLAX, [movement]))
        .stage(Opponent, Accuracy, stage)
        .start()?;
    let t = b.accuracy_roll(Opponent, roll).turn(setup, movement)?;
    assert_eq!(t.first, Player);
    assert_eq!(t.accuracy_checks[0].movement, movement);
    assert_eq!(t.after.player.hp < t.before.player.hp, hit);
    Ok(())
}

#[test]
fn gust_can_hit_during_fly() -> Result<()> {
    reach(FLY, GUST, 0, 99, true)
}

#[test]
fn gust_can_miss_during_fly() -> Result<()> {
    reach(FLY, GUST, -1, 99, false)
}

#[test]
fn thunder_can_hit_during_fly() -> Result<()> {
    reach(FLY, THUNDER, 0, 69, true)
}

#[test]
fn thunder_can_miss_during_fly() -> Result<()> {
    reach(FLY, THUNDER, -1, 69, false)
}

#[test]
fn hurricane_can_hit_during_fly() -> Result<()> {
    reach(FLY, HURRICANE, 0, 69, true)
}

#[test]
fn hurricane_can_miss_during_fly() -> Result<()> {
    reach(FLY, HURRICANE, -1, 69, false)
}

#[test]
fn earthquake_can_hit_during_dig() -> Result<()> {
    reach(DIG, EARTHQUAKE, 0, 99, true)
}

#[test]
fn earthquake_can_miss_during_dig() -> Result<()> {
    reach(DIG, EARTHQUAKE, -1, 99, false)
}

#[test]
fn magnitude_can_hit_during_dig() -> Result<()> {
    reach(DIG, MAGNITUDE, 0, 99, true)
}

#[test]
fn magnitude_can_miss_during_dig() -> Result<()> {
    reach(DIG, MAGNITUDE, -1, 99, false)
}

fn rain(setup: Move, movement: Move, hit: bool) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [setup, RAIN_DANCE]),
        mon(SNORLAX, [movement, SPLASH]),
    )
    .stage(Opponent, Accuracy, -6)
    .start()?;
    b.turn(RAIN_DANCE, SPLASH)?;
    let t = b.turn(setup, movement)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.player.hp < t.before.player.hp, hit);
    Ok(())
}

#[test]
fn thunder_in_rain_reaches_a_flying_target() -> Result<()> {
    rain(FLY, THUNDER, true)
}

#[test]
fn thunder_in_rain_cannot_reach_an_underground_target() -> Result<()> {
    rain(DIG, THUNDER, false)
}

#[test]
fn hurricane_in_rain_reaches_a_flying_target() -> Result<()> {
    rain(FLY, HURRICANE, true)
}

#[test]
fn hurricane_in_rain_cannot_reach_an_underground_target() -> Result<()> {
    rain(DIG, HURRICANE, false)
}

fn guard(setup: Move, ability: Ability, hit: bool) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [setup]), mon(MACHOP, [TACKLE]).ability(ability))?;
    let t = b.turn(setup, TACKLE)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.player.hp < t.before.player.hp, hit);
    Ok(())
}

#[test]
fn no_guard_reaches_a_target_during_fly() -> Result<()> {
    guard(FLY, ability::NO_GUARD, true)
}

#[test]
fn guts_cannot_reach_a_target_during_fly() -> Result<()> {
    guard(FLY, ability::GUTS, false)
}

#[test]
fn no_guard_reaches_a_target_during_dig() -> Result<()> {
    guard(DIG, ability::NO_GUARD, true)
}

#[test]
fn guts_cannot_reach_a_target_during_dig() -> Result<()> {
    guard(DIG, ability::GUTS, false)
}

fn toxic(setup: Move, species: Species, status: Status) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [setup]), mon(species, [TOXIC]))
        .stage(Opponent, Accuracy, -6)
        .start()?;
    let t = b.turn(setup, TOXIC)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.player.status, status);
    Ok(())
}

#[test]
fn poison_type_toxic_reaches_a_target_during_fly() -> Result<()> {
    toxic(FLY, BULBASAUR, Status::Toxic)
}

#[test]
fn normal_type_toxic_cannot_reach_a_target_during_fly() -> Result<()> {
    toxic(FLY, EEVEE, Status::Healthy)
}

#[test]
fn poison_type_toxic_reaches_a_target_during_dig() -> Result<()> {
    toxic(DIG, BULBASAUR, Status::Toxic)
}

#[test]
fn normal_type_toxic_cannot_reach_a_target_during_dig() -> Result<()> {
    toxic(DIG, EEVEE, Status::Healthy)
}

#[test]
fn poison_type_toxic_ignores_an_accuracy_drop() -> Result<()> {
    toxic(SPLASH, BULBASAUR, Status::Toxic)
}

#[test]
fn protect_stops_poison_type_toxic() -> Result<()> {
    toxic(PROTECT, BULBASAUR, Status::Healthy)
}

fn minimize(movement: Move, setup: Move, roll: Option<u8>, hit: bool) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [setup, SPLASH]), mon(SNORLAX, [movement, SPLASH]))
        .stage(Opponent, Accuracy, -6)
        .start()?;
    b.turn(setup, SPLASH)?;
    assert_eq!(
        b.player().stage(Evasion),
        if setup == MINIMIZE { 2 } else { 1 }
    );
    if let Some(value) = roll {
        b.accuracy_roll(Opponent, value);
    }
    let t = b.turn(SPLASH, movement)?;
    assert_eq!(t.accuracy_checks.is_empty(), roll.is_none());
    assert_eq!(t.after.player.hp < t.before.player.hp, hit);
    Ok(())
}

#[test]
fn stomp_skips_the_roll_after_minimize() -> Result<()> {
    minimize(STOMP, MINIMIZE, None, true)
}

#[test]
fn stomp_can_miss_after_double_team() -> Result<()> {
    minimize(STOMP, DOUBLE_TEAM, Some(99), false)
}

#[test]
fn body_slam_skips_the_roll_after_minimize() -> Result<()> {
    minimize(BODY_SLAM, MINIMIZE, None, true)
}

#[test]
fn body_slam_can_miss_after_double_team() -> Result<()> {
    minimize(BODY_SLAM, DOUBLE_TEAM, Some(99), false)
}

#[test]
fn tackle_can_hit_after_minimize() -> Result<()> {
    minimize(TACKLE, MINIMIZE, Some(32), true)
}

#[test]
fn tackle_can_miss_after_minimize() -> Result<()> {
    minimize(TACKLE, MINIMIZE, Some(33), false)
}

fn damage(setup: Move, movement: Move) -> Result<(Battle, u16)> {
    let mut b = Battle::new(mon(MEW, [setup]), mon(EEVEE, [movement]))?;
    if movement == MAGNITUDE {
        b.rolls([128]);
    }
    if setup != MINIMIZE {
        b.accuracy_roll(Opponent, 0);
    }
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(setup, movement)?;
    let amount = t.before.player.hp - t.after.player.hp;
    assert!(amount > 0);
    Ok((b, amount))
}

fn compare(setup: Move, movement: Move, multiplier: u16) -> Result<()> {
    let (_ordinary, base) = damage(SPLASH, movement)?;
    let (_special, actual) = damage(setup, movement)?;
    assert_eq!(actual, base * multiplier);
    Ok(())
}

#[test]
fn body_slam_does_double_damage_after_minimize() -> Result<()> {
    compare(MINIMIZE, BODY_SLAM, 2)
}

#[test]
fn magnitude_does_double_damage_during_dig() -> Result<()> {
    compare(DIG, MAGNITUDE, 2)
}

#[test]
fn thunder_does_standard_damage_during_fly() -> Result<()> {
    compare(FLY, THUNDER, 1)
}

#[test]
fn hurricane_does_standard_damage_during_fly() -> Result<()> {
    compare(FLY, HURRICANE, 1)
}
