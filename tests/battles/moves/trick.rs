use pc_test_suite::prelude::*;

fn exchange(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [TRICK]).item(item::LEFTOVERS),
        mon(GRIMER, [SPLASH])
            .ability(ability)
            .item(item::METAL_COAT),
    )?;
    b.turn(TRICK, SPLASH)?;
    Ok(b)
}

#[test]
fn user_gets_the_targets_item() -> Result<()> {
    let b = exchange(ability::STENCH)?;
    assert_eq!(b.player().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn target_gets_the_users_item() -> Result<()> {
    let b = exchange(ability::STENCH)?;
    assert_eq!(b.opponent().item, item::LEFTOVERS);
    Ok(())
}

#[test]
fn sticky_hold_keeps_the_targets_item() -> Result<()> {
    let b = exchange(ability::STICKY_HOLD)?;
    assert_eq!(b.opponent().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn sticky_hold_keeps_the_users_item_in_place() -> Result<()> {
    let b = exchange(ability::STICKY_HOLD)?;
    assert_eq!(b.player().item, item::LEFTOVERS);
    Ok(())
}
