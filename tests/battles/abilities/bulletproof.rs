use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(URSALUNA, [SPLASH]).ability(ability),
        mon(EEVEE, [AURA_SPHERE]),
    )
}

#[test]
fn prevents_damage_from_aura_sphere() -> Result<()> {
    let mut b = battle(ability::BULLETPROOF)?;
    b.turn(SPLASH, AURA_SPHERE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn aura_sphere_hits_without_the_ability() -> Result<()> {
    let mut b = battle(ability::GUTS)?;
    b.turn(SPLASH, AURA_SPHERE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
