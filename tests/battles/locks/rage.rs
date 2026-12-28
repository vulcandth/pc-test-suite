use super::*;

fn strikes(side: Side, action: Move, movement: Move, hits: usize, boost: i8) -> Result<()> {
    let user = mon(RAICHU, [RAGE, SPLASH]).ability(ability::NO_GUARD);
    let foe = mon(AIPOM, [movement]).level(20).ability(ability::PICKUP);
    let mut b = battle(side, user, foe)?;
    if movement == FURY_STRIKES {
        b.roll_in(6, 3);
    }
    let t = play(&mut b, side, action, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits_by(side.other()).count(), hits);
    assert_eq!(t.after_first.active(side).raging(), action == RAGE);
    assert_eq!(t.after.active(side).stage(Attack), boost);
    let messages = t
        .messages
        .as_slice()
        .iter()
        .filter(|line| line.contains("rage is building!"))
        .count();
    assert_eq!(messages, boost as usize);
    Ok(())
}

#[test]
fn player_rage_raises_attack_on_each_double_kick_hit() -> Result<()> {
    strikes(Player, RAGE, DOUBLE_KICK, 2, 2)
}

#[test]
fn player_double_kick_gives_no_boost_without_rage() -> Result<()> {
    strikes(Player, SPLASH, DOUBLE_KICK, 2, 0)
}

#[test]
fn player_rage_raises_attack_on_each_bonemerang_hit() -> Result<()> {
    strikes(Player, RAGE, BONEMERANG, 2, 2)
}

#[test]
fn player_bonemerang_gives_no_boost_without_rage() -> Result<()> {
    strikes(Player, SPLASH, BONEMERANG, 2, 0)
}

#[test]
fn player_rage_raises_attack_on_each_fury_strikes_hit() -> Result<()> {
    strikes(Player, RAGE, FURY_STRIKES, 5, 5)
}

#[test]
fn player_fury_strikes_gives_no_boost_without_rage() -> Result<()> {
    strikes(Player, SPLASH, FURY_STRIKES, 5, 0)
}

#[test]
fn opponent_rage_raises_attack_on_each_double_kick_hit() -> Result<()> {
    strikes(Opponent, RAGE, DOUBLE_KICK, 2, 2)
}

#[test]
fn opponent_double_kick_gives_no_boost_without_rage() -> Result<()> {
    strikes(Opponent, SPLASH, DOUBLE_KICK, 2, 0)
}

#[test]
fn opponent_rage_raises_attack_on_each_bonemerang_hit() -> Result<()> {
    strikes(Opponent, RAGE, BONEMERANG, 2, 2)
}

#[test]
fn opponent_bonemerang_gives_no_boost_without_rage() -> Result<()> {
    strikes(Opponent, SPLASH, BONEMERANG, 2, 0)
}

#[test]
fn opponent_rage_raises_attack_on_each_fury_strikes_hit() -> Result<()> {
    strikes(Opponent, RAGE, FURY_STRIKES, 5, 5)
}

#[test]
fn opponent_fury_strikes_gives_no_boost_without_rage() -> Result<()> {
    strikes(Opponent, SPLASH, FURY_STRIKES, 5, 0)
}

fn order(side: Side, first: Move, next: Move, attack: Move, boost: i8) -> Result<()> {
    let user = mon(MEW, [RAGE, SPLASH]);
    let target = mon(EEVEE, [QUICK_ATTACK, TACKLE, SPLASH]);
    let mut b = battle(side, user, target)?;
    let start = play(&mut b, side, first, SPLASH)?;
    assert_eq!(start.after.active(side).raging(), first == RAGE);
    let t = play(&mut b, side, next, attack)?;
    assert_eq!(
        t.first,
        if attack == QUICK_ATTACK {
            side.other()
        } else {
            side
        }
    );
    assert_eq!(t.after.active(side).stage(Attack), boost);
    assert_eq!(t.after.active(side).raging(), next == RAGE);
    Ok(())
}

#[test]
#[ignore = "The game clears Rage before Quick Attack hits. See docs/regressions.md."]
fn player_quick_attack_reaches_rage_before_splash() -> Result<()> {
    order(Player, RAGE, SPLASH, QUICK_ATTACK, 1)
}

#[test]
fn player_tackle_after_splash_gets_no_rage_boost() -> Result<()> {
    order(Player, RAGE, SPLASH, TACKLE, 0)
}

#[test]
fn player_quick_attack_before_the_first_rage_gives_no_boost() -> Result<()> {
    order(Player, SPLASH, RAGE, QUICK_ATTACK, 0)
}

#[test]
fn player_quick_attack_before_a_second_rage_raises_attack_once() -> Result<()> {
    order(Player, RAGE, RAGE, QUICK_ATTACK, 1)
}

#[test]
fn player_tackle_after_the_first_rage_raises_attack_once() -> Result<()> {
    order(Player, SPLASH, RAGE, TACKLE, 1)
}

#[test]
#[ignore = "The game clears Rage before Quick Attack hits. See docs/regressions.md."]
fn opponent_quick_attack_reaches_rage_before_splash() -> Result<()> {
    order(Opponent, RAGE, SPLASH, QUICK_ATTACK, 1)
}

#[test]
fn opponent_tackle_after_splash_gets_no_rage_boost() -> Result<()> {
    order(Opponent, RAGE, SPLASH, TACKLE, 0)
}

#[test]
fn opponent_quick_attack_before_the_first_rage_gives_no_boost() -> Result<()> {
    order(Opponent, SPLASH, RAGE, QUICK_ATTACK, 0)
}

#[test]
fn opponent_quick_attack_before_a_second_rage_raises_attack_once() -> Result<()> {
    order(Opponent, RAGE, RAGE, QUICK_ATTACK, 1)
}

#[test]
fn opponent_tackle_after_the_first_rage_raises_attack_once() -> Result<()> {
    order(Opponent, SPLASH, RAGE, TACKLE, 1)
}
