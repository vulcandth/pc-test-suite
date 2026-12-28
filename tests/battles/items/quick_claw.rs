use pc_test_suite::prelude::*;

fn order(roll: u8) -> Result<(Battle, Side)> {
    let mut b = Battle::new(
        mon(SNORLAX, [TACKLE]).item(item::QUICK_CLAW),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().speed < b.opponent().speed);
    let t = b.roll_in(100, roll).turn(TACKLE, SPLASH)?;
    Ok((b, t.first))
}

#[test]
fn moves_first_on_roll_nineteen() -> Result<()> {
    let (_b, first) = order(19)?;
    assert_eq!(first, Player);
    Ok(())
}

#[test]
fn moves_second_on_roll_twenty() -> Result<()> {
    let (_b, first) = order(20)?;
    assert_eq!(first, Opponent);
    Ok(())
}

#[test]
fn activation_does_not_consume_the_claw() -> Result<()> {
    let (b, _) = order(19)?;
    assert_eq!(b.player().item, item::QUICK_CLAW);
    Ok(())
}
