use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(mon(CLEFAIRY, [METRONOME]), mon(SNORLAX, [SPLASH]))
}

#[test]
fn calls_swords_dance() -> Result<()> {
    let mut b = battle()?;
    b.rolls([SWORDS_DANCE.id()]).turn(METRONOME, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn a_defensive_move_does_not_raise_attack() -> Result<()> {
    let mut b = battle()?;
    b.rolls([DEFENSE_CURL.id()]).turn(METRONOME, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn rejects_itself_before_the_next_choice() -> Result<()> {
    let mut b = battle()?;
    b.rolls([METRONOME.id(), DEFENSE_CURL.id()])
        .turn(METRONOME, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}
