use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(MURKROW, [GROWL]).ability(ability),
        mon(JOLTEON, [SPLASH]),
    )
}

#[test]
fn lets_a_slower_status_move_act_first() -> Result<()> {
    let mut b = battle(ability::PRANKSTER)?;
    let t = b.turn(GROWL, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn faster_opponent_acts_first_without_prankster() -> Result<()> {
    let mut b = battle(ability::INSOMNIA)?;
    let t = b.turn(GROWL, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}
