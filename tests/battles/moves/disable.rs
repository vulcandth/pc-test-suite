use pc_test_suite::prelude::*;

#[test]
fn affects_the_last_move() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().disable_turns, 4);
    Ok(())
}

#[test]
fn needs_a_previous_move() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [DISABLE]), mon(EEVEE, [SPLASH, TACKLE]))?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().disable_turns, 0);
    Ok(())
}

#[test]
fn cannot_select_a_move_with_zero_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]).pp(SPLASH, 1),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().disable_turns, 0);
    Ok(())
}

#[test]
fn one_remaining_pp_allows_disable() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]).pp(SPLASH, 2),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().disable_turns, 4);
    Ok(())
}

#[test]
fn allows_a_different_move() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]),
    )?;
    b.turn(DISABLE, SPLASH)?;
    let pp = b.opponent().pp(TACKLE);
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().pp(TACKLE), pp - 1);
    Ok(())
}

#[test]
fn ends_after_four_turns() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]),
    )?;
    b.turn(DISABLE, SPLASH)?;
    for _ in 0..4 {
        b.turn(SPLASH, TACKLE)?;
    }
    assert_eq!(b.opponent().disable_turns, 0);
    Ok(())
}

#[test]
fn remains_after_three_turns() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]),
    )?;
    b.turn(DISABLE, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, TACKLE)?;
    }
    assert_eq!(b.opponent().disable_turns, 1);
    Ok(())
}

#[test]
fn mental_herb_cures_disable() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]).item(item::MENTAL_HERB),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().disable_turns, 0);
    Ok(())
}

#[test]
fn consumes_mental_herb() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [DISABLE, SPLASH]),
        mon(EEVEE, [SPLASH, TACKLE]).item(item::MENTAL_HERB),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn failed_disable_leaves_mental_herb() -> Result<()> {
    let mut b = Battle::new(
        mon(PIKACHU, [DISABLE]),
        mon(EEVEE, [SPLASH, TACKLE]).item(item::MENTAL_HERB),
    )?;
    b.turn(DISABLE, SPLASH)?;
    assert_eq!(b.opponent().item, item::MENTAL_HERB);
    Ok(())
}
