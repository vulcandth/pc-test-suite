use super::*;
use ability::{SCREEN_CLEANER, VITAL_SPIRIT};

fn entry(side: Side, screen: Move, own: bool, ability: Ability, count: u8) -> Result<()> {
    let reserve = mon(MR__MIME, [SPLASH])
        .form(form::GALARIAN)
        .ability(ability);
    let team = [mon(MEW, [screen, SPLASH]), reserve];
    let mut b = battle(side, team, mon(SNORLAX, [screen, SPLASH]))?;
    play(&mut b, side, screen, screen)?;
    let t = play(&mut b, side, switch(2), SPLASH)?;
    let checked = if own { side } else { side.other() };
    assert_eq!(turns(t.before.active(checked), screen), 4);
    assert_eq!(turns(t.after.active(checked), screen), count);
    Ok(())
}

fn reset(side: Side, screen: Move, movement: Move, stage: i8) -> Result<()> {
    let holder = mon(MEW, [screen, SPLASH]);
    let mut b = builder(side, holder, mon(SNORLAX, [SPLASH, HAZE]))
        .stage(side, Attack, 2)
        .start()?;
    play(&mut b, side, screen, SPLASH)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.after.active(side).stage(Attack), stage);
    assert_eq!(turns(t.after.active(side), screen), 3);
    Ok(())
}

fn expiry(side: Side, screen: Move, last: u8, remaining: u8) -> Result<()> {
    let text = match screen {
        LIGHT_SCREEN => "Light Screen fell!",
        REFLECT => "Reflect faded!",
        SAFEGUARD => "Safeguard faded!",
        _ => unreachable!(),
    };
    let mut b = battle(side, mon(MEW, [screen, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, screen, SPLASH)?;
    for _ in 2..last {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(turns(t.after.active(side), screen), remaining);
    assert_eq!(t.messages.contains(text), remaining == 0);
    Ok(())
}

#[test]
fn player_screen_cleaner_removes_its_own_reflect() -> Result<()> {
    entry(Player, REFLECT, true, SCREEN_CLEANER, 0)
}

#[test]
fn player_vital_spirit_keeps_its_own_reflect() -> Result<()> {
    entry(Player, REFLECT, true, VITAL_SPIRIT, 3)
}

#[test]
fn player_screen_cleaner_removes_the_other_teams_reflect() -> Result<()> {
    entry(Player, REFLECT, false, SCREEN_CLEANER, 0)
}

#[test]
fn player_vital_spirit_keeps_the_other_teams_reflect() -> Result<()> {
    entry(Player, REFLECT, false, VITAL_SPIRIT, 3)
}

#[test]
fn player_haze_keeps_reflect() -> Result<()> {
    reset(Player, REFLECT, HAZE, 0)
}

#[test]
fn player_splash_keeps_reflect_and_the_attack_boost() -> Result<()> {
    reset(Player, REFLECT, SPLASH, 2)
}

#[test]
fn player_one_turn_remains_before_reflect_expires() -> Result<()> {
    expiry(Player, REFLECT, 4, 1)
}

#[test]
fn player_reflect_expires_with_a_message() -> Result<()> {
    expiry(Player, REFLECT, 5, 0)
}

#[test]
fn player_screen_cleaner_removes_its_own_light_screen() -> Result<()> {
    entry(Player, LIGHT_SCREEN, true, SCREEN_CLEANER, 0)
}

#[test]
fn player_vital_spirit_keeps_its_own_light_screen() -> Result<()> {
    entry(Player, LIGHT_SCREEN, true, VITAL_SPIRIT, 3)
}

#[test]
fn player_screen_cleaner_removes_the_other_teams_light_screen() -> Result<()> {
    entry(Player, LIGHT_SCREEN, false, SCREEN_CLEANER, 0)
}

#[test]
fn player_vital_spirit_keeps_the_other_teams_light_screen() -> Result<()> {
    entry(Player, LIGHT_SCREEN, false, VITAL_SPIRIT, 3)
}

#[test]
fn player_haze_keeps_light_screen() -> Result<()> {
    reset(Player, LIGHT_SCREEN, HAZE, 0)
}

#[test]
fn player_splash_keeps_light_screen_and_the_attack_boost() -> Result<()> {
    reset(Player, LIGHT_SCREEN, SPLASH, 2)
}

#[test]
fn player_one_turn_remains_before_light_screen_expires() -> Result<()> {
    expiry(Player, LIGHT_SCREEN, 4, 1)
}

#[test]
fn player_light_screen_expires_with_a_message() -> Result<()> {
    expiry(Player, LIGHT_SCREEN, 5, 0)
}

#[test]
fn player_screen_cleaner_keeps_its_own_safeguard() -> Result<()> {
    entry(Player, SAFEGUARD, true, SCREEN_CLEANER, 3)
}

#[test]
fn player_vital_spirit_keeps_its_own_safeguard() -> Result<()> {
    entry(Player, SAFEGUARD, true, VITAL_SPIRIT, 3)
}

#[test]
fn player_screen_cleaner_keeps_the_other_teams_safeguard() -> Result<()> {
    entry(Player, SAFEGUARD, false, SCREEN_CLEANER, 3)
}

#[test]
fn player_vital_spirit_keeps_the_other_teams_safeguard() -> Result<()> {
    entry(Player, SAFEGUARD, false, VITAL_SPIRIT, 3)
}

#[test]
fn player_haze_keeps_safeguard() -> Result<()> {
    reset(Player, SAFEGUARD, HAZE, 0)
}

#[test]
fn player_splash_keeps_safeguard_and_the_attack_boost() -> Result<()> {
    reset(Player, SAFEGUARD, SPLASH, 2)
}

#[test]
fn player_one_turn_remains_before_safeguard_expires() -> Result<()> {
    expiry(Player, SAFEGUARD, 4, 1)
}

#[test]
fn player_safeguard_expires_with_a_message() -> Result<()> {
    expiry(Player, SAFEGUARD, 5, 0)
}

#[test]
fn opponent_screen_cleaner_removes_its_own_reflect() -> Result<()> {
    entry(Opponent, REFLECT, true, SCREEN_CLEANER, 0)
}

#[test]
fn opponent_vital_spirit_keeps_its_own_reflect() -> Result<()> {
    entry(Opponent, REFLECT, true, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_screen_cleaner_removes_the_other_teams_reflect() -> Result<()> {
    entry(Opponent, REFLECT, false, SCREEN_CLEANER, 0)
}

#[test]
fn opponent_vital_spirit_keeps_the_other_teams_reflect() -> Result<()> {
    entry(Opponent, REFLECT, false, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_haze_keeps_reflect() -> Result<()> {
    reset(Opponent, REFLECT, HAZE, 0)
}

#[test]
fn opponent_splash_keeps_reflect_and_the_attack_boost() -> Result<()> {
    reset(Opponent, REFLECT, SPLASH, 2)
}

#[test]
fn opponent_one_turn_remains_before_reflect_expires() -> Result<()> {
    expiry(Opponent, REFLECT, 4, 1)
}

#[test]
fn opponent_reflect_expires_with_a_message() -> Result<()> {
    expiry(Opponent, REFLECT, 5, 0)
}

#[test]
fn opponent_screen_cleaner_removes_its_own_light_screen() -> Result<()> {
    entry(Opponent, LIGHT_SCREEN, true, SCREEN_CLEANER, 0)
}

#[test]
fn opponent_vital_spirit_keeps_its_own_light_screen() -> Result<()> {
    entry(Opponent, LIGHT_SCREEN, true, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_screen_cleaner_removes_the_other_teams_light_screen() -> Result<()> {
    entry(Opponent, LIGHT_SCREEN, false, SCREEN_CLEANER, 0)
}

#[test]
fn opponent_vital_spirit_keeps_the_other_teams_light_screen() -> Result<()> {
    entry(Opponent, LIGHT_SCREEN, false, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_haze_keeps_light_screen() -> Result<()> {
    reset(Opponent, LIGHT_SCREEN, HAZE, 0)
}

#[test]
fn opponent_splash_keeps_light_screen_and_the_attack_boost() -> Result<()> {
    reset(Opponent, LIGHT_SCREEN, SPLASH, 2)
}

#[test]
fn opponent_one_turn_remains_before_light_screen_expires() -> Result<()> {
    expiry(Opponent, LIGHT_SCREEN, 4, 1)
}

#[test]
fn opponent_light_screen_expires_with_a_message() -> Result<()> {
    expiry(Opponent, LIGHT_SCREEN, 5, 0)
}

#[test]
fn opponent_screen_cleaner_keeps_its_own_safeguard() -> Result<()> {
    entry(Opponent, SAFEGUARD, true, SCREEN_CLEANER, 3)
}

#[test]
fn opponent_vital_spirit_keeps_its_own_safeguard() -> Result<()> {
    entry(Opponent, SAFEGUARD, true, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_screen_cleaner_keeps_the_other_teams_safeguard() -> Result<()> {
    entry(Opponent, SAFEGUARD, false, SCREEN_CLEANER, 3)
}

#[test]
fn opponent_vital_spirit_keeps_the_other_teams_safeguard() -> Result<()> {
    entry(Opponent, SAFEGUARD, false, VITAL_SPIRIT, 3)
}

#[test]
fn opponent_haze_keeps_safeguard() -> Result<()> {
    reset(Opponent, SAFEGUARD, HAZE, 0)
}

#[test]
fn opponent_splash_keeps_safeguard_and_the_attack_boost() -> Result<()> {
    reset(Opponent, SAFEGUARD, SPLASH, 2)
}

#[test]
fn opponent_one_turn_remains_before_safeguard_expires() -> Result<()> {
    expiry(Opponent, SAFEGUARD, 4, 1)
}

#[test]
fn opponent_safeguard_expires_with_a_message() -> Result<()> {
    expiry(Opponent, SAFEGUARD, 5, 0)
}
