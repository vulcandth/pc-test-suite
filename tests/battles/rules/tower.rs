use BattleFormat::{Standard, Tower};
use pc_test_suite::prelude::*;

fn foe() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}
fn lead() -> Mon {
    mon(MEW, [QUICK_ATTACK, SPLASH])
}

fn victory(format: BattleFormat) -> Result<(Battle, u32)> {
    let mut b = Battle::builder(lead(), foe())
        .experience(Experience::Fixed)
        .format(format)
        .start()?;
    let start = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    let gain = b.experience(Player, 1)? - start;
    Ok((b, gain))
}
fn reward(format: BattleFormat) -> Result<Battle> {
    let (mut b, _) = victory(format)?;
    b.finish()?;
    Ok(b)
}

#[test]
fn a_knockout_gives_no_experience() -> Result<()> {
    let (_b, gain) = victory(Tower)?;
    assert_eq!(gain, 0);
    Ok(())
}

#[test]
fn a_standard_knockout_gives_experience() -> Result<()> {
    let (_b, gain) = victory(Standard)?;
    assert_eq!(gain, 21);
    Ok(())
}

#[test]
fn a_knockout_gives_no_effort_values() -> Result<()> {
    let (b, _) = victory(Tower)?;
    assert_eq!(b.evs(Player, 1)?, [0; 6]);
    Ok(())
}

#[test]
fn a_standard_knockout_gives_a_speed_point() -> Result<()> {
    let (b, _) = victory(Standard)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn a_tower_win_gives_no_trainer_prize() -> Result<()> {
    let b = reward(Tower)?;
    assert_eq!(b.money()?, 0);
    Ok(())
}

#[test]
fn a_standard_win_gives_a_trainer_prize() -> Result<()> {
    let b = reward(Standard)?;
    assert!(b.money()? > 0);
    Ok(())
}

fn potion(format: BattleFormat) -> Result<Battle> {
    let mut b = Battle::builder(lead().hp(10), foe())
        .format(format)
        .bag([(item::POTION, 1)])
        .start()?;
    if format == Tower {
        b.expect_refusal(use_item(item::POTION))
            .turn(SPLASH, SPLASH)?;
    } else {
        b.turn(use_item(item::POTION), SPLASH)?;
    }
    Ok(b)
}
#[test]
fn the_bag_stays_closed() -> Result<()> {
    let b = potion(Tower)?;
    assert_eq!(b.quantity(item::POTION)?, 1);
    Ok(())
}

#[test]
fn a_standard_battle_spends_the_potion() -> Result<()> {
    let b = potion(Standard)?;
    assert_eq!(b.quantity(item::POTION)?, 0);
    Ok(())
}

#[test]
fn a_refusal_keeps_the_same_hp() -> Result<()> {
    let b = potion(Tower)?;
    assert_eq!(b.player().hp, 10);
    Ok(())
}

#[test]
fn a_standard_battle_allows_healing() -> Result<()> {
    let b = potion(Standard)?;
    assert_eq!(b.player().hp, 30);
    Ok(())
}

#[test]
fn a_refusal_explains_the_item_rule() -> Result<()> {
    let b = potion(Tower)?;
    b.messages().assert_contains("Items can't be used here.");
    Ok(())
}

#[test]
fn no_refusal_for_a_standard_potion() -> Result<()> {
    let b = potion(Standard)?;
    b.messages().assert_absent("Items can't be used here.");
    Ok(())
}

#[test]
fn a_refusal_allows_a_move_on_the_same_turn() -> Result<()> {
    let b = potion(Tower)?;
    assert_eq!(b.player().pp(SPLASH), 39);
    Ok(())
}

#[test]
fn an_accepted_item_uses_the_turn() -> Result<()> {
    let b = potion(Standard)?;
    assert_eq!(b.player().pp(SPLASH), 40);
    Ok(())
}

fn opponent(format: BattleFormat, expected: impl Into<Action>) -> Result<()> {
    let mut b = Battle::builder(lead(), mon(EEVEE, [DRAGON_RAGE]).hp(1))
        .trainer(trainer::FALKNER)
        .format(format)
        .start()?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(expected.into()));
    Ok(())
}
#[test]
fn the_trainer_cannot_use_medicine() -> Result<()> {
    opponent(Tower, DRAGON_RAGE)
}

#[test]
fn the_standard_trainer_can_use_medicine() -> Result<()> {
    opponent(Standard, use_item(item::SUPER_POTION))
}

fn replacement(format: BattleFormat, style: BattleStyle) -> Result<Battle> {
    let mut b = Battle::builder(
        [lead(), mon(EEVEE, [SPLASH])],
        [foe(), mon(SNORLAX, [SPLASH])],
    )
    .style(style)
    .format(format)
    .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.opponent().species, SNORLAX);
    Ok(b)
}
#[test]
fn the_tower_skips_the_switch_offer() -> Result<()> {
    let b = replacement(Tower, BattleStyle::Switch)?;
    b.messages().assert_absent("Will you switch");
    Ok(())
}

#[test]
fn a_standard_battle_makes_the_switch_offer() -> Result<()> {
    let b = replacement(Standard, BattleStyle::Switch)?;
    b.messages().assert_contains("Will you switch");
    Ok(())
}

#[test]
fn the_tower_skips_the_predict_offer() -> Result<()> {
    let b = replacement(Tower, BattleStyle::Predict)?;
    b.messages().assert_absent("is about to switch");
    Ok(())
}

#[test]
fn a_standard_battle_makes_the_predict_offer() -> Result<()> {
    let b = replacement(Standard, BattleStyle::Predict)?;
    b.messages().assert_contains("is about to switch");
    Ok(())
}

fn weather(format: BattleFormat, place: Map, expected: Weather) -> Result<()> {
    let b = Battle::builder(lead(), foe())
        .map(place)
        .format(format)
        .start()?;
    assert_eq!(b.state().weather, expected);
    Ok(())
}
#[test]
fn the_tower_ignores_rain_on_the_map() -> Result<()> {
    weather(Tower, map::STORMY_BEACH, Weather::Clear)
}

#[test]
fn a_standard_battle_uses_rain_on_the_map() -> Result<()> {
    weather(Standard, map::STORMY_BEACH, Weather::Rain)
}

#[test]
fn the_tower_ignores_sand_on_the_map() -> Result<()> {
    weather(Tower, map::RUGGED_ROAD_SOUTH, Weather::Clear)
}

#[test]
fn a_standard_battle_uses_sand_on_the_map() -> Result<()> {
    weather(Standard, map::RUGGED_ROAD_SOUTH, Weather::Sandstorm)
}

fn friendship(format: BattleFormat) -> Result<Battle> {
    let mut b = Battle::builder(lead().happiness(180).hp(1), mon(EEVEE, [DRAGON_RAGE]))
        .affection(true)
        .format(format)
        .start()?;
    if format == Standard {
        b.roll_in(20, 0);
    }
    b.turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}
#[test]
fn no_survival_bonus_in_the_tower() -> Result<()> {
    let b = friendship(Tower)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn friendship_can_prevent_a_standard_knockout() -> Result<()> {
    let b = friendship(Standard)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}
