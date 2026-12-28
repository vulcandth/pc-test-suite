use pc_test_suite::prelude::*;

fn attack(female: bool) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [ATTRACT]), mon(EEVEE, [SPLASH]).female(female))?;
    b.turn(ATTRACT, SPLASH)?;
    Ok(b)
}

#[test]
fn works_on_the_opposite_gender() -> Result<()> {
    let b = attack(true)?;
    assert!(b.opponent().attracted());
    Ok(())
}

#[test]
fn fails_on_the_same_gender() -> Result<()> {
    let b = attack(false)?;
    assert!(!b.opponent().attracted());
    Ok(())
}
