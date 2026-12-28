use pc_test_suite::prelude::*;

fn bite(ability: Ability, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [SPLASH]).ability(ability),
        mon(RAICHU, [BITE]).ability(ability::NO_GUARD),
    )?;
    b.roll_in(100, roll).turn(SPLASH, BITE)?;
    Ok(b)
}

#[test]
fn a_flinch_raises_speed() -> Result<()> {
    let b = bite(ability::STEADFAST, 0)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn a_flinch_does_not_raise_speed_without_steadfast() -> Result<()> {
    let b = bite(ability::GUTS, 0)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn a_hit_without_a_flinch_does_not_raise_speed() -> Result<()> {
    let b = bite(ability::STEADFAST, 30)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
