use pc_test_suite::prelude::*;

mod avoidance;
mod evasion;
mod guaranteed;
mod hidden;
mod modifiers;
mod rolls;
mod weather;

fn smoke(setup: Move, roll: u8, hit: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, TACKLE]),
        mon(SNORLAX, [SMOKESCREEN, SPLASH]),
    )?;
    b.turn(SPLASH, setup)?;
    let t = b.roll_in(100, roll).turn(TACKLE, SPLASH)?;
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn a_roll_of_74_hits_after_one_accuracy_drop() -> Result<()> {
    smoke(SMOKESCREEN, 74, true)
}

#[test]
fn a_roll_of_75_misses_after_one_accuracy_drop() -> Result<()> {
    smoke(SMOKESCREEN, 75, false)
}

#[test]
fn the_same_roll_hits_at_normal_accuracy() -> Result<()> {
    smoke(SPLASH, 75, true)
}

#[test]
fn the_highest_roll_hits_at_full_accuracy() -> Result<()> {
    smoke(SPLASH, 99, true)
}

fn spend(roll: u8) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [AQUA_TAIL]), mon(SNORLAX, [SPLASH]))?;
    let t = b.roll_in(100, roll).turn(AQUA_TAIL, SPLASH)?;
    assert_eq!(
        t.before.player.pp(AQUA_TAIL) - t.after.player.pp(AQUA_TAIL),
        1
    );
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, roll == 89);
    Ok(())
}

#[test]
fn a_miss_costs_one_pp() -> Result<()> {
    spend(90)
}

#[test]
fn a_hit_costs_one_pp() -> Result<()> {
    spend(89)
}
