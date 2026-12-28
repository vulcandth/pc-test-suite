use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater, Less};

fn sample(attack: Move, setup: Move, critical: bool) -> Result<(Battle, u16)> {
    let mut b = Battle::new(
        mon(MEW, [attack, SPLASH, SWORDS_DANCE, LEER]),
        mon(
            SNORLAX,
            if setup == SPLASH {
                vec![SPLASH]
            } else {
                vec![setup, SPLASH]
            },
        ),
    )?;
    match setup {
        SPLASH => (),
        SWORDS_DANCE | LEER => {
            b.turn(setup, SPLASH)?;
        }
        _ => {
            b.turn(SPLASH, setup)?;
        }
    }
    match setup {
        GROWL => assert_eq!(b.player().stage(Attack), -1),
        BARRIER => assert_eq!(b.opponent().stage(Defense), 2),
        SWORDS_DANCE => assert_eq!(b.player().stage(Attack), 2),
        LEER => assert_eq!(b.opponent().stage(Defense), -1),
        REFLECT => assert!(b.opponent().reflect > 0),
        LIGHT_SCREEN => assert!(b.opponent().light_screen > 0),
        SPLASH => (),
        _ => unreachable!(),
    }
    let t = b
        .roll_in(24, if critical { 0 } else { 1 })
        .roll_in(16, 15)
        .turn(attack, SPLASH)?;
    assert_eq!(t.messages.has("A critical hit!"), critical);
    let damage = t.before.opponent.hp - t.after_first.opponent.hp;
    assert!(damage > 0 && t.after_first.opponent.hp > 0);
    Ok((b, damage))
}

fn compare(attack: Move, setup: Move, critical: bool, expected: Ordering) -> Result<()> {
    let (_baseline, base) = sample(attack, SPLASH, critical)?;
    let (_test, modified) = sample(attack, setup, critical)?;
    assert_eq!(
        modified.cmp(&base),
        expected,
        "damage {modified}, base {base}"
    );
    Ok(())
}

#[test]
fn a_critical_hit_ignores_an_attack_drop() -> Result<()> {
    compare(TACKLE, GROWL, true, Equal)
}

#[test]
fn an_ordinary_hit_uses_the_attack_drop() -> Result<()> {
    compare(TACKLE, GROWL, false, Less)
}

#[test]
fn a_critical_hit_ignores_a_defense_increase() -> Result<()> {
    compare(TACKLE, BARRIER, true, Equal)
}

#[test]
fn an_ordinary_hit_uses_the_defense_increase() -> Result<()> {
    compare(TACKLE, BARRIER, false, Less)
}

#[test]
fn a_critical_hit_keeps_an_attack_increase() -> Result<()> {
    compare(TACKLE, SWORDS_DANCE, true, Greater)
}

#[test]
fn a_special_hit_gets_no_physical_attack_increase() -> Result<()> {
    compare(WATER_GUN, SWORDS_DANCE, true, Equal)
}

#[test]
fn a_critical_hit_keeps_a_defense_drop() -> Result<()> {
    compare(TACKLE, LEER, true, Greater)
}

#[test]
fn a_special_hit_ignores_a_physical_defense_drop() -> Result<()> {
    compare(WATER_GUN, LEER, true, Equal)
}

#[test]
fn a_critical_hit_ignores_reflect() -> Result<()> {
    compare(TACKLE, REFLECT, true, Equal)
}

#[test]
fn reflect_reduces_an_ordinary_physical_hit() -> Result<()> {
    compare(TACKLE, REFLECT, false, Less)
}

#[test]
fn a_critical_hit_ignores_light_screen() -> Result<()> {
    compare(WATER_GUN, LIGHT_SCREEN, true, Equal)
}

#[test]
fn light_screen_reduces_an_ordinary_special_hit() -> Result<()> {
    compare(WATER_GUN, LIGHT_SCREEN, false, Less)
}

#[test]
fn reflect_allows_full_special_damage() -> Result<()> {
    compare(WATER_GUN, REFLECT, false, Equal)
}

#[test]
fn light_screen_allows_full_physical_damage() -> Result<()> {
    compare(TACKLE, LIGHT_SCREEN, false, Equal)
}

#[test]
fn a_critical_hit_adds_half_the_damage() -> Result<()> {
    let (_control, base) = sample(TACKLE, SPLASH, false)?;
    let (_b, critical) = sample(TACKLE, SPLASH, true)?;
    assert_eq!(critical, base * 3 / 2);
    Ok(())
}

#[test]
fn an_ordinary_hit_uses_base_damage() -> Result<()> {
    let (b, damage) = sample(TACKLE, SPLASH, false)?;
    let attack = u32::from(b.player().attack);
    let defense = u32::from(b.opponent().defense);
    // The level is 50. Tackle has a power of 40.
    assert_eq!(u32::from(damage), 22 * 40 * attack / defense / 50 + 2);
    Ok(())
}
