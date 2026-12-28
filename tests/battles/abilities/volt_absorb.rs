use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(JOLTEON, [SPLASH]).ability(ability).hp(40),
        mon(PIKACHU, [THUNDERSHOCK]),
    )
}

#[test]
fn heals_from_electric() -> Result<()> {
    let mut b = battle(ability::VOLT_ABSORB)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn thundershock_damages_jolteon_without_volt_absorb() -> Result<()> {
    let mut b = battle(ability::QUICK_FEET)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert!(b.player().hp < 40);
    Ok(())
}
