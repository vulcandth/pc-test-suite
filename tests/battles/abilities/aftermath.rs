use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [QUICK_ATTACK]),
        mon(ELECTRODE, [SPLASH]).ability(ability).hp(1),
    )
}

#[test]
fn contact_knockout_costs_a_quarter_of_max_hp() -> Result<()> {
    let mut b = battle(ability::AFTERMATH)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 4);
    Ok(())
}

#[test]
fn no_recoil_without_aftermath() -> Result<()> {
    let mut b = battle(ability::SOUNDPROOF)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
