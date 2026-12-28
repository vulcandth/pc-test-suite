mod black_sludge;
mod future_sight;
mod orbs;
mod order;
mod poison;
mod timers;
mod trap_damage;
mod trapping;

use pc_test_suite::prelude::*;

fn ending(status: Status, hp: u16, result: Outcome) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(hp).status(status),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.before_residual.player.hp, hp);
    if result == Outcome::InProgress {
        assert_eq!(t.after.player.hp, 1);
    }
    assert_eq!(t.after.outcome, result);
    Ok(())
}

#[test]
fn poison_can_end_a_battle() -> Result<()> {
    ending(Status::Poison, 1, Outcome::Lost)
}

#[test]
fn one_hp_is_enough_without_poison() -> Result<()> {
    ending(Status::Healthy, 1, Outcome::InProgress)
}

#[test]
fn burn_can_end_a_battle() -> Result<()> {
    ending(Status::Burn, 1, Outcome::Lost)
}

#[test]
fn the_user_can_survive_burn_with_one_hp_left() -> Result<()> {
    ending(Status::Burn, 9, Outcome::InProgress)
}

fn poison(status: Status, second: u16) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).status(status))?;
    let first = b.turn(SPLASH, SPLASH)?;
    let next = b.turn(SPLASH, SPLASH)?;
    let damage = first.before.opponent.hp - first.after.opponent.hp;
    assert!(damage > 0);
    assert_eq!(
        next.before.opponent.hp - next.after.opponent.hp,
        damage * second
    );
    Ok(())
}

#[test]
fn ordinary_poison_damage_stays_constant() -> Result<()> {
    poison(Status::Poison, 1)
}

#[test]
fn bad_poison_damage_increases_for_the_opponent() -> Result<()> {
    poison(Status::Toxic, 2)
}

fn double_status(status: Status, expected: Outcome) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(1).status(Status::Burn),
        mon(MEW, [SPLASH]).hp(1).status(status),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn a_final_knockout_from_poison_precedes_burn() -> Result<()> {
    double_status(Status::Poison, Outcome::Won)
}

#[test]
fn burn_resolves_if_the_opponent_survives() -> Result<()> {
    double_status(Status::Healthy, Outcome::Lost)
}

fn leftovers(held: pc_test_suite::Item, expected: Outcome) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(1).status(Status::Burn).item(held),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn leftovers_heals_before_burn_damage() -> Result<()> {
    leftovers(item::LEFTOVERS, Outcome::InProgress)
}

#[test]
fn burn_causes_a_knockout_without_leftovers() -> Result<()> {
    leftovers(item::NO_ITEM, Outcome::Lost)
}

fn knockout(hp: u16, result: Outcome) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [DRAGON_RAGE]).hp(1).status(Status::Poison),
        mon(EEVEE, [SPLASH]).hp(hp),
    )?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, result);
    Ok(())
}

#[test]
fn the_last_knockout_prevents_the_poison_tick() -> Result<()> {
    knockout(40, Outcome::Won)
}

#[test]
fn the_poison_tick_applies_if_the_opponent_survives() -> Result<()> {
    knockout(41, Outcome::Lost)
}
