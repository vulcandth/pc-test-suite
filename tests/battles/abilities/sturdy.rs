use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(ONIX, [SPLASH]).level(5).ability(ability),
        mon(SQUIRTLE, [SURF]),
    )
}

#[test]
fn survives_a_lethal_hit() -> Result<()> {
    let mut b = battle(ability::STURDY)?;
    b.turn(SPLASH, SURF)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn surf_knocks_out_onix_without_sturdy() -> Result<()> {
    let mut b = battle(ability::ROCK_HEAD)?;
    b.turn(SPLASH, SURF)?;
    assert!(b.player().fainted());
    Ok(())
}
