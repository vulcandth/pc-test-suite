//! Check one stat at a time. A starting stage applies after both entry effects.
mod accuracy;
mod changes;
mod damage;
mod speed;

use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(MEW, [SPLASH, SWORDS_DANCE])
}
fn foe() -> Mon {
    mon(SNORLAX, [SPLASH])
}

#[test]
fn the_player_can_start_at_the_lower_limit() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Player, Speed, -6)
        .start()?;
    assert_eq!(b.player().stage(Speed), -6);
    Ok(())
}

#[test]
fn the_opponent_can_start_at_the_upper_limit() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Opponent, Speed, 6)
        .start()?;
    assert_eq!(b.opponent().stage(Speed), 6);
    Ok(())
}

#[test]
fn a_stage_below_minus_six_is_invalid() -> Result<()> {
    let error = Battle::builder(user(), foe())
        .stage(Player, Speed, -7)
        .start()
        .err()
        .unwrap();
    assert!(error.to_string().contains("outside"));
    Ok(())
}

#[test]
fn a_stage_above_plus_six_is_invalid() -> Result<()> {
    let error = Battle::builder(user(), foe())
        .stage(Opponent, Speed, 7)
        .start()
        .err()
        .unwrap();
    assert!(error.to_string().contains("outside"));
    Ok(())
}

#[test]
fn one_side_cannot_specify_the_same_stat_twice() -> Result<()> {
    let error = Battle::builder(user(), foe())
        .stage(Player, Speed, 2)
        .stage(Player, Speed, 3)
        .start()
        .err()
        .unwrap();
    assert!(error.to_string().contains("duplicate"));
    Ok(())
}

#[test]
fn the_two_sides_can_have_different_stages_for_the_same_stat() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Player, Speed, 2)
        .stage(Opponent, Speed, -1)
        .start()?;
    assert_eq!(
        (b.player().stage(Speed), b.opponent().stage(Speed)),
        (2, -1)
    );
    Ok(())
}

#[test]
fn a_safari_encounter_has_no_active_stat_stages() -> Result<()> {
    let e = Battle::builder(user(), foe())
        .stage(Opponent, Speed, 1)
        .safari(30)
        .err()
        .unwrap();
    assert!(e.to_string().contains("stat stages"));
    Ok(())
}

#[test]
fn a_player_stage_leaves_the_opponent_unchanged() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Player, Defense, 3)
        .start()?;
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}

#[test]
fn an_opponent_stage_leaves_the_player_unchanged() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Opponent, Attack, -2)
        .start()?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn a_starting_stage_replaces_the_value_after_intimidate() -> Result<()> {
    let b = Battle::builder(user(), mon(ARBOK, [SPLASH]).ability(ability::INTIMIDATE))
        .stage(Player, Attack, 1)
        .start()?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn a_different_stat_leaves_the_intimidate_drop_intact() -> Result<()> {
    let b = Battle::builder(user(), mon(ARBOK, [SPLASH]).ability(ability::INTIMIDATE))
        .stage(Player, Defense, 1)
        .start()?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn a_starting_stage_does_not_spend_a_turn() -> Result<()> {
    let b = Battle::builder(user(), foe())
        .stage(Player, Attack, 2)
        .start()?;
    assert_eq!(b.state().turns, 0);
    Ok(())
}

#[test]
fn a_move_that_sets_the_same_stage_spends_a_turn() -> Result<()> {
    let mut b = Battle::new(user(), foe())?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.state().turns, 1);
    Ok(())
}
