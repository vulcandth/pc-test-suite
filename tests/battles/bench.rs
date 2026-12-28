//! A fainted reserve has a party slot and cannot enter the battle.
use pc_test_suite::prelude::*;

fn bench(hp: u16) -> Result<Battle> {
    Battle::builder(
        [
            mon(MEW, [SPLASH]).hp(1),
            mon(EEVEE, [TACKLE]).hp(hp),
            mon(SQUIRTLE, [SPLASH]),
        ],
        mon(SNORLAX, [QUICK_ATTACK, SPLASH]),
    )
    .bag([(item::REVIVE, 1)])
    .start()
}

#[test]
fn a_fainted_reserve_keeps_its_slot() -> Result<()> {
    let b = bench(0)?;
    assert!(b.party(Player, 2)?.fainted());
    Ok(())
}

#[test]
fn one_hp_is_enough_to_battle() -> Result<()> {
    let b = bench(1)?;
    assert!(!b.party(Player, 2)?.fainted());
    Ok(())
}

#[test]
fn a_fainted_reserve_cannot_switch_in() -> Result<()> {
    let b = bench(0)?;
    assert!(b.check_action(Player, switch(2)).is_err());
    Ok(())
}

#[test]
fn a_reserve_with_one_hp_can_switch_in() -> Result<()> {
    let b = bench(1)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

#[test]
fn a_replacement_skips_the_fainted_reserve() -> Result<()> {
    let mut b = bench(0)?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().slot, 3);
    Ok(())
}

#[test]
fn a_replacement_can_have_one_hp() -> Result<()> {
    let mut b = bench(1)?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn revive_makes_the_second_slot_available() -> Result<()> {
    let mut b = bench(0)?;
    b.turn(use_item(item::REVIVE).on(2), SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().species, EEVEE);
    Ok(())
}

#[test]
fn revive_leaves_a_conscious_reserve_alone() -> Result<()> {
    let mut b = bench(1)?;
    b.expect_refusal(use_item(item::REVIVE).on(2))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.hp, 1);
    Ok(())
}

#[test]
fn a_fainted_opponent_does_not_prevent_victory() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [QUICK_ATTACK]),
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH]).hp(0)],
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

#[test]
fn a_live_opponent_prevents_victory() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [QUICK_ATTACK]),
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH]).hp(1)],
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_fainted_holder_gets_no_experience() -> Result<()> {
    let mut b = crate::support::items::training(
        mon(MEW, [QUICK_ATTACK]),
        mon(EEVEE, [SPLASH]).hp(0).item(item::EXP_SHARE),
    )?;
    let start = b.experience(Player, 2)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 2)?, start);
    Ok(())
}

#[test]
fn a_live_holder_gets_experience() -> Result<()> {
    let mut b = crate::support::items::training(
        mon(MEW, [QUICK_ATTACK]),
        mon(EEVEE, [SPLASH]).hp(1).item(item::EXP_SHARE),
    )?;
    let start = b.experience(Player, 2)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert!(b.experience(Player, 2)? > start);
    Ok(())
}
