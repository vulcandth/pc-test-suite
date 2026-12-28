use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GOLDEEN, [SPLASH]).ability(ability),
        mon(EEVEE, [THUNDERSHOCK]),
    )
}

#[test]
fn raises_special_attack_after_an_electric_move() -> Result<()> {
    let mut b = battle(ability::LIGHTNING_ROD)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn no_boost_without_lightning_rod() -> Result<()> {
    let mut b = battle(ability::SWIFT_SWIM)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn prevents_electric_damage() -> Result<()> {
    let mut b = battle(ability::LIGHTNING_ROD)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn electric_damage_without_lightning_rod() -> Result<()> {
    let mut b = battle(ability::SWIFT_SWIM)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
