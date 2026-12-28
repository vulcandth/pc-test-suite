use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(CATERPIE, [SPLASH]).ability(ability),
        mon(EEVEE, [MUD_SLAP]),
    )
}

#[test]
fn blocks_the_accuracy_drop_from_mud_slap() -> Result<()> {
    let mut b = battle(ability::SHIELD_DUST)?;
    b.turn(SPLASH, MUD_SLAP)?;
    assert_eq!(b.player().stage(Accuracy), 0);
    Ok(())
}

#[test]
fn mud_slap_lowers_accuracy_without_shield_dust() -> Result<()> {
    let mut b = battle(ability::RUN_AWAY)?;
    b.turn(SPLASH, MUD_SLAP)?;
    assert_eq!(b.player().stage(Accuracy), -1);
    Ok(())
}
