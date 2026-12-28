use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DROWZEE, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]).status(Status::Sleep(4)),
    )
}

#[test]
fn removes_an_eighth_of_the_sleeping_opponents_hp() -> Result<()> {
    let mut b = battle(ability::BAD_DREAMS)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn sleep_does_not_cause_damage_without_bad_dreams() -> Result<()> {
    let mut b = battle(ability::INNER_FOCUS)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
