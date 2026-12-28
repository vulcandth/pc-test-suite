use pc_test_suite::prelude::*;

fn attack(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [DOUBLE_KICK]).ability(ability::NO_GUARD),
        target,
    )?;
    b.turn(DOUBLE_KICK, SPLASH)?;
    Ok(b)
}

#[test]
fn hits_exactly_twice() -> Result<()> {
    let b = attack(mon(SNORLAX, [SPLASH]))?;
    b.messages().assert_contains("2 times!");
    Ok(())
}

#[test]
fn an_immune_target_avoids_both_hits() -> Result<()> {
    let b = attack(mon(GASTLY, [SPLASH]))?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
