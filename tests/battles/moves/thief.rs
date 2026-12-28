use pc_test_suite::prelude::*;

fn steal(user: Mon, ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        user,
        mon(GRIMER, [SPLASH])
            .ability(ability)
            .item(item::METAL_COAT),
    )?;
    b.turn(THIEF, SPLASH)?;
    Ok(b)
}

#[test]
fn empty_slot_receives_the_item() -> Result<()> {
    let b = steal(mon(EEVEE, [THIEF]), ability::STENCH)?;
    assert_eq!(b.player().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn the_target_loses_the_item() -> Result<()> {
    let b = steal(mon(EEVEE, [THIEF]), ability::STENCH)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn occupied_slot_prevents_theft() -> Result<()> {
    let b = steal(mon(EEVEE, [THIEF]).item(item::LEFTOVERS), ability::STENCH)?;
    assert_eq!(b.opponent().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn sticky_hold_prevents_theft() -> Result<()> {
    let b = steal(mon(EEVEE, [THIEF]), ability::STICKY_HOLD)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
