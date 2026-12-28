use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(ELECTRODE, [SPLASH]).ability(ability),
        mon(EEVEE, [HYPER_VOICE]),
    )
}

#[test]
fn prevents_sound_damage() -> Result<()> {
    let mut b = battle(ability::SOUNDPROOF)?;
    b.turn(SPLASH, HYPER_VOICE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn hyper_voice_damages_without_soundproof() -> Result<()> {
    let mut b = battle(ability::STATIC)?;
    b.turn(SPLASH, HYPER_VOICE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn blocks_growl() -> Result<()> {
    let mut b = Battle::new(
        mon(ELECTRODE, [SPLASH]).ability(ability::SOUNDPROOF),
        mon(EEVEE, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_lowers_attack_without_soundproof() -> Result<()> {
    let mut b = Battle::new(
        mon(ELECTRODE, [SPLASH]).ability(ability::STATIC),
        mon(EEVEE, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}
