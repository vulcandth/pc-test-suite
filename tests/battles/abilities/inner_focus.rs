use pc_test_suite::prelude::*;

fn bite(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(DROWZEE, [SWORDS_DANCE]).ability(ability),
        mon(RAICHU, [BITE]).ability(ability::NO_GUARD),
    )?;
    b.roll_in(100, 0).turn(SWORDS_DANCE, BITE)?;
    Ok(b)
}

#[test]
fn can_act_after_a_flinch_roll() -> Result<()> {
    let b = bite(ability::INNER_FOCUS)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn the_same_roll_prevents_action_without_inner_focus() -> Result<()> {
    let b = bite(ability::INSOMNIA)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
