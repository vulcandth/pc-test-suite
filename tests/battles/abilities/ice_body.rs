use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DEWGONG, [HAIL]).ability(ability).hp(20),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn hail_restores_a_sixteenth_of_max_hp() -> Result<()> {
    let mut b = battle(ability::ICE_BODY)?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.player().hp, 20 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn hail_cannot_heal_without_ice_body() -> Result<()> {
    let mut b = battle(ability::HYDRATION)?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.player().hp, 20);
    Ok(())
}
