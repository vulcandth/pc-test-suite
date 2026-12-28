use pc_test_suite::prelude::*;

fn hit(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [KNOCK_OFF]),
        mon(GRIMER, [SPLASH])
            .ability(ability)
            .item(item::METAL_COAT),
    )?;
    b.turn(KNOCK_OFF, SPLASH)?;
    Ok(b)
}

#[test]
fn removes_the_item() -> Result<()> {
    let b = hit(ability::STENCH)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn sticky_hold_prevents_removal() -> Result<()> {
    let b = hit(ability::STICKY_HOLD)?;
    assert_eq!(b.opponent().item, item::METAL_COAT);
    Ok(())
}
