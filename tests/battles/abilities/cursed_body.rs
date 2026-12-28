use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [WATER_GUN, SPLASH]),
        mon(GENGAR, [SPLASH]).ability(ability::CURSED_BODY),
    )
}

#[test]
fn disables_the_move_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(WATER_GUN, SPLASH)?;
    // The four turns include the turn of the hit.
    assert_eq!(b.player().disable_turns, 3);
    Ok(())
}

#[test]
fn no_disable_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 3).turn(WATER_GUN, SPLASH)?;
    assert_eq!(b.player().disable_turns, 0);
    Ok(())
}

#[test]
fn last_blocked_choice_is_three_turns_after_the_hit() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(WATER_GUN, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    let err = b.check_action(Player, WATER_GUN).unwrap_err();
    assert!(err.to_string().contains("disabled"));
    Ok(())
}

#[test]
fn move_is_available_four_turns_after_the_hit() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(WATER_GUN, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    b.check_action(Player, WATER_GUN)?;
    Ok(())
}
