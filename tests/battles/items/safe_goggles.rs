use pc_test_suite::prelude::*;

fn expose(action: Move, held: pc_test_suite::Item) -> Result<Battle> {
    let mut b = Battle::new(mon(SLOWPOKE, [action]), mon(EEVEE, [SPLASH]).item(held))?;
    b.turn(action, SPLASH)?;
    Ok(b)
}
#[test]
fn prevent_sandstorm_damage() -> Result<()> {
    let b = expose(SANDSTORM, item::SAFE_GOGGLES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn sandstorm_hurts_without_goggles() -> Result<()> {
    let b = expose(SANDSTORM, item::NO_ITEM)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn prevent_hail_damage() -> Result<()> {
    let b = expose(HAIL, item::SAFE_GOGGLES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn hail_hurts_without_goggles() -> Result<()> {
    let b = expose(HAIL, item::NO_ITEM)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn block_spore() -> Result<()> {
    let b = expose(SPORE, item::SAFE_GOGGLES)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_works_without_goggles() -> Result<()> {
    let b = expose(SPORE, item::NO_ITEM)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}
