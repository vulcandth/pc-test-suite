use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GYARADOS, [EARTHQUAKE]).ability(ability),
        mon(KOFFING, [SPLASH]),
    )
}

#[test]
fn bypasses_levitate() -> Result<()> {
    let mut b = battle(ability::MOLD_BREAKER)?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn earthquake_respects_levitate_without_mold_breaker() -> Result<()> {
    let mut b = battle(ability::MOXIE)?;
    b.turn(EARTHQUAKE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
