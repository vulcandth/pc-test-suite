use pc_test_suite::prelude::*;

#[test]
fn raises_attack() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn raises_special_attack() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn in_sun_raises_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SUNNY_DAY, GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn in_sun_raises_special_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SUNNY_DAY, GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 2);
    Ok(())
}

#[test]
fn no_attack_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn no_special_attack_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}
