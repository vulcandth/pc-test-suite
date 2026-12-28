use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(KRABBY, [MUD_SLAP]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn removes_the_accuracy_drop_from_mud_slap() -> Result<()> {
    let mut b = battle(ability::SHEER_FORCE)?;
    b.turn(MUD_SLAP, SPLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}

#[test]
fn mud_slap_lowers_accuracy_without_sheer_force() -> Result<()> {
    let mut b = battle(ability::HYPER_CUTTER)?;
    b.turn(MUD_SLAP, SPLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}
