use pc_test_suite::{Item, prelude::*};

fn prize(lead: Item, bench: Item) -> Result<(Battle, u32)> {
    let mut b = Battle::new(
        [
            mon(MEW, [QUICK_ATTACK]).item(lead),
            mon(EEVEE, [TACKLE]).item(bench),
        ],
        mon(MAGIKARP, [SPLASH]).level(5).hp(1),
    )?;
    let before = b.money()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    let gain = b.money()? - before;
    assert!(gain > 0);
    Ok((b, gain))
}
#[test]
fn doubles_the_prize_for_an_active_holder() -> Result<()> {
    let (_b, boost) = prize(item::AMULET_COIN, item::NO_ITEM)?;
    let (_base, normal) = prize(item::NO_ITEM, item::NO_ITEM)?;
    assert_eq!(boost, 2 * normal);
    Ok(())
}

#[test]
fn no_bonus_for_an_inactive_holder() -> Result<()> {
    let (_b, amount) = prize(item::NO_ITEM, item::AMULET_COIN)?;
    let (_base, normal) = prize(item::NO_ITEM, item::NO_ITEM)?;
    assert_eq!(amount, normal);
    Ok(())
}

#[test]
fn the_coin_stays_with_the_holder() -> Result<()> {
    let (b, _) = prize(item::AMULET_COIN, item::NO_ITEM)?;
    assert_eq!(b.party(Player, 1)?.item, item::AMULET_COIN);
    Ok(())
}
