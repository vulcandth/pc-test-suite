use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SLOWPOKE, [SPLASH]).ability(ability).female(true),
        mon(EEVEE, [ATTRACT]),
    )
}

#[test]
fn prevents_attraction() -> Result<()> {
    let mut b = battle(ability::OBLIVIOUS)?;
    b.turn(SPLASH, ATTRACT)?;
    assert!(!b.player().attracted());
    Ok(())
}

#[test]
fn attract_works_without_oblivious() -> Result<()> {
    let mut b = battle(ability::OWN_TEMPO)?;
    b.turn(SPLASH, ATTRACT)?;
    assert!(b.player().attracted());
    Ok(())
}
