use pc_test_suite::prelude::*;

#[test]
fn deals_forty_hp() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SQUIRTLE, [SPLASH]))?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 40);
    Ok(())
}

#[test]
fn fairy_takes_no_fixed_damage() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(CLEFAIRY, [SPLASH]))?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
