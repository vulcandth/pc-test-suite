use pc_test_suite::prelude::*;

#[test]
fn keeps_an_attack_boost() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(SCYTHER, [BATON_PASS, SWORDS_DANCE]),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    b.turn(BATON_PASS, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn ordinary_switch_drops_an_attack_boost() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(SCYTHER, [BATON_PASS, SWORDS_DANCE]),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn transfers_a_substitute() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [SUBSTITUTE, BATON_PASS]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    b.turn(BATON_PASS, SPLASH)?;
    assert!(b.player().behind_substitute());
    Ok(())
}

#[test]
fn ordinary_switch_removes_a_substitute() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [SUBSTITUTE, BATON_PASS]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert!(!b.player().behind_substitute());
    Ok(())
}
