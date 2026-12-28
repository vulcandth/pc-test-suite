use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(FARIGIRAF, [SPLASH]).ability(ability),
        mon(EEVEE, [QUICK_ATTACK]),
    )
}

#[test]
fn prevents_damage_from_quick_attack() -> Result<()> {
    let mut b = battle(ability::ARMOR_TAIL)?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn quick_attack_hits_without_the_ability() -> Result<()> {
    let mut b = battle(ability::SAP_SIPPER)?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
