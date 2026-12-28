use pc_test_suite::prelude::*;

#[test]
fn intimidate_lowers_attack_on_entry() -> Result<()> {
    let b = Battle::new(mon(GYARADOS, [SPLASH]), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn clear_body_blocks_intimidate() -> Result<()> {
    let b = Battle::new(
        mon(GYARADOS, [SPLASH]),
        mon(TENTACOOL, [SPLASH]).ability(ability::CLEAR_BODY),
    )?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn contrary_reverses_a_stat_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [GROWL]),
        mon(SHUCKLE, [SPLASH]).ability(ability::CONTRARY),
    )?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 1);
    Ok(())
}

#[test]
fn levitate_avoids_earthquake() -> Result<()> {
    let mut b = Battle::new(mon(KOFFING, [SPLASH]), mon(ONIX, [EARTHQUAKE]))?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn mold_breaker_bypasses_levitate() -> Result<()> {
    let mut b = Battle::new(
        mon(GYARADOS, [EARTHQUAKE]).ability(ability::MOLD_BREAKER),
        mon(KOFFING, [SPLASH]),
    )?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn water_absorb_heals_from_water() -> Result<()> {
    let mut b = Battle::new(mon(VAPOREON, [SPLASH]).hp(40), mon(SQUIRTLE, [WATER_GUN]))?;
    b.turn(SPLASH, WATER_GUN)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn volt_absorb_heals_from_electric() -> Result<()> {
    let mut b = Battle::new(mon(JOLTEON, [SPLASH]).hp(40), mon(PIKACHU, [THUNDERSHOCK]))?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn flash_fire_absorbs_fire_damage() -> Result<()> {
    let mut b = Battle::new(mon(FLAREON, [SPLASH]), mon(CHARMANDER, [EMBER]))?;
    b.turn(SPLASH, EMBER)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn magic_guard_blocks_poison_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(CLEFAIRY, [SPLASH])
            .ability(ability::MAGIC_GUARD)
            .status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn immunity_prevents_toxic() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH]).ability(ability::IMMUNITY),
        mon(BULBASAUR, [TOXIC]),
    )?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn sturdy_survives_a_lethal_hit() -> Result<()> {
    let mut b = Battle::new(
        mon(ONIX, [SPLASH]).level(5).ability(ability::STURDY),
        mon(SQUIRTLE, [SURF]),
    )?;
    b.turn(SPLASH, SURF)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn vital_spirit_prevents_sleep() -> Result<()> {
    let mut b = Battle::new(mon(MANKEY, [SPLASH]), mon(PARAS, [SPORE]))?;
    b.turn(SPLASH, SPORE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn own_tempo_prevents_confusion() -> Result<()> {
    let mut b = Battle::new(mon(SMEARGLE, [SPLASH]), mon(GASTLY, [CONFUSE_RAY]))?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(!b.player().confused());
    Ok(())
}

#[test]
fn drought_starts_sun() -> Result<()> {
    let b = Battle::new(
        mon(VULPIX, [SPLASH]).ability(ability::DROUGHT),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Sun);
    Ok(())
}

#[test]
fn drizzle_starts_rain() -> Result<()> {
    let b = Battle::new(
        mon(POLITOED, [SPLASH]).ability(ability::DRIZZLE),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}

#[test]
fn sand_stream_starts_sandstorm() -> Result<()> {
    let b = Battle::new(mon(TYRANITAR, [SPLASH]), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.state().weather, Weather::Sandstorm);
    Ok(())
}

#[test]
fn natural_cure_heals_on_switch() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(STARYU, [SPLASH])
                .ability(ability::NATURAL_CURE)
                .status(Status::Burn),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn regenerator_heals_a_third_on_switch() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(TANGELA, [SPLASH]).ability(ability::REGENERATOR).hp(20),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )?;
    let max = b.player().max_hp;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.hp, 20 + max / 3);
    Ok(())
}
