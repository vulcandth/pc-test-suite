use pc_test_suite::prelude::*;

fn attacker() -> Mon {
    mon(MEW, [EXPLOSION])
}

fn target() -> Mon {
    mon(EEVEE, [SPLASH]).hp(1)
}

fn reserve() -> Mon {
    mon(MAGIKARP, [SPLASH])
}

#[test]
fn a_lone_player_reserve_wins_the_battle() -> Result<()> {
    let mut b = Battle::new([attacker(), reserve()], target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    t.messages.assert_absent("Go! Magikarp!");
    Ok(())
}

#[test]
fn a_lone_opponent_reserve_wins_the_battle() -> Result<()> {
    let mut b = Battle::new(attacker(), [target(), reserve()])?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn a_wild_double_knockout_ends_in_a_loss() -> Result<()> {
    let mut b = Battle::wild(attacker(), target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn a_live_reserve_wins_a_wild_double_knockout() -> Result<()> {
    let mut b = Battle::wild([attacker(), reserve()], target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    t.messages.assert_absent("Use next Pokémon?");
    assert_eq!(t.after.outcome, Outcome::Won);
    Ok(())
}

#[test]
fn both_teams_choose_a_reserve() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), reserve(), mon(JOLTEON, [SPLASH])],
    )?;
    let t = b
        .send_in(Player, 3)
        .send_in(Opponent, 3)
        .turn(EXPLOSION, SPLASH)?;
    assert_eq!(
        (t.after.player.species, t.after.opponent.species),
        (SNORLAX, JOLTEON)
    );
    Ok(())
}

#[test]
fn both_teams_default_to_the_first_live_reserve() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), reserve(), mon(JOLTEON, [SPLASH])],
    )?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!((t.after.player.slot, t.after.opponent.slot), (2, 2));
    Ok(())
}

#[test]
fn the_two_new_members_act_on_the_next_turn() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [DRAGON_RAGE])],
    )?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    t.messages.assert_absent("used Dragon Rage");
    let next = b.turn(SPLASH, DRAGON_RAGE)?;
    next.messages
        .assert_order(&["Jolteon used Dragon Rage", "Snorlax used Splash"]);
    Ok(())
}

#[test]
fn a_double_knockout_skips_the_switch_offer() -> Result<()> {
    let mut b = Battle::builder(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [SPLASH])],
    )
    .style(BattleStyle::Switch)
    .start()?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    t.messages.assert_absent("Will you switch");
    Ok(())
}

#[test]
fn a_single_knockout_gives_the_switch_offer() -> Result<()> {
    let mut b = Battle::builder(
        [mon(MEW, [DRAGON_RAGE]), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [SPLASH])],
    )
    .style(BattleStyle::Switch)
    .start()?;
    let t = b.decline_switch().turn(DRAGON_RAGE, SPLASH)?;
    t.messages.assert_contains("Will you switch");
    Ok(())
}

fn weather(side: Side, level: u8, expected: Weather) -> Result<()> {
    let sun = mon(VULPIX, [SPLASH]).ability(ability::DROUGHT).level(level);
    let rain = mon(POLITOED, [SPLASH]).ability(ability::DRIZZLE);
    let (a, b) = if side == Player {
        (sun, rain)
    } else {
        (rain, sun)
    };
    let mut battle = Battle::new([attacker(), a], [target(), b])?;
    let t = battle.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.weather, expected);
    Ok(())
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn a_slow_player_sets_sun_last() -> Result<()> {
    weather(Player, 40, Weather::Sun)
}

#[test]
fn a_fast_player_sets_sun_first() -> Result<()> {
    weather(Player, 70, Weather::Rain)
}

#[test]
fn a_slow_opponent_sets_sun_last() -> Result<()> {
    weather(Opponent, 40, Weather::Sun)
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn a_fast_opponent_sets_sun_first() -> Result<()> {
    weather(Opponent, 70, Weather::Rain)
}

fn entry(side: Side, ability: Ability, stage: i8) -> Result<()> {
    let gyarados = mon(GYARADOS, [SPLASH]).ability(ability);
    let (a, b, other) = if side == Player {
        (gyarados, reserve(), Opponent)
    } else {
        (reserve(), gyarados, Player)
    };
    let mut battle = Battle::new([attacker(), a], [target(), b])?;
    let t = battle.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.active(other).stage(Attack), stage);
    Ok(())
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn the_player_intimidates_the_new_target() -> Result<()> {
    entry(Player, ability::INTIMIDATE, -1)
}

#[test]
fn the_player_with_moxie_preserves_target_attack() -> Result<()> {
    entry(Player, ability::MOXIE, 0)
}

#[test]
fn the_opponent_intimidates_the_new_target() -> Result<()> {
    entry(Opponent, ability::INTIMIDATE, -1)
}

#[test]
fn the_opponent_with_moxie_preserves_target_attack() -> Result<()> {
    entry(Opponent, ability::MOXIE, 0)
}
