use pc_test_suite::prelude::*;

fn transform(response: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(DITTO, [TRANSFORM]).ability(ability::LIMBER),
        mon(JOLTEON, [response, THUNDERBOLT]),
    )?;
    b.turn(TRANSFORM, response)?;
    Ok(b)
}

#[test]
fn copies_the_target() -> Result<()> {
    let b = transform(SPLASH)?;
    assert!(b.player().transformed());
    Ok(())
}

#[test]
fn copies_the_second_move() -> Result<()> {
    let b = transform(SPLASH)?;
    assert_eq!(b.player().moves[1], THUNDERBOLT);
    Ok(())
}

#[test]
fn a_substitute_prevents_transformation() -> Result<()> {
    let b = transform(SUBSTITUTE)?;
    assert!(!b.player().transformed());
    Ok(())
}

#[test]
fn a_substitute_prevents_the_move_copy() -> Result<()> {
    let b = transform(SUBSTITUTE)?;
    assert_eq!(b.player().moves[1], NO_MOVE);
    Ok(())
}
