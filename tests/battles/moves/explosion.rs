use pc_test_suite::prelude::*;

fn explode(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(GEODUDE, [EXPLOSION]).level(20),
        mon(GOLDUCK, [SPLASH]).ability(ability),
    )?;
    b.turn(EXPLOSION, SPLASH)?;
    Ok(b)
}

#[test]
fn user_faints() -> Result<()> {
    let b = explode(ability::SWIFT_SWIM)?;
    assert_eq!(b.player().hp, 0);
    Ok(())
}

#[test]
fn damp_spares_the_user() -> Result<()> {
    let b = explode(ability::DAMP)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn target_loses_hp() -> Result<()> {
    let b = explode(ability::SWIFT_SWIM)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn damp_spares_the_target() -> Result<()> {
    let b = explode(ability::DAMP)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
