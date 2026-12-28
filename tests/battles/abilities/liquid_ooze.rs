use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(BULBASAUR, [ABSORB]).hp(50),
        mon(TENTACOOL, [SPLASH]).ability(ability),
    )
}

#[test]
fn draining_move_hurts_the_user() -> Result<()> {
    let mut b = battle(ability::LIQUID_OOZE)?;
    b.turn(ABSORB, SPLASH)?;
    assert!(b.player().hp < 50);
    Ok(())
}

#[test]
fn absorb_restores_hp_without_liquid_ooze() -> Result<()> {
    let mut b = battle(ability::CLEAR_BODY)?;
    b.turn(ABSORB, SPLASH)?;
    assert!(b.player().hp > 50);
    Ok(())
}
