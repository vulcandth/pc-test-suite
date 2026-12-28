use super::*;

fn mark(side: Side, move_used: Move, change: Move, present: bool) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, BATON_PASS]).female(true);
    let team = [user.clone(), user];
    let mut b = battle(side, team, mon(SNORLAX, [move_used, SPLASH]))?;
    let active = |m: &Active| {
        if move_used == ATTRACT {
            m.attracted()
        } else {
            m.identified()
        }
    };
    let t = play(&mut b, side, SPLASH, move_used)?;
    assert!(active(t.after.active(side)));
    if move_used == ATTRACT {
        b.rolls([255]);
    }
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(
        t.after.active(side).slot,
        if change == BATON_PASS { 2 } else { 1 }
    );
    assert_eq!(active(t.after.active(side)), present);
    Ok(())
}

fn small(side: Side, change: Move, reduced: bool) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [MINIMIZE, SPLASH, BATON_PASS]),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, MINIMIZE, SPLASH)?;
    assert!(t.after.active(side).minimized());
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).stage(Evasion), 2);
    assert_eq!(t.after.active(side).minimized(), reduced);
    Ok(())
}

fn flash(side: Side, change: Move, active: bool) -> Result<()> {
    let user = mon(FLAREON, [SPLASH, BATON_PASS]).ability(ability::FLASH_FIRE);
    let mut b = battle(side, [user.clone(), user], mon(CHARMANDER, [EMBER, SPLASH]))?;
    let t = play(&mut b, side, SPLASH, EMBER)?;
    assert!(t.after.active(side).flash_fire_active());
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).flash_fire_active(), active);
    Ok(())
}

fn speed(side: Side, change: Move, doubled: bool) -> Result<()> {
    let user = mon(HITMONLEE, [SPLASH, BATON_PASS]).ability(ability::UNBURDEN);
    let team = [user.clone().hp(20).item(item::ORAN_BERRY), user];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert!(t.after.active(side).unburdened());
    let t = play(&mut b, side, change, SPLASH)?;
    let member = t.after.active(side);
    assert_eq!(member.unburdened(), doubled);
    assert_eq!(
        b.effective_speed(side)?,
        member.speed * if doubled { 2 } else { 1 }
    );
    Ok(())
}

fn ability_change(side: Side, change: Move, expected: Ability) -> Result<()> {
    let user = mon(EEVEE, [SKILL_SWAP, SPLASH, BATON_PASS]).ability(ability::RUN_AWAY);
    let target = mon(KOFFING, [SPLASH]).ability(ability::LEVITATE);
    let mut b = battle(side, [user.clone(), user], target)?;
    let t = play(&mut b, side, SKILL_SWAP, SPLASH)?;
    assert_eq!(t.after.active(side).ability, ability::LEVITATE);
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).ability, expected);
    Ok(())
}

fn copy(side: Side, change: Move, expected: bool) -> Result<()> {
    let user = mon(DITTO, [TRANSFORM]).ability(ability::LIMBER);
    let target = mon(JOLTEON, [SPLASH, BATON_PASS]);
    let mut b = battle(side, [user, mon(MAGIKARP, [SPLASH])], target)?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert!(t.after.active(side).transformed());
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).transformed(), expected);
    let second = if expected { BATON_PASS } else { NO_MOVE };
    assert_eq!(t.after.active(side).moves[1], second);
    Ok(())
}

#[test]
fn player_baton_pass_drops_foresight() -> Result<()> {
    mark(Player, FORESIGHT, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_foresight() -> Result<()> {
    mark(Player, FORESIGHT, SPLASH, true)
}

#[test]
fn player_baton_pass_drops_attraction() -> Result<()> {
    mark(Player, ATTRACT, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_attraction() -> Result<()> {
    mark(Player, ATTRACT, SPLASH, true)
}

#[test]
fn player_baton_pass_keeps_evasion_without_minimize() -> Result<()> {
    small(Player, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_evasion_and_minimize() -> Result<()> {
    small(Player, SPLASH, true)
}

#[test]
fn player_baton_pass_drops_the_flash_fire_boost() -> Result<()> {
    flash(Player, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_the_flash_fire_boost() -> Result<()> {
    flash(Player, SPLASH, true)
}

#[test]
fn player_baton_pass_drops_the_unburden_boost() -> Result<()> {
    speed(Player, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_the_unburden_boost() -> Result<()> {
    speed(Player, SPLASH, true)
}

#[test]
fn player_baton_pass_drops_the_exchanged_ability() -> Result<()> {
    ability_change(Player, BATON_PASS, ability::RUN_AWAY)
}

#[test]
fn player_splash_keeps_the_exchanged_ability() -> Result<()> {
    ability_change(Player, SPLASH, ability::LEVITATE)
}

#[test]
fn player_baton_pass_drops_the_transformation() -> Result<()> {
    copy(Player, BATON_PASS, false)
}

#[test]
fn player_splash_keeps_the_transformation() -> Result<()> {
    copy(Player, SPLASH, true)
}

#[test]
fn opponent_baton_pass_drops_foresight() -> Result<()> {
    mark(Opponent, FORESIGHT, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_foresight() -> Result<()> {
    mark(Opponent, FORESIGHT, SPLASH, true)
}

#[test]
fn opponent_baton_pass_drops_attraction() -> Result<()> {
    mark(Opponent, ATTRACT, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_attraction() -> Result<()> {
    mark(Opponent, ATTRACT, SPLASH, true)
}

#[test]
fn opponent_baton_pass_keeps_evasion_without_minimize() -> Result<()> {
    small(Opponent, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_evasion_and_minimize() -> Result<()> {
    small(Opponent, SPLASH, true)
}

#[test]
fn opponent_baton_pass_drops_the_flash_fire_boost() -> Result<()> {
    flash(Opponent, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_the_flash_fire_boost() -> Result<()> {
    flash(Opponent, SPLASH, true)
}

#[test]
fn opponent_baton_pass_drops_the_unburden_boost() -> Result<()> {
    speed(Opponent, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_the_unburden_boost() -> Result<()> {
    speed(Opponent, SPLASH, true)
}

#[test]
fn opponent_baton_pass_drops_the_exchanged_ability() -> Result<()> {
    ability_change(Opponent, BATON_PASS, ability::RUN_AWAY)
}

#[test]
fn opponent_splash_keeps_the_exchanged_ability() -> Result<()> {
    ability_change(Opponent, SPLASH, ability::LEVITATE)
}

#[test]
fn opponent_baton_pass_drops_the_transformation() -> Result<()> {
    copy(Opponent, BATON_PASS, false)
}

#[test]
fn opponent_splash_keeps_the_transformation() -> Result<()> {
    copy(Opponent, SPLASH, true)
}
