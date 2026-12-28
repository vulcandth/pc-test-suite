use pc_test_suite::prelude::*;

fn drum(hp: u16) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [BELLY_DRUM]).hp(hp), mon(SNORLAX, [SPLASH]))?;
    b.turn(BELLY_DRUM, SPLASH)?;
    Ok(b)
}

#[test]
fn one_hp_above_half_maximizes_attack() -> Result<()> {
    let b = drum(66)?;
    assert_eq!(b.player().stage(Attack), 6);
    Ok(())
}

#[test]
fn half_hp_does_not_raise_attack() -> Result<()> {
    let b = drum(65)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn spends_half_the_max_hp() -> Result<()> {
    let b = drum(66)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn a_failed_attempt_costs_no_hp() -> Result<()> {
    let b = drum(65)?;
    assert_eq!(b.player().hp, 65);
    Ok(())
}
