use pc_test_suite::prelude::*;

#[test]
fn heals_poison_type() -> Result<()> {
    let mut b = Battle::new(
        mon(ZUBAT, [SPLASH]).hp(50).item(item::BLACK_SLUDGE),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn hurts_other_types() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::BLACK_SLUDGE),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}
