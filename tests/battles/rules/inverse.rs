use BattleFormat::{Inverse, Standard};
use pc_test_suite::prelude::*;

fn target(format: BattleFormat, attack: Move, target: Mon) -> Result<Battle> {
    let mut b = Battle::builder(mon(MEW, [attack]), target)
        .format(format)
        .start()?;
    b.turn(attack, SPLASH)?;
    Ok(b)
}

fn damage(format: BattleFormat, attack: Move, opponent: Mon, hits: bool) -> Result<()> {
    let b = target(format, attack, opponent)?;
    assert_eq!(b.opponent().hp < b.opponent().max_hp, hits);
    Ok(())
}

#[test]
fn tackle_hits_a_ghost() -> Result<()> {
    damage(Inverse, TACKLE, mon(GASTLY, [SPLASH]), true)
}

#[test]
fn a_ghost_normally_blocks_tackle() -> Result<()> {
    damage(Standard, TACKLE, mon(GASTLY, [SPLASH]), false)
}

#[test]
fn earthquake_hits_a_flying_target() -> Result<()> {
    damage(Inverse, EARTHQUAKE, mon(PIDGEOT, [SPLASH]), true)
}

#[test]
fn a_flying_target_normally_blocks_earthquake() -> Result<()> {
    damage(Standard, EARTHQUAKE, mon(PIDGEOT, [SPLASH]), false)
}

#[test]
fn levitate_still_blocks_earthquake() -> Result<()> {
    damage(
        Inverse,
        EARTHQUAKE,
        mon(KOFFING, [SPLASH]).ability(ability::LEVITATE),
        false,
    )
}

#[test]
fn stench_permits_earthquake() -> Result<()> {
    damage(
        Inverse,
        EARTHQUAKE,
        mon(KOFFING, [SPLASH]).ability(ability::STENCH),
        true,
    )
}

#[test]
fn an_air_balloon_still_blocks_earthquake() -> Result<()> {
    damage(
        Inverse,
        EARTHQUAKE,
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        false,
    )
}

#[test]
fn earthquake_hits_without_an_air_balloon() -> Result<()> {
    damage(Inverse, EARTHQUAKE, mon(EEVEE, [SPLASH]), true)
}

#[test]
fn a_fairy_is_weak_to_dragon() -> Result<()> {
    damage(Inverse, DRAGON_PULSE, mon(CLEFAIRY, [SPLASH]), true)
}

#[test]
fn a_fairy_normally_blocks_dragon() -> Result<()> {
    damage(Standard, DRAGON_PULSE, mon(CLEFAIRY, [SPLASH]), false)
}

fn wave(format: BattleFormat, species: Species, expected: Status) -> Result<()> {
    let mut b = Battle::builder(mon(PIKACHU, [THUNDER_WAVE]), mon(species, [SPLASH]))
        .format(format)
        .start()?;
    b.rolls([0]).turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, expected);
    Ok(())
}

#[test]
fn thunder_wave_paralyzes_a_ground_type() -> Result<()> {
    wave(Inverse, SANDSHREW, Status::Paralysis)
}

#[test]
fn a_ground_type_normally_blocks_thunder_wave() -> Result<()> {
    wave(Standard, SANDSHREW, Status::Healthy)
}

#[test]
fn electric_types_still_block_paralysis() -> Result<()> {
    wave(Inverse, MAREEP, Status::Healthy)
}

#[test]
fn other_types_can_be_paralyzed() -> Result<()> {
    wave(Inverse, EEVEE, Status::Paralysis)
}

fn spikes(species: Species, fraction: u16) -> Result<()> {
    let mut b = Battle::builder(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(species, [SPLASH])],
    )
    .format(Inverse)
    .start()?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp * fraction / 8
    );
    Ok(())
}

#[test]
fn a_flying_reserve_still_avoids_spikes() -> Result<()> {
    spikes(PIDGEOT, 0)
}

#[test]
fn a_grounded_reserve_still_takes_spikes_damage() -> Result<()> {
    spikes(EEVEE, 1)
}

#[test]
fn a_grass_type_still_blocks_powder() -> Result<()> {
    let b = target(Inverse, SPORE, mon(CHIKORITA, [SPLASH]))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn a_non_grass_type_can_sleep() -> Result<()> {
    let b = target(Inverse, SPORE, mon(EEVEE, [SPLASH]))?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn volt_absorb_still_heals() -> Result<()> {
    let b = target(
        Inverse,
        THUNDERSHOCK,
        mon(JOLTEON, [SPLASH]).ability(ability::VOLT_ABSORB).hp(70),
    )?;
    assert_eq!(b.opponent().hp, 70 + b.opponent().max_hp / 4);
    Ok(())
}

#[test]
fn quick_feet_does_not_block_electric_damage() -> Result<()> {
    let b = target(
        Inverse,
        THUNDERSHOCK,
        mon(JOLTEON, [SPLASH]).ability(ability::QUICK_FEET).hp(70),
    )?;
    assert!(b.opponent().hp < 70);
    Ok(())
}
