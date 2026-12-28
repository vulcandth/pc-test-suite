use ability::{INSOMNIA, PRANKSTER};
use pc_test_suite::prelude::*;

fn user(movement: Move, ability: Ability) -> Mon {
    mon(MURKROW, [movement]).ability(ability)
}

fn priority(movement: Move, ability: Ability, rank: i8) -> Result<()> {
    let mut b = Battle::new(user(movement, ability), mon(JOLTEON, [SPLASH]))?;
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.order.unwrap().priority(Player), rank);
    Ok(())
}

#[test]
fn prankster_increases_protect_priority() -> Result<()> {
    priority(PROTECT, PRANKSTER, 5)
}

#[test]
fn insomnia_preserves_protect_priority() -> Result<()> {
    priority(PROTECT, INSOMNIA, 4)
}

#[test]
fn prankster_increases_endure_priority() -> Result<()> {
    priority(ENDURE, PRANKSTER, 5)
}

#[test]
fn insomnia_preserves_endure_priority() -> Result<()> {
    priority(ENDURE, INSOMNIA, 4)
}

#[test]
fn prankster_increases_screech_priority() -> Result<()> {
    priority(SCREECH, PRANKSTER, 1)
}

#[test]
fn insomnia_preserves_screech_priority() -> Result<()> {
    priority(SCREECH, INSOMNIA, 0)
}

#[test]
fn prankster_increases_roar_priority() -> Result<()> {
    priority(ROAR, PRANKSTER, -5)
}

#[test]
fn insomnia_preserves_roar_priority() -> Result<()> {
    priority(ROAR, INSOMNIA, -6)
}

#[test]
fn prankster_increases_trick_room_priority() -> Result<()> {
    priority(TRICK_ROOM, PRANKSTER, -6)
}

#[test]
fn insomnia_preserves_trick_room_priority() -> Result<()> {
    priority(TRICK_ROOM, INSOMNIA, -7)
}

#[test]
fn prankster_increases_teleport_priority() -> Result<()> {
    priority(TELEPORT, PRANKSTER, -5)
}

#[test]
fn insomnia_preserves_teleport_priority() -> Result<()> {
    priority(TELEPORT, INSOMNIA, -6)
}

#[test]
fn prankster_preserves_sucker_punch_priority() -> Result<()> {
    priority(SUCKER_PUNCH, PRANKSTER, 1)
}

#[test]
fn insomnia_preserves_sucker_punch_priority() -> Result<()> {
    priority(SUCKER_PUNCH, INSOMNIA, 1)
}

#[test]
fn prankster_preserves_dark_pulse_priority() -> Result<()> {
    priority(DARK_PULSE, PRANKSTER, 0)
}

#[test]
fn insomnia_preserves_dark_pulse_priority() -> Result<()> {
    priority(DARK_PULSE, INSOMNIA, 0)
}

fn dark(ability: Ability, species: Species, expected: i8) -> Result<()> {
    let mut b = Battle::new(user(SCREECH, ability), mon(species, [SPLASH]))?;
    let t = b.roll_in(100, 0).turn(SCREECH, SPLASH)?;
    assert_eq!(t.after.opponent.stage(Defense), expected);
    Ok(())
}

#[test]
fn umbreon_blocks_a_boosted_screech() -> Result<()> {
    dark(PRANKSTER, UMBREON, 0)
}

#[test]
fn umbreon_cannot_block_an_ordinary_screech() -> Result<()> {
    dark(INSOMNIA, UMBREON, -2)
}

#[test]
fn eevee_cannot_block_a_boosted_screech() -> Result<()> {
    dark(PRANKSTER, EEVEE, -2)
}

#[test]
fn eevee_cannot_block_an_ordinary_screech() -> Result<()> {
    dark(INSOMNIA, EEVEE, -2)
}

fn perish(ability: Ability, target: Species, count: u8) -> Result<()> {
    let mut b = Battle::new(user(PERISH_SONG, ability), mon(target, [SPLASH]))?;
    let t = b.turn(PERISH_SONG, SPLASH)?;
    assert_eq!(t.after.opponent.perish_count, count);
    Ok(())
}

#[test]
fn umbreon_blocks_a_boosted_perish_song() -> Result<()> {
    perish(PRANKSTER, UMBREON, 0)
}

#[test]
fn umbreon_cannot_block_an_ordinary_perish_song() -> Result<()> {
    perish(INSOMNIA, UMBREON, 3)
}

#[test]
fn eevee_cannot_block_a_boosted_perish_song() -> Result<()> {
    perish(PRANKSTER, EEVEE, 3)
}

#[test]
fn eevee_cannot_block_an_ordinary_perish_song() -> Result<()> {
    perish(INSOMNIA, EEVEE, 3)
}

#[test]
fn a_dark_target_cannot_prevent_a_field_move() -> Result<()> {
    let mut b = Battle::new(user(SUNNY_DAY, PRANKSTER), mon(UMBREON, [SPLASH]))?;
    let t = b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(t.after.weather, Weather::Sun);
    Ok(())
}

#[test]
fn a_dark_target_cannot_prevent_spikes() -> Result<()> {
    let mut b = Battle::new(user(SPIKES, PRANKSTER), mon(UMBREON, [SPLASH]))?;
    assert_eq!(b.turn(SPIKES, SPLASH)?.after.opponent.spikes, 1);
    Ok(())
}

#[test]
fn a_dark_target_cannot_prevent_roost() -> Result<()> {
    let mut b = Battle::new(user(ROOST, PRANKSTER).hp(1), mon(UMBREON, [SPLASH]))?;
    assert!(b.turn(ROOST, SPLASH)?.after.player.hp > 1);
    Ok(())
}

#[test]
fn a_dark_target_still_takes_damage() -> Result<()> {
    let mut b = Battle::new(user(AERIAL_ACE, PRANKSTER), mon(UMBREON, [SPLASH]))?;
    let t = b.turn(AERIAL_ACE, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn neutralizing_gas_removes_priority() -> Result<()> {
    let mut b = Battle::new(
        user(SPLASH, PRANKSTER),
        mon(KOFFING, [SPLASH]).ability(ability::NEUTRALIZING_GAS),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().priority(Player), 0);
    Ok(())
}

#[test]
fn levitate_preserves_priority() -> Result<()> {
    let mut b = Battle::new(
        user(SPLASH, PRANKSTER),
        mon(KOFFING, [SPLASH]).ability(ability::LEVITATE),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().priority(Player), 1);
    Ok(())
}
