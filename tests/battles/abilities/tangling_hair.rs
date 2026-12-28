use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DIGLETT, [SPLASH]).form(form::ALOLAN).ability(ability),
        mon(EEVEE, [TACKLE]),
    )
}

#[test]
fn contact_lowers_the_attackers_speed() -> Result<()> {
    let mut b = battle(ability::TANGLING_HAIR)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().stage(Speed), -1);
    Ok(())
}

#[test]
fn speed_stays_level_without_tangling_hair() -> Result<()> {
    let mut b = battle(ability::SAND_FORCE)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().stage(Speed), 0);
    Ok(())
}
