use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(STARYU, [SPLASH]).ability(ability).status(Status::Burn),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )
}

#[test]
fn heals_on_switch() -> Result<()> {
    let mut b = battle(ability::NATURAL_CURE)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn switching_preserves_burn_without_natural_cure() -> Result<()> {
    let mut b = battle(ability::ILLUMINATE)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.status, Status::Burn);
    Ok(())
}
