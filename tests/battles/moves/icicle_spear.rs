use crate::support::moves::multiple_hits;
use pc_test_suite::prelude::*;

#[test]
fn minimum_of_two_hits() -> Result<()> {
    let b = multiple_hits(ICICLE_SPEAR, 0)?;
    b.messages().assert_contains("2 times!");
    Ok(())
}

#[test]
fn maximum_of_five_hits() -> Result<()> {
    let b = multiple_hits(ICICLE_SPEAR, 3)?;
    b.messages().assert_contains("5 times!");
    Ok(())
}

#[test]
fn multiple_hits_cost_only_one_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [ICICLE_SPEAR])
            .ability(ability::NO_GUARD)
            .pp(ICICLE_SPEAR, 3),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(6, 3).turn(ICICLE_SPEAR, SPLASH)?;
    assert_eq!(b.player().pp(ICICLE_SPEAR), 2);
    Ok(())
}

#[test]
fn no_hits_through_protect() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [ICICLE_SPEAR]).ability(ability::NO_GUARD),
        mon(SNORLAX, [PROTECT]),
    )?;
    b.turn(ICICLE_SPEAR, PROTECT)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
