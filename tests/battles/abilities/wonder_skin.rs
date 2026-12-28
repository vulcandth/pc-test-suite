use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(VENOMOTH, [SPLASH]).ability(ability),
        mon(EEVEE, [GLARE]),
    )
}

#[test]
fn status_move_misses_on_roll_50() -> Result<()> {
    let mut b = battle(ability::WONDER_SKIN)?;
    b.roll_in(100, 50).turn(SPLASH, GLARE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn same_roll_hits_without_wonder_skin() -> Result<()> {
    let mut b = battle(ability::TINTED_LENS)?;
    b.roll_in(100, 50).turn(SPLASH, GLARE)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
