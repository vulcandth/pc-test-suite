use pc_test_suite::prelude::*;

fn attack(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [FLASH]), target)?;
    b.turn(FLASH, SPLASH)?;
    Ok(b)
}

#[test]
fn lowers_accuracy() -> Result<()> {
    let b = attack(mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn keen_eye_prevents_the_drop() -> Result<()> {
    let b = attack(mon(PIDGEY, [SPLASH]).ability(ability::KEEN_EYE))?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}
