use pc_test_suite::prelude::*;

fn attack(status: Status) -> Result<Battle> {
    let mut b = Battle::new(
        mon(GASTLY, [DREAM_EATER]).hp(25),
        mon(SNORLAX, [SPLASH]).status(status),
    )?;
    b.turn(DREAM_EATER, SPLASH)?;
    Ok(b)
}

#[test]
fn restores_half_the_damage_against_a_sleeping_target() -> Result<()> {
    let b = attack(Status::Sleep(3))?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert!(loss > 0);
    assert_eq!(b.player().hp - 25, loss / 2);
    Ok(())
}

#[test]
fn no_recovery_against_an_awake_target() -> Result<()> {
    let b = attack(Status::Healthy)?;
    assert_eq!(b.player().hp, 25);
    Ok(())
}

#[test]
fn no_damage_against_an_awake_target() -> Result<()> {
    let b = attack(Status::Healthy)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
