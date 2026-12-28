use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    let mut b = Battle::new(
        mon(KOFFING, [TACKLE]).ability(ability::STENCH),
        mon(MACHOP, [SPLASH]).ability(ability::NO_GUARD),
    )?;
    // Koffing must strike before Machop for a flinch to affect this turn.
    assert_eq!(b.player().speed, b.opponent().speed);
    b.speed_tie_roll(1);
    Ok(b)
}

#[test]
fn contact_flinches_on_roll_nine() -> Result<()> {
    let mut b = battle()?;
    let t = b.roll_in(100, 9).turn(TACKLE, SPLASH)?;
    assert_eq!(t.first, Player);
    b.messages().assert_contains("flinched!");
    Ok(())
}

#[test]
fn no_flinch_on_roll_ten() -> Result<()> {
    let mut b = battle()?;
    let t = b.roll_in(100, 10).turn(TACKLE, SPLASH)?;
    assert_eq!(t.first, Player);
    b.messages().assert_absent("flinched!");
    Ok(())
}
