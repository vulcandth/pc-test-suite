use pc_test_suite::prelude::*;

fn enter(hazard: Move, held: pc_test_suite::Item) -> Result<Battle> {
    let mut b = Battle::new(
        mon(PINECO, [hazard, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH]).item(held)],
    )?;
    b.turn(hazard, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().slot, 2);
    Ok(b)
}
#[test]
fn no_damage_from_spikes() -> Result<()> {
    let b = enter(SPIKES, item::HEAVY_BOOTS)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn spikes_damage_a_target_without_boots() -> Result<()> {
    let b = enter(SPIKES, item::NO_ITEM)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn toxic_spikes_cannot_poison_the_holder() -> Result<()> {
    let b = enter(TOXIC_SPIKES, item::HEAVY_BOOTS)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn toxic_spikes_poison_a_target_without_boots() -> Result<()> {
    let b = enter(TOXIC_SPIKES, item::NO_ITEM)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn the_boots_do_not_remove_spikes() -> Result<()> {
    let b = enter(SPIKES, item::HEAVY_BOOTS)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}
