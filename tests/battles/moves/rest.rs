use pc_test_suite::prelude::*;

#[test]
fn fully_heals_the_user() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [REST]).hp(10), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REST, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn replaces_poison_with_sleep() -> Result<()> {
    let user = mon(EEVEE, [REST]).hp(10).status(Status::Poison);
    let mut b = Battle::new(user, mon(MAGIKARP, [SPLASH]))?;
    b.turn(REST, SPLASH)?;
    assert_eq!(b.player().status, Status::Sleep(3));
    Ok(())
}

#[test]
fn full_hp_prevents_sleep() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [REST]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REST, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn damage_remains_without_rest() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]).hp(10), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 10);
    Ok(())
}
