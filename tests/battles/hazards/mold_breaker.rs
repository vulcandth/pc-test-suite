use super::*;

fn force(ability: Ability, entrant: Mon, hazard: Move) -> Result<Battle> {
    let source = mon(GYARADOS, [SPIKES, TOXIC_SPIKES, ROAR, SPLASH]).ability(ability);
    let mut b = setup(Opponent, source, entrant, &[hazard])?;
    b.turn(ROAR, SPLASH)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(b)
}

fn koffing() -> Mon {
    mon(KOFFING, [SPLASH]).ability(ability::LEVITATE)
}

#[test]
fn mold_breaker_roar_exposes_levitate_to_spikes() -> Result<()> {
    let b = force(ability::MOLD_BREAKER, koffing(), SPIKES)?;
    assert_eq!(
        b.opponent().hp,
        b.opponent().max_hp - b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn roar_without_mold_breaker_keeps_levitate_active() -> Result<()> {
    let b = force(ability::MOXIE, koffing(), SPIKES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn mold_breaker_roar_permits_absorption_despite_levitate() -> Result<()> {
    let b = force(ability::MOLD_BREAKER, koffing(), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
fn levitate_prevents_absorption_after_an_ordinary_roar() -> Result<()> {
    let b = force(ability::MOXIE, koffing(), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn mold_breaker_roar_does_not_cancel_the_flying_type() -> Result<()> {
    let b = force(ability::MOLD_BREAKER, mon(PIDGEY, [SPLASH]), SPIKES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn mold_breaker_roar_does_not_cancel_the_air_balloon() -> Result<()> {
    let b = force(
        ability::MOLD_BREAKER,
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        SPIKES,
    )?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn mold_breaker_does_not_affect_a_voluntary_switch() -> Result<()> {
    let source = mon(GYARADOS, [SPIKES, SPLASH]).ability(ability::MOLD_BREAKER);
    let mut b = setup(Opponent, source, koffing(), &[SPIKES])?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn levitate_applies_again_after_the_roar_user_leaves() -> Result<()> {
    let source = mon(GYARADOS, [SPIKES, ROAR, EARTHQUAKE]).ability(ability::MOLD_BREAKER);
    let mut b = Battle::new([source, mon(EEVEE, [EARTHQUAKE])], [lead(), koffing()])?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(ROAR, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    let t = b.turn(EARTHQUAKE, SPLASH)?;
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}
