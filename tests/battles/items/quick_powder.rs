use pc_test_suite::prelude::*;

fn speed(
    species: pc_test_suite::Species,
    held: pc_test_suite::Item,
    multiplier: u16,
) -> Result<()> {
    let b = Battle::new(mon(species, [SPLASH]).item(held), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed * multiplier);
    Ok(())
}
#[test]
fn doubles_speed_for_ditto() -> Result<()> {
    speed(DITTO, item::QUICK_POWDER, 2)
}

#[test]
fn normal_speed_without_powder() -> Result<()> {
    speed(DITTO, item::NO_ITEM, 1)
}

#[test]
fn normal_speed_for_eevee() -> Result<()> {
    speed(EEVEE, item::QUICK_POWDER, 1)
}

#[test]
fn the_speed_boost_ends_after_transform() -> Result<()> {
    let mut b = Battle::new(
        mon(DITTO, [TRANSFORM])
            .ability(ability::LIMBER)
            .item(item::QUICK_POWDER),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(TRANSFORM, SPLASH)?;
    assert!(b.player().transformed());
    assert_eq!(b.effective_speed(Player)?, b.opponent().speed);
    Ok(())
}
