use pc_test_suite::prelude::*;

#[test]
fn growl_lowers_target_attack_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn swords_dance_raises_user_attack_two_stages() -> Result<()> {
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
fn attack_cannot_fall_below_minus_six() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [CHARM]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(CHARM, SPLASH)?;
    }
    assert_eq!(b.opponent().stage(Attack), -6);
    Ok(())
}

#[test]
fn haze_removes_boosts() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(SQUIRTLE, [HAZE]))?;
    b.turn(SWORDS_DANCE, HAZE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn defense_curl_raises_defense_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [DEFENSE_CURL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(DEFENSE_CURL, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}
