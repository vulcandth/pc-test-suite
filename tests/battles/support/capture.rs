use pc_test_suite::{BattleBuilder, prelude::*};

/// At full HP a healthy Eevee has a rate of 15 with a Poké Ball.
pub(crate) fn wild() -> BattleBuilder {
    Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild()
}

pub(crate) fn rate(setup: BattleBuilder, ball: Item, expected: u8) -> Result<()> {
    let mut b = setup.bag([(ball, 1)]).start()?;
    let t = b.turn(use_item(ball), SPLASH)?;
    assert_eq!(t.catch_rate, Some(expected), "{ball:?}");
    Ok(())
}

pub(crate) fn target(species: pc_test_suite::Species, ball: Item, expected: u8) -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(species, [SPLASH])).wild();
    rate(setup, ball, expected)
}

pub(crate) fn trainer(ball: Item) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .bag([(ball, 1)])
        .start()?;
    let t = b.turn(use_item(ball), SPLASH)?;
    assert_eq!(t.catch_rate, None);
    assert_eq!(b.state().outcome, Outcome::InProgress);
    assert_eq!(b.quantity(ball)?, 0);
    assert_eq!(b.emulator().byte("wPartyCount")?, 1);
    Ok(())
}

pub(crate) fn caught(ball: Item, target: Mon) -> Result<Battle> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), target)
        .wild()
        .bag([(ball, 1)])
        .start()?;
    b.shake_rolls([0; 4]).turn(use_item(ball), SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Caught);
    assert_eq!(b.quantity(ball)?, 0);
    assert_eq!(b.emulator().byte("wPartyCount")?, 2);
    Ok(b)
}

pub(crate) fn recorded(ball: Item) -> Result<()> {
    let b = caught(ball, mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.emulator().byte("wPartyMon2CaughtBall")? & 0x1f, ball.id());
    Ok(())
}
