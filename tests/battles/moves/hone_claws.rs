use pc_test_suite::prelude::*;

#[test]
fn raises_accuracy() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [HONE_CLAWS]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(HONE_CLAWS, SPLASH)?;
    assert_eq!(b.player().stage(Accuracy), 1);
    Ok(())
}

#[test]
fn raises_attack() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [HONE_CLAWS]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(HONE_CLAWS, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn no_attack_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn no_accuracy_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Accuracy), 0);
    Ok(())
}
