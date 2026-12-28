use pc_test_suite::prelude::*;

#[test]
fn halves_current_hp() -> Result<()> {
    let user = mon(MACHOP, [SUPER_FANG]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(SNORLAX, [SPLASH]).hp(80))?;
    b.turn(SUPER_FANG, SPLASH)?;
    assert_eq!(b.opponent().hp, 40);
    Ok(())
}

#[test]
fn minimum_damage_knocks_out_a_target_at_one_hp() -> Result<()> {
    let user = mon(MACHOP, [SUPER_FANG]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(SNORLAX, [SPLASH]).hp(1))?;
    b.turn(SUPER_FANG, SPLASH)?;
    assert_eq!(b.opponent().hp, 0);
    Ok(())
}

#[test]
fn ghost_takes_no_damage() -> Result<()> {
    let user = mon(MACHOP, [SUPER_FANG]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(GASTLY, [SPLASH]).hp(80))?;
    b.turn(SUPER_FANG, SPLASH)?;
    assert_eq!(b.opponent().hp, 80);
    Ok(())
}
