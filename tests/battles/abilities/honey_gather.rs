use pc_test_suite::prelude::*;

fn victory() -> Result<Battle> {
    let player = mon(TEDDIURSA, [QUICK_ATTACK])
        .level(50)
        .ability(ability::HONEY_GATHER);
    let mut b = Battle::new(player, mon(MAGIKARP, [SPLASH]).level(5).hp(1))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    Ok(b)
}

#[test]
fn collects_honey_on_a_low_roll() -> Result<()> {
    let mut b = victory()?;
    b.roll_in(20, 0).finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::SWEET_HONEY);
    Ok(())
}

#[test]
fn leaves_the_slot_empty_on_a_high_roll() -> Result<()> {
    let mut b = victory()?;
    b.roll_in(20, 19).finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn last_successful_roll_at_level_50() -> Result<()> {
    let mut b = victory()?;
    b.roll_in(20, 4).finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::SWEET_HONEY);
    Ok(())
}

#[test]
fn first_failed_roll_at_level_50() -> Result<()> {
    let mut b = victory()?;
    b.roll_in(20, 5).finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}
