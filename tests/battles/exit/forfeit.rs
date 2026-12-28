use super::*;

fn trainer() -> Result<Battle> {
    Battle::new(lead(), mon(SNORLAX, [DRAGON_RAGE]))
}

#[test]
fn yes_gives_the_opponent_the_win() -> Result<()> {
    let mut b = trainer()?;
    b.turn(Forfeit, DRAGON_RAGE)?;
    assert_eq!(b.state().outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn no_allows_a_choice_in_the_same_turn() -> Result<()> {
    let mut b = trainer()?;
    let t = b.decline_forfeit().turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.turns, 1);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn the_prompt_asks_for_confirmation() -> Result<()> {
    let mut b = trainer()?;
    b.turn(Forfeit, DRAGON_RAGE)?
        .messages
        .assert_has("Are you sure you want to forfeit?");
    Ok(())
}

#[test]
fn a_normal_attack_has_no_prompt() -> Result<()> {
    let mut b = trainer()?;
    b.turn(SPLASH, DRAGON_RAGE)?
        .messages
        .assert_absent("Are you sure you want to forfeit?");
    Ok(())
}

#[test]
fn yes_skips_the_enemy_attack() -> Result<()> {
    let mut b = trainer()?;
    let t = b.turn(Forfeit, DRAGON_RAGE)?;
    assert_eq!(t.after.player.hp, t.before.player.hp);
    Ok(())
}

#[test]
fn no_permits_the_enemy_attack() -> Result<()> {
    let mut b = trainer()?;
    let t = b.decline_forfeit().turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn the_player_receives_no_prize() -> Result<()> {
    let mut b = trainer()?;
    let money = b.money()?;
    b.turn(Forfeit, DRAGON_RAGE)?;
    b.finish()?;
    assert_eq!(b.money()?, money);
    Ok(())
}

#[test]
fn a_wild_encounter_uses_run() -> Result<()> {
    let b = wild(lead())?;
    assert!(b.check_action(Player, Forfeit).is_err());
    Ok(())
}

#[test]
fn only_the_player_can_forfeit() -> Result<()> {
    let b = trainer()?;
    assert!(b.check_action(Opponent, Forfeit).is_err());
    Ok(())
}
