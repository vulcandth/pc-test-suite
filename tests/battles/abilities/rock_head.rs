use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(AERODACTYL, [DOUBLE_EDGE]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn prevents_double_edge_recoil() -> Result<()> {
    let mut b = battle(ability::ROCK_HEAD)?;
    b.turn(DOUBLE_EDGE, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn recoil_without_rock_head() -> Result<()> {
    let mut b = battle(ability::UNNERVE)?;
    b.turn(DOUBLE_EDGE, SPLASH)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
