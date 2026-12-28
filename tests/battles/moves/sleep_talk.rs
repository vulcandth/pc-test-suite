use pc_test_suite::prelude::*;

fn sleep_talk(status: Status) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SLEEP_TALK, SWORDS_DANCE])
            .status(status)
            .pp(SWORDS_DANCE, 10),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SLEEP_TALK, SPLASH)?;
    Ok(b)
}

#[test]
#[ignore = "Sleep Talk selects the wrong slot on 8d20fd09. See docs/regressions.md."]
fn uses_the_other_move_during_sleep() -> Result<()> {
    let b = sleep_talk(Status::Sleep(3))?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn does_nothing_while_awake() -> Result<()> {
    let b = sleep_talk(Status::Healthy)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_called_move_keeps_its_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SLEEP_TALK, SWORDS_DANCE, DIG, FLY])
            .status(Status::Sleep(3))
            .pp(SWORDS_DANCE, 10),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SLEEP_TALK, SPLASH)?;
    b.messages().assert_contains("Eevee used Swords Dance!");
    assert_eq!(b.player().pp(SWORDS_DANCE), 10);
    Ok(())
}

#[test]
fn using_the_move_directly_costs_one_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).pp(SWORDS_DANCE, 10),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().pp(SWORDS_DANCE), 9);
    Ok(())
}

#[test]
#[ignore = "Sleep Talk selects the wrong slot on 8d20fd09. See docs/regressions.md."]
fn uses_the_only_eligible_move_in_three_slots() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SLEEP_TALK, SWORDS_DANCE, DIG]).status(Status::Sleep(3)),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SLEEP_TALK, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn uses_the_only_eligible_move_in_four_slots() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SLEEP_TALK, SWORDS_DANCE, DIG, FLY]).status(Status::Sleep(3)),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SLEEP_TALK, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn no_stat_change_without_an_eligible_move() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SLEEP_TALK, DIG]).status(Status::Sleep(3)),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SLEEP_TALK, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
