use pc_test_suite::prelude::*;

#[test]
fn hits_on_roll_89() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([89]).turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn misses_on_roll_90() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
