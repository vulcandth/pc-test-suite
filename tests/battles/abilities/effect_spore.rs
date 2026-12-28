use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [TACKLE]),
        mon(BULBASAUR, [SPLASH]).ability(ability::EFFECT_SPORE),
    )
}

#[test]
fn contact_can_poison() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(3, 0).roll_in(10, 2).turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().status, Status::Poison);
    Ok(())
}

#[test]
fn contact_can_leave_the_attacker_healthy() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(3, 0).roll_in(10, 3).turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
