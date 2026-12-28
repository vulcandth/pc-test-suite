use pc_test_suite::prelude::*;

fn survive(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).hp(2).item(item::FOCUS_BAND),
        mon(CHARMANDER, [DRAGON_RAGE]),
    )?;
    // The accuracy check comes before the raw byte for Focus Band.
    b.roll_in(100, 0).rolls([roll]).turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

#[test]
fn saves_an_injured_holder_on_byte_twenty_nine() -> Result<()> {
    let b = survive(29)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn a_lethal_hit_faints_the_holder_on_byte_thirty() -> Result<()> {
    let b = survive(30)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn a_save_does_not_consume_the_band() -> Result<()> {
    let b = survive(29)?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, item::FOCUS_BAND);
    Ok(())
}
