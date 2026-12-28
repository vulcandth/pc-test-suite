use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn puts_the_target_to_sleep_on_roll_59() -> Result<()> {
    let b = status_roll(HYPNOSIS, 59)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn no_sleep_on_roll_60() -> Result<()> {
    let b = status_roll(HYPNOSIS, 60)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
