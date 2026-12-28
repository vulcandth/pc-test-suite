use pc_test_suite::{Item, prelude::*};

fn bite(item: Item) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [BUG_BITE]).hp(20),
        mon(SNORLAX, [SPLASH]).item(item),
    )?;
    b.turn(BUG_BITE, SPLASH)?;
    Ok(b)
}

#[test]
fn eats_the_targets_oran_berry() -> Result<()> {
    let b = bite(item::ORAN_BERRY)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn the_berry_heals_the_attacker() -> Result<()> {
    let b = bite(item::ORAN_BERRY)?;
    assert_eq!(b.player().hp, 30);
    Ok(())
}

#[test]
fn a_non_berry_item_stays_with_the_target() -> Result<()> {
    let b = bite(item::METAL_COAT)?;
    assert_eq!(b.opponent().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn a_non_berry_item_does_not_heal_the_attacker() -> Result<()> {
    let b = bite(item::METAL_COAT)?;
    assert_eq!(b.player().hp, 20);
    Ok(())
}
