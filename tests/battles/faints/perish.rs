use pc_test_suite::prelude::*;

fn singer() -> Mon {
    mon(LAPRAS, [PERISH_SONG, SPLASH, BATON_PASS])
}

fn listener(ability: Ability) -> Mon {
    mon(ELECTRODE, [SPLASH]).ability(ability)
}

fn one_left(format: BattleFormat, ability: Ability) -> Result<Battle> {
    let mut b = Battle::builder(singer(), listener(ability))
        .format(format)
        .start()?;
    b.turn(PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    Ok(b)
}

#[test]
fn both_members_survive_the_count_of_one() -> Result<()> {
    let b = one_left(BattleFormat::Standard, ability::STATIC)?;
    assert_eq!((b.player().perish_count, b.opponent().perish_count), (1, 1));
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn both_members_faint_at_zero() -> Result<()> {
    let mut b = one_left(BattleFormat::Standard, ability::STATIC)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert!(t.after.player.fainted() && t.after.opponent.fainted());
    t.messages.assert_order(&[
        "Electrode's Perish count is 0!",
        "Lapras's Perish count is 0!",
        "Electrode fainted!",
        "Lapras fainted!",
    ]);
    Ok(())
}

#[test]
fn a_standard_double_knockout_is_a_loss() -> Result<()> {
    let mut b = one_left(BattleFormat::Standard, ability::STATIC)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn the_tower_rewards_the_slower_singer() -> Result<()> {
    let mut b = one_left(BattleFormat::Tower, ability::STATIC)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.after.outcome, Outcome::Won);
    Ok(())
}

#[test]
fn soundproof_keeps_the_faster_opponent_alive() -> Result<()> {
    let mut b = one_left(BattleFormat::Tower, ability::SOUNDPROOF)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}

#[test]
fn repetition_cannot_reset_the_count() -> Result<()> {
    let mut b = Battle::new(singer(), listener(ability::STATIC))?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(PERISH_SONG, SPLASH)?;
    assert_eq!(t.after.player.perish_count, 2);
    assert_eq!(t.after.opponent.perish_count, 2);
    Ok(())
}

#[test]
fn a_later_song_affects_only_the_new_member() -> Result<()> {
    let mut b = Battle::new(singer(), [listener(ability::STATIC), mon(MEW, [SPLASH])])?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(PERISH_SONG, switch(2))?;
    assert_eq!(t.after.player.perish_count, 2);
    assert_eq!(t.after.opponent.perish_count, 3);
    Ok(())
}

#[test]
fn a_switch_on_the_last_turn_saves_the_singer() -> Result<()> {
    let mut b = Battle::new([singer(), mon(MEW, [SPLASH])], listener(ability::STATIC))?;
    b.turn(PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(switch(2), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert!(!b.party(Player, 1)?.fainted());
    Ok(())
}

fn transfer(choice: Action, ability: Ability, expected: u8) -> Result<()> {
    let mut b = Battle::new([singer(), listener(ability)], mon(MEW, [SPLASH]))?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(choice, SPLASH)?;
    assert_eq!(t.after.player.slot, 2);
    assert_eq!(t.after.player.perish_count, expected);
    Ok(())
}

#[test]
fn baton_pass_transfers_the_count() -> Result<()> {
    transfer(BATON_PASS.into(), ability::STATIC, 2)
}

#[test]
fn a_regular_switch_removes_the_count() -> Result<()> {
    transfer(switch(2), ability::STATIC, 0)
}

#[test]
fn baton_pass_transfers_the_count_to_soundproof() -> Result<()> {
    transfer(BATON_PASS.into(), ability::SOUNDPROOF, 2)
}

#[test]
fn a_regular_switch_to_soundproof_removes_the_count() -> Result<()> {
    transfer(switch(2), ability::SOUNDPROOF, 0)
}
