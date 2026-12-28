use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(OCTILLERY, [SPLASH]).ability(ability),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(EEVEE, [ROAR]),
    )
}

#[test]
fn prevents_a_forced_switch() -> Result<()> {
    let mut b = battle(ability::SUCTION_CUPS)?;
    b.turn(SPLASH, ROAR)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn roar_replaces_the_user_without_suction_cups() -> Result<()> {
    let mut b = battle(ability::SNIPER)?;
    b.turn(SPLASH, ROAR)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}
