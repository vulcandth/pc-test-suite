use pc_test_suite::prelude::*;

fn survive(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).hp(2).item(item::FOCUS_BAND),
        mon(CHARMANDER, [DRAGON_RAGE]),
    )?;
    b.accuracy_roll(Opponent, 0)
        .roll_in(100, roll)
        .turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

#[test]
fn saves_an_injured_holder_on_roll_nine() -> Result<()> {
    let b = survive(9)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn a_lethal_hit_faints_the_holder_on_roll_ten() -> Result<()> {
    let b = survive(10)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn a_save_does_not_consume_the_band() -> Result<()> {
    let b = survive(9)?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, item::FOCUS_BAND);
    Ok(())
}
