use pc_test_suite::{Item, prelude::*};

fn wild(held: Item) -> Result<Battle> {
    let b = Battle::wild(mon(SNORLAX, [SPLASH]).item(held), mon(JOLTEON, [TACKLE]))?;
    assert!(b.player().speed < b.opponent().speed);
    Ok(b)
}

#[test]
fn a_slow_holder_can_escape() -> Result<()> {
    let mut b = wild(item::SMOKE_BALL)?;
    b.turn(Run, TACKLE)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_slow_user_can_fail_without_the_ball() -> Result<()> {
    let mut b = wild(item::NO_ITEM)?;
    b.rolls([255]).turn(Run, TACKLE)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn no_enemy_attack_after_escape() -> Result<()> {
    let mut b = wild(item::SMOKE_BALL)?;
    b.turn(Run, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn the_enemy_can_attack_after_a_failed_attempt() -> Result<()> {
    let mut b = wild(item::NO_ITEM)?;
    b.rolls([255]).turn(Run, TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn the_holder_keeps_the_ball() -> Result<()> {
    let mut b = wild(item::SMOKE_BALL)?;
    b.turn(Run, TACKLE)?;
    assert_eq!(b.player().item, item::SMOKE_BALL);
    Ok(())
}

#[test]
fn the_escape_message_names_the_ball() -> Result<()> {
    let mut b = wild(item::SMOKE_BALL)?;
    let t = b.turn(Run, TACKLE)?;
    t.messages.assert_contains("Smoke Ball");
    Ok(())
}

#[test]
fn a_failed_attempt_does_not_name_the_ball() -> Result<()> {
    let mut b = wild(item::NO_ITEM)?;
    let t = b.rolls([255]).turn(Run, TACKLE)?;
    t.messages.assert_absent("Smoke Ball");
    Ok(())
}
