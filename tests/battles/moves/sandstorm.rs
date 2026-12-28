use pc_test_suite::prelude::*;

#[test]
fn hurts_unprotected_targets() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn rock_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn has_four_turns_left_without_smooth_rock() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn smooth_rock_extends_sandstorm() -> Result<()> {
    let mut b = Battle::new(
        mon(ONIX, [SANDSTORM]).item(item::SMOOTH_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn ground_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(DIGLETT, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn steel_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(SKARMORY, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
