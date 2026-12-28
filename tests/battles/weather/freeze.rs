use super::*;
use Status::{Freeze, Healthy};
use ability::{CLOUD_NINE, DAMP};

// The target acts first. A new freeze cannot thaw before the check.
fn attempt(
    side: Side,
    user: Mon,
    setup: Move,
    attack: Move,
    roll: u8,
    expected: Status,
) -> Result<()> {
    let other = mon(MACHOP, [attack, setup])
        .level(30)
        .ability(ability::NO_GUARD);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, setup)?;
    b.roll_in(100, roll);
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.first, side);
    assert_eq!(t.before.weather, weather(setup));
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn freeze(
    side: Side,
    setup: Move,
    attack: Move,
    ability: Ability,
    roll: u8,
    expected: Status,
) -> Result<()> {
    attempt(
        side,
        mon(GOLDUCK, [SPLASH]).ability(ability),
        setup,
        attack,
        roll,
        expected,
    )
}

fn safeguard(side: Side, setup: Move, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SAFEGUARD, SPLASH]),
        mon(MACHOP, [ICE_BEAM, setup]).ability(ability::NO_GUARD),
    )?;
    play(&mut b, side, SAFEGUARD, setup)?;
    b.roll_in(100, 0);
    let t = play(&mut b, side, SPLASH, ICE_BEAM)?;
    assert_eq!(t.before.active(side).safeguard, 4);
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn thaw(side: Side, roll: u8, expected: Status) -> Result<()> {
    let user = mon(EEVEE, [SPLASH]).status(Freeze);
    let mut b = battle(side, user, mon(MEW, [SUNNY_DAY]))?;
    b.roll_in(5, roll);
    let t = play(&mut b, side, SPLASH, SUNNY_DAY)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after_first.weather, Weather::Sun);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_sun_prevents_freeze_from_ice_beam() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_BEAM, DAMP, 0, Healthy)
}

#[test]
fn player_cloud_nine_permits_freeze_from_ice_beam_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_BEAM, CLOUD_NINE, 0, Freeze)
}

#[test]
fn player_ice_beam_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Player, SPLASH, ICE_BEAM, DAMP, 0, Freeze)
}

#[test]
fn player_ice_beam_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_BEAM, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_sun_prevents_freeze_from_ice_punch() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_PUNCH, DAMP, 0, Healthy)
}

#[test]
fn player_cloud_nine_permits_freeze_from_ice_punch_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_PUNCH, CLOUD_NINE, 0, Freeze)
}

#[test]
fn player_ice_punch_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Player, SPLASH, ICE_PUNCH, DAMP, 0, Freeze)
}

#[test]
fn player_ice_punch_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, ICE_PUNCH, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_sun_prevents_freeze_from_blizzard() -> Result<()> {
    freeze(Player, SUNNY_DAY, BLIZZARD, DAMP, 0, Healthy)
}

#[test]
fn player_cloud_nine_permits_freeze_from_blizzard_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, BLIZZARD, CLOUD_NINE, 0, Freeze)
}

#[test]
fn player_blizzard_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Player, SPLASH, BLIZZARD, DAMP, 0, Freeze)
}

#[test]
fn player_blizzard_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Player, SUNNY_DAY, BLIZZARD, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_ice_type_resists_freeze_in_sun() -> Result<()> {
    attempt(
        Player,
        mon(DEWGONG, [SPLASH]).ability(ability::THICK_FAT),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Healthy,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_ice_beam_keeps_the_burn_in_sun() -> Result<()> {
    attempt(
        Player,
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Status::Burn,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_ice_beam_keeps_poison_in_sun() -> Result<()> {
    attempt(
        Player,
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Status::Poison,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn player_safeguard_prevents_freeze_in_sun() -> Result<()> {
    safeguard(Player, SUNNY_DAY, Healthy)
}

#[test]
fn player_ice_type_resists_freeze_in_clear_weather() -> Result<()> {
    attempt(
        Player,
        mon(DEWGONG, [SPLASH]).ability(ability::THICK_FAT),
        SPLASH,
        ICE_BEAM,
        0,
        Healthy,
    )
}

#[test]
fn player_ice_beam_keeps_the_burn_in_clear_weather() -> Result<()> {
    attempt(
        Player,
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        SPLASH,
        ICE_BEAM,
        0,
        Status::Burn,
    )
}

#[test]
fn player_ice_beam_keeps_poison_in_clear_weather() -> Result<()> {
    attempt(
        Player,
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        SPLASH,
        ICE_BEAM,
        0,
        Status::Poison,
    )
}

#[test]
fn player_safeguard_prevents_freeze_in_clear_weather() -> Result<()> {
    safeguard(Player, SPLASH, Healthy)
}

#[test]
fn player_sun_cannot_thaw_an_existing_freeze_on_one() -> Result<()> {
    thaw(Player, 1, Freeze)
}

#[test]
fn player_sun_allows_the_usual_thaw_on_zero() -> Result<()> {
    thaw(Player, 0, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_sun_prevents_freeze_from_ice_beam() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_BEAM, DAMP, 0, Healthy)
}

#[test]
fn opponent_cloud_nine_permits_freeze_from_ice_beam_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_BEAM, CLOUD_NINE, 0, Freeze)
}

#[test]
fn opponent_ice_beam_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Opponent, SPLASH, ICE_BEAM, DAMP, 0, Freeze)
}

#[test]
fn opponent_ice_beam_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_BEAM, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_sun_prevents_freeze_from_ice_punch() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_PUNCH, DAMP, 0, Healthy)
}

#[test]
fn opponent_cloud_nine_permits_freeze_from_ice_punch_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_PUNCH, CLOUD_NINE, 0, Freeze)
}

#[test]
fn opponent_ice_punch_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Opponent, SPLASH, ICE_PUNCH, DAMP, 0, Freeze)
}

#[test]
fn opponent_ice_punch_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, ICE_PUNCH, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_sun_prevents_freeze_from_blizzard() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, BLIZZARD, DAMP, 0, Healthy)
}

#[test]
fn opponent_cloud_nine_permits_freeze_from_blizzard_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, BLIZZARD, CLOUD_NINE, 0, Freeze)
}

#[test]
fn opponent_blizzard_can_freeze_in_clear_weather() -> Result<()> {
    freeze(Opponent, SPLASH, BLIZZARD, DAMP, 0, Freeze)
}

#[test]
fn opponent_blizzard_cannot_freeze_on_ten_in_sun() -> Result<()> {
    freeze(Opponent, SUNNY_DAY, BLIZZARD, DAMP, 10, Healthy)
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_ice_type_resists_freeze_in_sun() -> Result<()> {
    attempt(
        Opponent,
        mon(DEWGONG, [SPLASH]).ability(ability::THICK_FAT),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Healthy,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_ice_beam_keeps_the_burn_in_sun() -> Result<()> {
    attempt(
        Opponent,
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Status::Burn,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_ice_beam_keeps_poison_in_sun() -> Result<()> {
    attempt(
        Opponent,
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        SUNNY_DAY,
        ICE_BEAM,
        0,
        Status::Poison,
    )
}

#[test]
#[ignore = "Sunlight permits freeze and bypasses the status checks. See docs/regressions.md."]
fn opponent_safeguard_prevents_freeze_in_sun() -> Result<()> {
    safeguard(Opponent, SUNNY_DAY, Healthy)
}

#[test]
fn opponent_ice_type_resists_freeze_in_clear_weather() -> Result<()> {
    attempt(
        Opponent,
        mon(DEWGONG, [SPLASH]).ability(ability::THICK_FAT),
        SPLASH,
        ICE_BEAM,
        0,
        Healthy,
    )
}

#[test]
fn opponent_ice_beam_keeps_the_burn_in_clear_weather() -> Result<()> {
    attempt(
        Opponent,
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        SPLASH,
        ICE_BEAM,
        0,
        Status::Burn,
    )
}

#[test]
fn opponent_ice_beam_keeps_poison_in_clear_weather() -> Result<()> {
    attempt(
        Opponent,
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        SPLASH,
        ICE_BEAM,
        0,
        Status::Poison,
    )
}

#[test]
fn opponent_safeguard_prevents_freeze_in_clear_weather() -> Result<()> {
    safeguard(Opponent, SPLASH, Healthy)
}

#[test]
fn opponent_sun_cannot_thaw_an_existing_freeze_on_one() -> Result<()> {
    thaw(Opponent, 1, Freeze)
}

#[test]
fn opponent_sun_allows_the_usual_thaw_on_zero() -> Result<()> {
    thaw(Opponent, 0, Healthy)
}
