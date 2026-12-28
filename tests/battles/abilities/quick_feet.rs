use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(JOLTEON, [SPLASH])
            .status(Status::Paralysis)
            .ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn poison_increases_speed() -> Result<()> {
    let b = Battle::new(
        mon(JOLTEON, [SPLASH])
            .status(Status::Poison)
            .ability(ability::QUICK_FEET),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.effective_speed(Player)?, 3 * b.player().speed / 2);
    Ok(())
}

#[test]
fn full_health_keeps_normal_speed() -> Result<()> {
    let b = Battle::new(
        mon(JOLTEON, [SPLASH])
            .status(Status::Healthy)
            .ability(ability::QUICK_FEET),
        mon(EEVEE, [SPLASH]),
    )?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}

#[test]
fn paralysis_increases_speed() -> Result<()> {
    let b = battle(ability::QUICK_FEET)?;
    assert_eq!(b.effective_speed(Player)?, 3 * b.player().speed / 2);
    Ok(())
}

#[test]
fn paralysis_halves_speed_without_the_ability() -> Result<()> {
    let b = battle(ability::VOLT_ABSORB)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed / 2);
    Ok(())
}
