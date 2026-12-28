use pc_test_suite::prelude::*;

#[test]
fn normal_ignores_ghost_damage() -> Result<()> {
    let mut b = Battle::new(mon(GASTLY, [SHADOW_BALL]), mon(EEVEE, [SPLASH]))?;
    b.turn(SHADOW_BALL, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn shadow_ball_hits_a_non_normal_target() -> Result<()> {
    let mut b = Battle::new(mon(GASTLY, [SHADOW_BALL]), mon(SQUIRTLE, [SPLASH]))?;
    b.turn(SHADOW_BALL, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn ghost_ignores_fighting_fixed_damage() -> Result<()> {
    let mut b = Battle::new(mon(MACHOP, [SEISMIC_TOSS]), mon(GASTLY, [SPLASH]))?;
    b.turn(SEISMIC_TOSS, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn seismic_toss_hits_a_non_ghost_target() -> Result<()> {
    let mut b = Battle::new(mon(MACHOP, [SEISMIC_TOSS]), mon(EEVEE, [SPLASH]))?;
    b.turn(SEISMIC_TOSS, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn flying_ignores_ground_damage() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [EARTHQUAKE]), mon(PIDGEY, [SPLASH]))?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_a_grounded_target() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [EARTHQUAKE]), mon(EEVEE, [SPLASH]))?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn ground_ignores_electric_damage() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDERBOLT]), mon(ONIX, [SPLASH]))?;
    b.turn(THUNDERBOLT, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn thunderbolt_hits_a_non_ground_target() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDERBOLT]), mon(EEVEE, [SPLASH]))?;
    b.turn(THUNDERBOLT, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn dark_ignores_psychic_damage() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [PSYCHIC_M]), mon(UMBREON, [SPLASH]))?;
    b.turn(PSYCHIC_M, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn psychic_hits_a_non_dark_target() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [PSYCHIC_M]), mon(EEVEE, [SPLASH]))?;
    b.turn(PSYCHIC_M, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn fairy_ignores_dragon_damage() -> Result<()> {
    let mut b = Battle::new(mon(DRATINI, [DRAGON_PULSE]), mon(CLEFAIRY, [SPLASH]))?;
    b.turn(DRAGON_PULSE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn dragon_pulse_hits_a_non_fairy_target() -> Result<()> {
    let mut b = Battle::new(mon(DRATINI, [DRAGON_PULSE]), mon(EEVEE, [SPLASH]))?;
    b.turn(DRAGON_PULSE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn steel_ignores_poison_damage() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SLUDGE_BOMB]), mon(SKARMORY, [SPLASH]))?;
    b.turn(SLUDGE_BOMB, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn sludge_bomb_hits_a_non_steel_target() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SLUDGE_BOMB]), mon(EEVEE, [SPLASH]))?;
    b.turn(SLUDGE_BOMB, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn steel_blocks_toxic() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [TOXIC]), mon(SKARMORY, [SPLASH]))?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn poison_blocks_toxic() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [TOXIC]), mon(ZUBAT, [SPLASH]))?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn grass_blocks_spore() -> Result<()> {
    let mut b = Battle::new(mon(PARAS, [SPORE]), mon(ODDISH, [SPLASH]))?;
    b.turn(SPORE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_affects_a_non_grass_target() -> Result<()> {
    let mut b = Battle::new(mon(PARAS, [SPORE]), mon(EEVEE, [SPLASH]))?;
    b.turn(SPORE, SPLASH)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn fire_cannot_be_burned() -> Result<()> {
    let user = mon(MACHOP, [WILL_O_WISP]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(CHARMANDER, [SPLASH]))?;
    b.turn(WILL_O_WISP, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn electric_cannot_be_paralyzed() -> Result<()> {
    let user = mon(MACHOP, [THUNDER_WAVE]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(PIKACHU, [SPLASH]))?;
    b.turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn thunder_wave_paralyzes_a_non_electric_target() -> Result<()> {
    let user = mon(MACHOP, [THUNDER_WAVE]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(EEVEE, [SPLASH]))?;
    b.turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}
