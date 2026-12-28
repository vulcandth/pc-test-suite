use pc_test_suite::prelude::*;

fn kick(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(mon(RAICHU, [HI_JUMP_KICK]), mon(SQUIRTLE, [SPLASH]))?;
    b.roll_in(100, roll)
        .roll_in(24, 23)
        .turn(HI_JUMP_KICK, SPLASH)?;
    Ok(b)
}

#[test]
fn a_miss_costs_half_of_max_hp() -> Result<()> {
    let b = kick(90)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 2);
    Ok(())
}

#[test]
fn no_crash_on_a_hit() -> Result<()> {
    let b = kick(89)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
