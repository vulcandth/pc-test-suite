use pc_test_suite::prelude::*;

fn scatter(response: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(MEOWTH, [PAY_DAY]).level(30), mon(JOLTEON, [response]))?;
    b.turn(PAY_DAY, response)?;
    Ok(b)
}

#[test]
fn adds_five_times_the_user_level() -> Result<()> {
    let b = scatter(SPLASH)?;
    assert_eq!(b.emulator().read::<3>("wPayDayMoney")?, [0, 0, 150]);
    Ok(())
}

#[test]
fn a_substitute_prevents_the_payment() -> Result<()> {
    let b = scatter(SUBSTITUTE)?;
    assert_eq!(b.emulator().read::<3>("wPayDayMoney")?, [0, 0, 0]);
    Ok(())
}
