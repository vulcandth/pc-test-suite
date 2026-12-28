use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GEODUDE, [TACKLE]).form(form::ALOLAN).ability(ability),
        mon(SANDSHREW, [SPLASH]),
    )
}

#[test]
fn ground_type_stops_the_converted_move() -> Result<()> {
    let mut b = battle(ability::GALVANIZE)?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_hits_ground_without_galvanize() -> Result<()> {
    let mut b = battle(ability::STURDY)?;
    b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}
