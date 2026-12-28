use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(CLOYSTER, [SANDSTORM]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn prevents_sandstorm_damage() -> Result<()> {
    let mut b = battle(ability::OVERCOAT)?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn sandstorm_damages_without_overcoat() -> Result<()> {
    let mut b = battle(ability::SKILL_LINK)?;
    b.turn(SANDSTORM, SPLASH)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn prevents_spore() -> Result<()> {
    let mut b = Battle::new(
        mon(CLOYSTER, [SPLASH]).ability(ability::OVERCOAT),
        mon(EEVEE, [SPORE]),
    )?;
    b.turn(SPLASH, SPORE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_causes_sleep_without_overcoat() -> Result<()> {
    let mut b = Battle::new(
        mon(CLOYSTER, [SPLASH]).ability(ability::SKILL_LINK),
        mon(EEVEE, [SPORE]),
    )?;
    b.turn(SPLASH, SPORE)?;
    assert!(matches!(b.player().status, Status::Sleep(_)));
    Ok(())
}
