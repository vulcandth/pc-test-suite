use pc_test_suite::prelude::*;

#[test]
fn makes_the_faster_user_act_last() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).item(item::LAGGING_TAIL),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn magikarp_moves_first_without_lagging_tail() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}
