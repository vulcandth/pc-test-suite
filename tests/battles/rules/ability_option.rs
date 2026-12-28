use super::*;

fn levitate(enabled: bool) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(KOFFING, [SPLASH]).ability(ability::LEVITATE),
        mon(ONIX, [EARTHQUAKE]),
    )
    .abilities(enabled)
    .start()?;
    b.turn(SPLASH, EARTHQUAKE)?;
    Ok(b)
}
fn entry(enabled: bool) -> Result<Battle> {
    Battle::builder(user(), mon(ARBOK, [SPLASH]).ability(ability::INTIMIDATE))
        .abilities(enabled)
        .start()
}

#[test]
fn levitate_blocks_earthquake() -> Result<()> {
    let b = levitate(true)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_with_abilities_off() -> Result<()> {
    let b = levitate(false)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn the_active_record_has_levitate() -> Result<()> {
    let b = levitate(true)?;
    assert_eq!(b.player().ability, ability::LEVITATE);
    Ok(())
}

#[test]
fn the_active_record_has_no_ability_when_off() -> Result<()> {
    let b = levitate(false)?;
    assert_eq!(b.player().ability, ability::NO_ABILITY);
    Ok(())
}

#[test]
fn intimidate_lowers_attack_at_entry() -> Result<()> {
    let b = entry(true)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn an_opponent_cannot_intimidate_with_abilities_off() -> Result<()> {
    let b = entry(false)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn a_reserve_uses_its_ability() -> Result<()> {
    let mut b = Battle::builder(
        [user(), mon(ARBOK, [SPLASH]).ability(ability::INTIMIDATE)],
        foe(),
    )
    .abilities(true)
    .start()?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn the_option_applies_to_reserves() -> Result<()> {
    let mut b = Battle::builder(
        [user(), mon(ARBOK, [SPLASH]).ability(ability::INTIMIDATE)],
        foe(),
    )
    .abilities(false)
    .start()?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
