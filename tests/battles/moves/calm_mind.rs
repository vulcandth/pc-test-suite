use pc_test_suite::prelude::*;

#[test]
fn raises_special_attack() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [CALM_MIND]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(CALM_MIND, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn raises_special_defense() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [CALM_MIND]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(CALM_MIND, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 1);
    Ok(())
}

#[test]
fn no_special_attack_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn no_special_defense_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 0);
    Ok(())
}
