use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_84() -> Result<()> {
    let b = status_roll(SWAGGER, 84)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_85() -> Result<()> {
    let b = status_roll(SWAGGER, 85)?;
    assert!(!b.opponent().confused());
    Ok(())
}

#[test]
fn a_hit_raises_attack_by_two() -> Result<()> {
    let b = status_roll(SWAGGER, 84)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}

#[test]
fn a_miss_does_not_raise_attack() -> Result<()> {
    let b = status_roll(SWAGGER, 85)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
