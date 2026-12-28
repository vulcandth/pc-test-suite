use pc_test_suite::prelude::*;

#[test]
fn damages_the_target_at_zero_pp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]).pp(TACKLE, 0), mon(MAGIKARP, [SPLASH]))?;
    b.turn(STRUGGLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn costs_a_quarter_of_max_hp() -> Result<()> {
    // Use an exact quarter here. The separate recoil tests check fractional values.
    let user = mon(EEVEE, [TACKLE]).evs([16, 0, 0, 0, 0, 0]).pp(TACKLE, 0);
    let mut b = Battle::new(user, mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().max_hp, 132);
    b.turn(STRUGGLE, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, 33);
    Ok(())
}

#[test]
fn opponent_can_also_struggle() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [TACKLE]).pp(TACKLE, 0))?;
    b.turn(SPLASH, STRUGGLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn one_pp_allows_tackle_without_recoil() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]).pp(TACKLE, 1), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
