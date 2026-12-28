use pc_test_suite::prelude::*;

fn hit(response: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(MACHOP, [CLOSE_COMBAT]), mon(SNORLAX, [response]))?;
    b.turn(CLOSE_COMBAT, response)?;
    Ok(b)
}

#[test]
fn a_hit_lowers_defense() -> Result<()> {
    let b = hit(SPLASH)?;
    assert_eq!(b.player().stage(Defense), -1);
    Ok(())
}

#[test]
fn a_hit_lowers_special_defense() -> Result<()> {
    let b = hit(SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), -1);
    Ok(())
}

#[test]
fn a_blocked_hit_does_not_lower_defense() -> Result<()> {
    let b = hit(PROTECT)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
fn a_blocked_hit_does_not_lower_special_defense() -> Result<()> {
    let b = hit(PROTECT)?;
    assert_eq!(b.player().stage(SpDefense), 0);
    Ok(())
}
