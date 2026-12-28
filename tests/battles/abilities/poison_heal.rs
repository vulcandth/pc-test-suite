use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GLISCOR, [SPLASH])
            .ability(ability)
            .hp(50)
            .status(Status::Poison),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn poison_restores_an_eighth_of_max_hp() -> Result<()> {
    let mut b = battle(ability::POISON_HEAL)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 + b.player().max_hp / 8);
    Ok(())
}

#[test]
fn poison_causes_damage_without_poison_heal() -> Result<()> {
    let mut b = battle(ability::HYPER_CUTTER)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 - b.player().max_hp / 8);
    Ok(())
}
