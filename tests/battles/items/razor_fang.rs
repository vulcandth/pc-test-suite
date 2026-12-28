use crate::support::items::flinch_item;
use pc_test_suite::prelude::*;

#[test]
fn tackle_causes_a_flinch_on_roll_nine() -> Result<()> {
    flinch_item(item::RAZOR_FANG, 9, true)
}

#[test]
fn no_flinch_on_roll_ten() -> Result<()> {
    flinch_item(item::RAZOR_FANG, 10, false)
}

#[test]
fn no_second_flinch_chance_for_bite() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [BITE])
            .ability(ability::NO_GUARD)
            .item(item::RAZOR_FANG),
        mon(EEVEE, [SWORDS_DANCE]),
    )?;
    b.roll_in(100, 30).turn(BITE, SWORDS_DANCE)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}
