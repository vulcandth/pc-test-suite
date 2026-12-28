use pc_test_suite::prelude::*;

#[test]
fn heals_half_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(STARYU, [RECOVER]).hp(1), mon(EEVEE, [SPLASH]))?;
    b.turn(RECOVER, SPLASH)?;
    assert_eq!(b.player().hp, 1 + b.player().max_hp / 2);
    Ok(())
}

#[test]
fn cannot_overheal() -> Result<()> {
    let mut b = Battle::new(mon(STARYU, [RECOVER]).hp(90), mon(EEVEE, [SPLASH]))?;
    b.turn(RECOVER, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn no_recovery_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]).hp(10), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 10);
    Ok(())
}
