use pc_test_suite::prelude::*;

#[test]
fn intimidate_lowers_attack_on_entry() -> Result<()> {
    let b = Battle::new(
        mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn entry_without_intimidate_preserves_attack() -> Result<()> {
    let b = Battle::new(
        mon(GYARADOS, [SPLASH]).ability(ability::MOXIE),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.opponent().stage(Attack), 0);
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
fn intimidate_works_without_clear_body() -> Result<()> {
    let b = Battle::new(
        mon(GYARADOS, [SPLASH]),
        mon(TENTACOOL, [SPLASH]).ability(ability::LIQUID_OOZE),
    )?;
    assert_eq!(b.opponent().stage(Attack), -1);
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
fn growl_lowers_attack_without_contrary() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [GROWL]),
        mon(SHUCKLE, [SPLASH]).ability(ability::GLUTTONY),
    )?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn levitate_avoids_earthquake() -> Result<()> {
    let mut b = Battle::new(
        mon(KOFFING, [SPLASH]).ability(ability::LEVITATE),
        mon(ONIX, [EARTHQUAKE]),
    )?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_koffing_without_levitate() -> Result<()> {
    let mut b = Battle::new(
        mon(KOFFING, [SPLASH]).ability(ability::STENCH),
        mon(ONIX, [EARTHQUAKE]),
    )?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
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
fn earthquake_respects_levitate_without_mold_breaker() -> Result<()> {
    let mut b = Battle::new(
        mon(GYARADOS, [EARTHQUAKE]).ability(ability::MOXIE),
        mon(KOFFING, [SPLASH]),
    )?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn water_absorb_heals_from_water() -> Result<()> {
    let mut b = Battle::new(
        mon(VAPOREON, [SPLASH])
            .ability(ability::WATER_ABSORB)
            .hp(40),
        mon(SQUIRTLE, [WATER_GUN]),
    )?;
    b.turn(SPLASH, WATER_GUN)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn water_gun_damages_vaporeon_without_water_absorb() -> Result<()> {
    let mut b = Battle::new(
        mon(VAPOREON, [SPLASH]).ability(ability::HYDRATION).hp(40),
        mon(SQUIRTLE, [WATER_GUN]),
    )?;
    b.turn(SPLASH, WATER_GUN)?;
    assert!(b.player().hp < 40);
    Ok(())
}

#[test]
fn volt_absorb_heals_from_electric() -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [SPLASH]).ability(ability::VOLT_ABSORB).hp(40),
        mon(PIKACHU, [THUNDERSHOCK]),
    )?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn thundershock_damages_jolteon_without_volt_absorb() -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [SPLASH]).ability(ability::QUICK_FEET).hp(40),
        mon(PIKACHU, [THUNDERSHOCK]),
    )?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert!(b.player().hp < 40);
    Ok(())
}

#[test]
fn flash_fire_absorbs_fire_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(FLAREON, [SPLASH]).ability(ability::FLASH_FIRE),
        mon(CHARMANDER, [EMBER]),
    )?;
    b.turn(SPLASH, EMBER)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn ember_damages_flareon_without_flash_fire() -> Result<()> {
    let mut b = Battle::new(
        mon(FLAREON, [SPLASH]).ability(ability::GUTS),
        mon(CHARMANDER, [EMBER]),
    )?;
    b.turn(SPLASH, EMBER)?;
    assert!(b.player().hp < b.player().max_hp);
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
fn poison_hurts_clefairy_without_magic_guard() -> Result<()> {
    let mut b = Battle::new(
        mon(CLEFAIRY, [SPLASH])
            .ability(ability::CUTE_CHARM)
            .status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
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
fn toxic_works_without_immunity() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH]).ability(ability::THICK_FAT),
        mon(BULBASAUR, [TOXIC]),
    )?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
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
fn surf_knocks_out_onix_without_sturdy() -> Result<()> {
    let mut b = Battle::new(
        mon(ONIX, [SPLASH]).level(5).ability(ability::ROCK_HEAD),
        mon(SQUIRTLE, [SURF]),
    )?;
    b.turn(SPLASH, SURF)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn vital_spirit_prevents_sleep() -> Result<()> {
    let mut b = Battle::new(
        mon(MANKEY, [SPLASH]).ability(ability::VITAL_SPIRIT),
        mon(PARAS, [SPORE]),
    )?;
    b.turn(SPLASH, SPORE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_puts_mankey_to_sleep_without_vital_spirit() -> Result<()> {
    let mut b = Battle::new(
        mon(MANKEY, [SPLASH]).ability(ability::ANGER_POINT),
        mon(PARAS, [SPORE]),
    )?;
    b.turn(SPLASH, SPORE)?;
    assert!(matches!(b.player().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn own_tempo_prevents_confusion() -> Result<()> {
    let mut b = Battle::new(
        mon(SMEARGLE, [SPLASH]).ability(ability::OWN_TEMPO),
        mon(GASTLY, [CONFUSE_RAY]),
    )?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(!b.player().confused());
    Ok(())
}

#[test]
fn confuse_ray_works_without_own_tempo() -> Result<()> {
    let mut b = Battle::new(
        mon(SMEARGLE, [SPLASH]).ability(ability::TECHNICIAN),
        mon(GASTLY, [CONFUSE_RAY]),
    )?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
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
fn no_sun_without_drought() -> Result<()> {
    let b = Battle::new(
        mon(VULPIX, [SPLASH]).ability(ability::FLASH_FIRE),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Clear);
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
fn no_rain_without_drizzle() -> Result<()> {
    let b = Battle::new(
        mon(POLITOED, [SPLASH]).ability(ability::DAMP),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn sand_stream_starts_sandstorm() -> Result<()> {
    let b = Battle::new(
        mon(TYRANITAR, [SPLASH]).ability(ability::SAND_STREAM),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Sandstorm);
    Ok(())
}

#[test]
fn no_sandstorm_without_sand_stream() -> Result<()> {
    let b = Battle::new(
        mon(TYRANITAR, [SPLASH]).ability(ability::UNNERVE),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.state().weather, Weather::Clear);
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
fn switching_preserves_burn_without_natural_cure() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(STARYU, [SPLASH])
                .ability(ability::ILLUMINATE)
                .status(Status::Burn),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.status, Status::Burn);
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

#[test]
fn switching_preserves_hp_without_regenerator() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(TANGELA, [SPLASH]).ability(ability::CHLOROPHYLL).hp(20),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.hp, 20);
    Ok(())
}
