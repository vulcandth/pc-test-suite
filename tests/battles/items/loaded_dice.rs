use pc_test_suite::prelude::*;

fn hits(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [FURY_STRIKES])
            .ability(ability::NO_GUARD)
            .item(item::LOADED_DICE),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([roll]).turn(FURY_STRIKES, SPLASH)?;
    Ok(b)
}

#[test]
fn minimum_of_four_hits() -> Result<()> {
    let b = hits(0)?;
    b.messages().assert_contains("4 times!");
    Ok(())
}

#[test]
fn maximum_of_five_hits() -> Result<()> {
    let b = hits(1)?;
    b.messages().assert_contains("5 times!");
    Ok(())
}

#[test]
fn two_hits_are_possible_without_the_dice() -> Result<()> {
    let b = crate::support::moves::multiple_hits(FURY_STRIKES, 0)?;
    b.messages().assert_contains("2 times!");
    Ok(())
}

#[test]
fn double_kick_still_hits_twice() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [DOUBLE_KICK]).level(25).item(item::LOADED_DICE),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(DOUBLE_KICK, SPLASH)?;
    b.messages().assert_contains("2 times!");
    Ok(())
}
