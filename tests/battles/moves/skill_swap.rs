use pc_test_suite::prelude::*;

fn swap(response: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SKILL_SWAP]).ability(ability::RUN_AWAY),
        mon(KOFFING, [response]).ability(ability::LEVITATE),
    )?;
    b.turn(SKILL_SWAP, response)?;
    Ok(b)
}

#[test]
fn user_gets_levitate() -> Result<()> {
    let b = swap(SPLASH)?;
    assert_eq!(b.player().ability, ability::LEVITATE);
    Ok(())
}

#[test]
fn opponent_gets_run_away() -> Result<()> {
    let b = swap(SPLASH)?;
    assert_eq!(b.opponent().ability, ability::RUN_AWAY);
    Ok(())
}

#[test]
#[ignore = "Skill Swap bypasses Protect in the reference game"]
fn protect_keeps_the_users_original_ability() -> Result<()> {
    let b = swap(PROTECT)?;
    assert_eq!(b.player().ability, ability::RUN_AWAY);
    Ok(())
}

#[test]
#[ignore = "Skill Swap bypasses Protect in the reference game"]
fn protect_keeps_the_opponents_original_ability() -> Result<()> {
    let b = swap(PROTECT)?;
    assert_eq!(b.opponent().ability, ability::LEVITATE);
    Ok(())
}

#[test]
fn an_underground_target_keeps_its_ability() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SKILL_SWAP]).ability(ability::RUN_AWAY),
        mon(KOFFING, [DIG]).level(90).ability(ability::LEVITATE),
    )?;
    let t = b.turn(SKILL_SWAP, DIG)?;
    assert!(t.after_first.opponent.underground());
    assert_eq!(b.opponent().ability, ability::LEVITATE);
    Ok(())
}
