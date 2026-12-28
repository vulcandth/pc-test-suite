use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(ELECTIVIRE, [SPLASH]).ability(ability),
        mon(EEVEE, [THUNDERSHOCK]),
    )
}

#[test]
fn raises_speed_after_thundershock() -> Result<()> {
    let mut b = battle(ability::MOTOR_DRIVE)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn no_boost_without_the_ability() -> Result<()> {
    let mut b = battle(ability::VITAL_SPIRIT)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn prevents_damage_from_thundershock() -> Result<()> {
    let mut b = battle(ability::MOTOR_DRIVE)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn thundershock_hits_without_the_ability() -> Result<()> {
    let mut b = battle(ability::VITAL_SPIRIT)?;
    b.turn(SPLASH, THUNDERSHOCK)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
