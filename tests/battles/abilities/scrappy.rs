use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(MILTANK, [TACKLE]).ability(ability),
        mon(GASTLY, [SPLASH]),
    )
}

#[test]
fn normal_moves_hit_ghosts() -> Result<()> {
    let mut b = battle(ability::SCRAPPY)?;
    b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn ghost_blocks_tackle_without_scrappy() -> Result<()> {
    let mut b = battle(ability::THICK_FAT)?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
