use pc_test_suite::prelude::*;

fn battle(hp: u16) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [SPLASH]).hp(hp),
            mon(MAGIKARP, [SPLASH]),
            mon(SQUIRTLE, [SPLASH]),
        ],
        mon(MEW, [DRAGON_RAGE, SPLASH]),
    )
}

#[test]
fn a_knockout_selects_the_first_reserve_by_default() -> Result<()> {
    let mut b = battle(40)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn one_hp_preserves_the_active_member() -> Result<()> {
    let mut b = battle(41)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn the_replacement_cannot_use_the_leads_move() -> Result<()> {
    let mut b = battle(40)?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent("used Splash");
    Ok(())
}

#[test]
fn a_survivor_can_use_the_selected_move() -> Result<()> {
    let mut b = battle(41)?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_contains("Eevee used Splash");
    Ok(())
}

#[test]
fn a_fainted_slot_is_unavailable() -> Result<()> {
    let mut b = battle(40)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    let e = b.check_action(Player, switch(1)).unwrap_err();
    assert!(e.to_string().contains("has fainted"));
    Ok(())
}

#[test]
fn the_other_reserve_is_available_after_a_knockout() -> Result<()> {
    let mut b = battle(40)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    b.check_action(Player, switch(3))?;
    Ok(())
}

#[test]
fn a_change_to_the_active_slot_is_invalid() -> Result<()> {
    let b = battle(40)?;
    let e = b.check_action(Player, switch(1)).unwrap_err();
    assert!(e.to_string().contains("already active"));
    Ok(())
}

#[test]
fn the_first_reserve_is_available_before_a_knockout() -> Result<()> {
    let b = battle(40)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

fn enemy(slot: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [DRAGON_RAGE]),
        [
            mon(EEVEE, [SPLASH]).hp(40),
            mon(MAGIKARP, [SPLASH]),
            mon(SQUIRTLE, [SPLASH]),
        ],
    )?;
    b.send_in(Opponent, slot).turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.opponent().slot, slot);
    Ok(())
}

#[test]
fn the_opponent_can_select_the_second_slot() -> Result<()> {
    enemy(2)
}

#[test]
fn the_opponent_can_skip_the_second_slot() -> Result<()> {
    enemy(3)
}

fn hazard(first: Move, final_slot: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPIKES, SPLASH, DRAGON_RAGE]),
        [
            mon(EEVEE, [SPLASH]).hp(1),
            mon(MAGIKARP, [SPLASH]).hp(1),
            mon(SQUIRTLE, [SPLASH]),
        ],
    )?;
    b.turn(first, SPLASH)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.opponent().slot, final_slot);
    Ok(())
}

#[test]
fn a_knockout_from_spikes_requires_another_replacement() -> Result<()> {
    hazard(SPIKES, 3)
}

#[test]
fn the_replacement_keeps_one_hp_without_spikes() -> Result<()> {
    hazard(SPLASH, 2)
}
