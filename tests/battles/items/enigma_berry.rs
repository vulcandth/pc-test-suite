use crate::support::items::on_hit;
use pc_test_suite::prelude::*;

#[test]
fn heals_a_quarter_after_a_super_effective_hit() -> Result<()> {
    let b = on_hit(item::ENIGMA_BERRY, BRICK_BREAK)?;
    let normal = on_hit(item::NO_ITEM, BRICK_BREAK)?;
    assert_eq!(
        b.opponent().hp,
        normal.opponent().hp + b.opponent().max_hp / 4
    );
    Ok(())
}

#[test]
fn no_heal_after_a_neutral_hit() -> Result<()> {
    let b = on_hit(item::ENIGMA_BERRY, TACKLE)?;
    let normal = on_hit(item::NO_ITEM, TACKLE)?;
    assert_eq!(b.opponent().hp, normal.opponent().hp);
    Ok(())
}

#[test]
fn consumed_after_a_super_effective_hit() -> Result<()> {
    let b = on_hit(item::ENIGMA_BERRY, BRICK_BREAK)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn kept_after_a_neutral_hit() -> Result<()> {
    let b = on_hit(item::ENIGMA_BERRY, TACKLE)?;
    assert_eq!(b.opponent().item, item::ENIGMA_BERRY);
    Ok(())
}
