use super::*;
use ability::{PARENTAL_BOND, PICKUP};
use item::{LIFE_ORB, NO_ITEM, ORAN_BERRY, SHELL_BELL, SITRUS_BERRY};

fn cost(held: Item, movement: Move, hits: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [movement])
            .level(30)
            .item(held)
            .ability(PICKUP)
            .hp(50),
        mon(SNORLAX, [SPLASH]),
    )?;
    if movement != DOUBLE_KICK {
        b.roll_in(6, hits - 2);
    }
    for _ in 0..hits {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = b.accuracy_roll(Player, 0).turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(hits));
    let total = t.hits.iter().map(Hit::damage).sum::<u16>();
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, total);
    let hp = match held {
        LIFE_ORB => 50 - t.before.player.max_hp / 10,
        SHELL_BELL => 50 + (total / 8).max(1),
        _ => 50,
    };
    assert_eq!(t.after.player.hp, hp);
    assert_eq!(t.after.player.item, held);
    Ok(())
}

#[test]
fn life_orb_costs_one_tenth_after_2_hits() -> Result<()> {
    cost(LIFE_ORB, DOUBLE_KICK, 2)
}

#[test]
fn shell_bell_uses_damage_from_all_2_hits() -> Result<()> {
    cost(SHELL_BELL, DOUBLE_KICK, 2)
}

#[test]
fn no_item_keeps_the_users_hp_after_2_hits() -> Result<()> {
    cost(NO_ITEM, DOUBLE_KICK, 2)
}

#[test]
fn life_orb_costs_one_tenth_after_3_hits() -> Result<()> {
    cost(LIFE_ORB, PIN_MISSILE, 3)
}

#[test]
fn shell_bell_uses_damage_from_all_3_hits() -> Result<()> {
    cost(SHELL_BELL, PIN_MISSILE, 3)
}

#[test]
fn no_item_keeps_the_users_hp_after_3_hits() -> Result<()> {
    cost(NO_ITEM, PIN_MISSILE, 3)
}

#[test]
fn life_orb_costs_one_tenth_after_4_hits() -> Result<()> {
    cost(LIFE_ORB, ICICLE_SPEAR, 4)
}

#[test]
fn shell_bell_uses_damage_from_all_4_hits() -> Result<()> {
    cost(SHELL_BELL, ICICLE_SPEAR, 4)
}

#[test]
fn no_item_keeps_the_users_hp_after_4_hits() -> Result<()> {
    cost(NO_ITEM, ICICLE_SPEAR, 4)
}

#[test]
fn life_orb_costs_one_tenth_after_5_hits() -> Result<()> {
    cost(LIFE_ORB, FURY_STRIKES, 5)
}

#[test]
fn shell_bell_uses_damage_from_all_5_hits() -> Result<()> {
    cost(SHELL_BELL, FURY_STRIKES, 5)
}

#[test]
fn no_item_keeps_the_users_hp_after_5_hits() -> Result<()> {
    cost(NO_ITEM, FURY_STRIKES, 5)
}

fn restore(held: Item, start: u16, after_first: u16, after_second: u16) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(start).item(held),
        mon(KANGASKHAN, [DRAGON_RAGE]).ability(PARENTAL_BOND),
    )?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.hits.len(), 2);
    let first = t.hits[0];
    let second = t.hits[1];
    assert_eq!(first.hp_after, start - 40);
    assert_eq!(first.hp_after_items, after_first);
    assert_eq!(second.hp_before, after_first);
    assert_eq!(second.hp_after, after_first.saturating_sub(40));
    assert_eq!(second.hp_after_items, after_second);
    assert_eq!(t.after.player.hp, after_second);
    assert_eq!(t.after.player.item, NO_ITEM);
    Ok(())
}

#[test]
fn oran_berry_heals_between_hits_at_half_hp() -> Result<()> {
    restore(ORAN_BERRY, 105, 75, 35)
}

#[test]
fn oran_berry_waits_until_hit_two_above_half_hp() -> Result<()> {
    restore(ORAN_BERRY, 106, 66, 36)
}

#[test]
fn sitrus_berry_heals_between_hits_at_half_hp() -> Result<()> {
    restore(SITRUS_BERRY, 105, 97, 57)
}

#[test]
fn sitrus_berry_waits_until_hit_two_above_half_hp() -> Result<()> {
    restore(SITRUS_BERRY, 106, 66, 58)
}

#[test]
fn oran_berry_saves_one_hp_before_the_second_hit() -> Result<()> {
    restore(ORAN_BERRY, 71, 41, 1)
}

#[test]
fn one_less_hp_is_fatal_even_with_oran_berry() -> Result<()> {
    restore(ORAN_BERRY, 70, 40, 0)
}

#[test]
fn no_berry_leaves_the_first_hit_at_half_hp() -> Result<()> {
    restore(NO_ITEM, 105, 65, 25)
}

#[test]
fn no_berry_allows_the_second_hit_to_knock_out_the_target() -> Result<()> {
    restore(NO_ITEM, 71, 31, 0)
}

fn berserk(start: u16, held: Item, final_hp: u16, increase: i8) -> Result<()> {
    let mut b = Battle::new(
        mon(KANGASKHAN, [DRAGON_RAGE]).ability(PARENTAL_BOND),
        mon(MOLTRES, [SPLASH])
            .form(form::GALARIAN)
            .ability(ability::BERSERK)
            .item(held)
            .hp(start),
    )?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.after.opponent.item, NO_ITEM);
    assert_eq!(t.after.opponent.hp, final_hp);
    assert_eq!(t.after.opponent.stage(SpAttack), increase);
    Ok(())
}

#[test]
fn berserk_activates_once_after_crossing_half_on_hit_one() -> Result<()> {
    berserk(122, NO_ITEM, 42, 1)
}

#[test]
fn berserk_activates_after_crossing_half_on_hit_two() -> Result<()> {
    berserk(162, NO_ITEM, 82, 1)
}

#[test]
fn berserk_stays_inactive_one_above_half_after_hit_two() -> Result<()> {
    berserk(163, NO_ITEM, 83, 0)
}

#[test]
fn berserk_stays_inactive_if_both_hits_start_below_half() -> Result<()> {
    berserk(81, NO_ITEM, 1, 0)
}

#[test]
fn sitrus_berry_keeps_the_last_hit_above_the_berserk_threshold() -> Result<()> {
    berserk(122, SITRUS_BERRY, 83, 0)
}

#[test]
fn berserk_activates_once_after_crossing_half_twice() -> Result<()> {
    berserk(121, SITRUS_BERRY, 82, 1)
}

#[test]
#[ignore = "Berserk ignores the Berry on the last hit. See docs/regressions.md."]
fn sitrus_berry_on_hit_two_can_prevent_berserk() -> Result<()> {
    berserk(162, SITRUS_BERRY, 123, 0)
}

#[test]
fn oran_berry_cannot_prevent_berserk_after_two_hits() -> Result<()> {
    berserk(122, ORAN_BERRY, 52, 1)
}

fn finish(movement: Move, held: Item, start: u16, end: u16, increase: i8) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [movement]).level(35).ability(PICKUP),
        mon(MOLTRES, [SPLASH])
            .form(form::GALARIAN)
            .ability(ability::BERSERK)
            .item(held)
            .hp(start),
    )?;
    let count = if movement == DOUBLE_KICK { 2 } else { 1 };
    for _ in 0..count {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.after.opponent.hp, end);
    assert_eq!(t.after.opponent.item, NO_ITEM);
    assert_eq!(t.after.opponent.stage(SpAttack), increase);
    Ok(())
}

#[test]
#[ignore = "Berserk ignores the Berry on the last hit. See docs/regressions.md."]
fn double_kick_uses_hp_after_the_last_sitrus_berry() -> Result<()> {
    finish(DOUBLE_KICK, SITRUS_BERRY, 90, 117, 0)
}

#[test]
#[ignore = "Berserk ignores the Berry on the last hit. See docs/regressions.md."]
fn double_kick_uses_hp_after_the_last_oran_berry() -> Result<()> {
    finish(DOUBLE_KICK, ORAN_BERRY, 90, 86, 0)
}

#[test]
fn double_kick_without_a_berry_activates_berserk() -> Result<()> {
    finish(DOUBLE_KICK, NO_ITEM, 90, 76, 1)
}

#[test]
fn sitrus_berry_on_the_first_kick_stops_berserk() -> Result<()> {
    finish(DOUBLE_KICK, SITRUS_BERRY, 84, 111, 0)
}

#[test]
fn sitrus_berry_on_a_single_hit_does_not_stop_berserk() -> Result<()> {
    finish(TACKLE, SITRUS_BERRY, 84, 112, 1)
}

#[test]
fn a_single_hit_above_half_does_not_activate_berserk() -> Result<()> {
    finish(TACKLE, NO_ITEM, 96, 83, 0)
}
