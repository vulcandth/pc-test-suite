use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SYLVEON, [TACKLE]).ability(ability),
        mon(GASTLY, [SPLASH]),
    )
}

#[test]
fn a_normal_move_can_hit_a_ghost() -> Result<()> {
    let mut b = battle(ability::PIXILATE)?;
    b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_misses_a_ghost_without_pixilate() -> Result<()> {
    let mut b = battle(ability::CUTE_CHARM)?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
