use pc_test_suite::prelude::*;

fn snack(hp: u16) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [FRESH_SNACK]).hp(hp), mon(MAGIKARP, [SPLASH]))?;
    b.turn(FRESH_SNACK, SPLASH)?;
    Ok(b)
}

#[test]
fn restores_half_of_max_hp() -> Result<()> {
    let b = snack(10)?;
    assert_eq!(b.player().hp, 10 + b.player().max_hp / 2);
    Ok(())
}

#[test]
fn stops_at_max_hp() -> Result<()> {
    let b = snack(100)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
