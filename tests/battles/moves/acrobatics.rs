use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(held: pc_test_suite::Item, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [ACROBATICS])
            .ability(ability::NO_GUARD)
            .item(held),
        mon(EEVEE, [SPLASH]),
    )?;

    check_hit(&mut b, ACROBATICS, SPLASH, Physical(55), multiplier)
}

#[test]
fn double_damage_without_an_item() -> Result<()> {
    hit(item::NO_ITEM, 2)
}

#[test]
fn normal_damage_with_an_item() -> Result<()> {
    hit(item::METAL_COAT, 1)
}
