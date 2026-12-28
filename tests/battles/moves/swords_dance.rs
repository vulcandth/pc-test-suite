use pc_test_suite::prelude::*;

#[test]
fn raises_user_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn attack_cannot_exceed_plus_six() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(SWORDS_DANCE, SPLASH)?;
    }
    assert_eq!(b.player().stage(Attack), 6);
    Ok(())
}

#[test]
fn no_attack_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn second_use_stays_below_the_limit() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..2 {
        b.turn(SWORDS_DANCE, SPLASH)?;
    }
    assert_eq!(b.player().stage(Attack), 4);
    Ok(())
}
