use crate::support::items::training;
use pc_test_suite::{Item, prelude::*};

fn share(held: Item) -> Result<(Battle, u32)> {
    let mut b = training(mon(MEW, [QUICK_ATTACK]), mon(EEVEE, [TACKLE]).item(held))?;
    let start = b.experience(Player, 2)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().slot, 1);
    let gain = b.experience(Player, 2)? - start;
    Ok((b, gain))
}
#[test]
fn awards_experience_to_a_member_on_the_bench() -> Result<()> {
    let (_b, gain) = share(item::EXP_SHARE)?;
    assert!(gain > 0);
    Ok(())
}

#[test]
fn no_experience_on_the_bench_without_the_item() -> Result<()> {
    let (_b, gain) = share(item::NO_ITEM)?;
    assert_eq!(gain, 0);
    Ok(())
}

#[test]
fn awards_effort_values_on_the_bench() -> Result<()> {
    let (b, _) = share(item::EXP_SHARE)?;
    assert_eq!(b.evs(Player, 2)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn no_effort_values_on_the_bench_without_the_item() -> Result<()> {
    let (b, _) = share(item::NO_ITEM)?;
    assert_eq!(b.evs(Player, 2)?, [0; 6]);
    Ok(())
}
