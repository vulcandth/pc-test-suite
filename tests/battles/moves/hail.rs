use pc_test_suite::prelude::*;

#[test]
fn hurts_unprotected_targets() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn ice_type_ignores_hail() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn has_four_turns_left_without_icy_rock() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn icy_rock_extends_hail() -> Result<()> {
    let mut b = Battle::new(
        mon(LAPRAS, [HAIL]).item(item::ICY_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}
