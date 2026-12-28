use crate::support::items::training;
use pc_test_suite::{Item, prelude::*};

fn gain(lead: Item, bench: Item) -> Result<(Battle, u32)> {
    let mut b = training(
        mon(MEW, [QUICK_ATTACK]).item(lead),
        mon(EEVEE, [TACKLE]).item(bench),
    )?;
    let start = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    let points = b.experience(Player, 1)? - start;
    assert!(points > 0);
    Ok((b, points))
}
#[test]
fn increases_experience_for_the_holder() -> Result<()> {
    let (_b, boost) = gain(item::LUCKY_EGG, item::NO_ITEM)?;
    let (_control, base) = gain(item::NO_ITEM, item::NO_ITEM)?;
    assert!(boost > base);
    Ok(())
}

#[test]
fn no_bonus_when_the_holder_stays_on_the_bench() -> Result<()> {
    let (_b, points) = gain(item::NO_ITEM, item::LUCKY_EGG)?;
    let (_control, base) = gain(item::NO_ITEM, item::NO_ITEM)?;
    assert_eq!(points, base);
    Ok(())
}
