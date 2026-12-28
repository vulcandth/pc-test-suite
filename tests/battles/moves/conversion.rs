use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(PORYGON, [CONVERSION, WATER_GUN, EMBER, TACKLE]).ability(ability::ANALYTIC),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn uses_the_selected_water_move() -> Result<()> {
    let mut b = battle()?;
    b.choose_move(WATER_GUN).turn(CONVERSION, SPLASH)?;
    assert_eq!(b.player().types, [types::WATER; 2]);
    Ok(())
}

#[test]
fn a_different_selection_gives_fire() -> Result<()> {
    let mut b = battle()?;
    b.choose_move(EMBER).turn(CONVERSION, SPLASH)?;
    assert_eq!(b.player().types, [types::FIRE; 2]);
    Ok(())
}

#[test]
fn the_current_type_requires_a_new_selection() -> Result<()> {
    let mut b = battle()?;
    b.choose_move(TACKLE)
        .choose_move(EMBER)
        .turn(CONVERSION, SPLASH)?;
    assert_eq!(b.player().types, [types::FIRE; 2]);
    Ok(())
}

#[test]
fn no_change_without_a_different_move_type() -> Result<()> {
    let mut b = Battle::new(
        mon(PORYGON, [CONVERSION, TACKLE]).ability(ability::ANALYTIC),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(CONVERSION, SPLASH)?;
    assert_eq!(b.player().types, [types::NORMAL; 2]);
    Ok(())
}
