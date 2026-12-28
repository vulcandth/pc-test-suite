use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn no_change_to_the_catch_rate() -> Result<()> {
    rate(wild(), item::HEAL_BALL, 15)
}

#[test]
fn restores_hp_on_capture() -> Result<()> {
    let b = caught(item::HEAL_BALL, mon(EEVEE, [SPLASH]).hp(1))?;
    let member = b.party(Player, 2)?;
    assert_eq!(member.hp, member.max_hp);
    Ok(())
}

#[test]
fn a_poke_ball_preserves_missing_hp() -> Result<()> {
    let b = caught(item::POKE_BALL, mon(EEVEE, [SPLASH]).hp(1))?;
    assert_eq!(b.party(Player, 2)?.hp, 1);
    Ok(())
}

#[test]
fn cures_burn_on_capture() -> Result<()> {
    let b = caught(item::HEAL_BALL, mon(EEVEE, [SPLASH]).status(Status::Burn))?;
    assert_eq!(b.party(Player, 2)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn a_poke_ball_leaves_burn_in_place() -> Result<()> {
    let b = caught(item::POKE_BALL, mon(EEVEE, [SPLASH]).status(Status::Burn))?;
    assert_eq!(b.party(Player, 2)?.status, Status::Burn);
    Ok(())
}

#[test]
fn restores_pp_on_capture() -> Result<()> {
    let b = caught(item::HEAL_BALL, mon(EEVEE, [SPLASH]).pp(SPLASH, 2))?;
    assert_eq!(b.party(Player, 2)?.pp(SPLASH), 40);
    Ok(())
}

#[test]
fn a_poke_ball_preserves_missing_pp() -> Result<()> {
    let b = caught(item::POKE_BALL, mon(EEVEE, [SPLASH]).pp(SPLASH, 2))?;
    assert_eq!(b.party(Player, 2)?.pp(SPLASH), 2);
    Ok(())
}
