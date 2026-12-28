use super::*;
use ability::{EFFECT_SPORE, FLAME_BODY, POISON_POINT, STATIC};
use item::{CHERI_BERRY, CHESTO_BERRY, LUM_BERRY, NO_ITEM, SAFE_GOGGLES};

fn contact(
    species: Species,
    ability: Ability,
    held: Item,
    first: u8,
    second: u8,
    status: Status,
) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [DOUBLE_KICK]).level(25).item(held),
        mon(species, [SPLASH]).ability(ability),
    )?;
    let t = b
        .roll_in(10, first)
        .roll_in(10, second)
        .turn(DOUBLE_KICK, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.after.player.status, status);
    assert_eq!(t.after.player.item, NO_ITEM);
    Ok(())
}

#[test]
fn static_can_activate_on_the_second_kick() -> Result<()> {
    contact(MAREEP, STATIC, NO_ITEM, 3, 2, Status::Paralysis)
}

#[test]
fn static_can_fail_on_both_kicks() -> Result<()> {
    contact(MAREEP, STATIC, NO_ITEM, 3, 3, Status::Healthy)
}

#[test]
fn lum_berry_cures_static_before_the_second_kick() -> Result<()> {
    contact(MAREEP, STATIC, LUM_BERRY, 2, 3, Status::Healthy)
}

#[test]
fn static_can_activate_again_after_lum_berry() -> Result<()> {
    contact(MAREEP, STATIC, LUM_BERRY, 2, 2, Status::Paralysis)
}

#[test]
fn flame_body_can_activate_on_the_second_kick() -> Result<()> {
    contact(MAGMAR, FLAME_BODY, NO_ITEM, 3, 2, Status::Burn)
}

#[test]
fn flame_body_can_fail_on_both_kicks() -> Result<()> {
    contact(MAGMAR, FLAME_BODY, NO_ITEM, 3, 3, Status::Healthy)
}

#[test]
fn lum_berry_cures_flame_body_before_the_second_kick() -> Result<()> {
    contact(MAGMAR, FLAME_BODY, LUM_BERRY, 2, 3, Status::Healthy)
}

#[test]
fn flame_body_can_activate_again_after_lum_berry() -> Result<()> {
    contact(MAGMAR, FLAME_BODY, LUM_BERRY, 2, 2, Status::Burn)
}

#[test]
fn poison_point_can_activate_on_the_second_kick() -> Result<()> {
    contact(NIDORINO, POISON_POINT, NO_ITEM, 3, 2, Status::Poison)
}

#[test]
fn poison_point_can_fail_on_both_kicks() -> Result<()> {
    contact(NIDORINO, POISON_POINT, NO_ITEM, 3, 3, Status::Healthy)
}

#[test]
fn lum_berry_cures_poison_point_before_the_second_kick() -> Result<()> {
    contact(NIDORINO, POISON_POINT, LUM_BERRY, 2, 3, Status::Healthy)
}

#[test]
fn poison_point_can_activate_again_after_lum_berry() -> Result<()> {
    contact(NIDORINO, POISON_POINT, LUM_BERRY, 2, 2, Status::Poison)
}

#[test]
fn cheri_berry_cures_the_first_paralysis() -> Result<()> {
    contact(MAREEP, STATIC, CHERI_BERRY, 2, 3, Status::Healthy)
}

#[test]
fn cheri_berry_cannot_cure_a_second_paralysis() -> Result<()> {
    contact(MAREEP, STATIC, CHERI_BERRY, 2, 2, Status::Paralysis)
}

fn sleep(side: Side, held: Item, roll: u8, expected_hits: usize) -> Result<()> {
    let user = mon(EEVEE, [DOUBLE_KICK]).level(25).item(held);
    let target = mon(BULBASAUR, [SPLASH]).ability(EFFECT_SPORE);
    let mut b = match side {
        Player => Battle::new(user, target)?,
        Opponent => Battle::new(target, user)?,
    };
    if held != SAFE_GOGGLES {
        b.roll_in(3, 2).roll_in(10, roll);
        if expected_hits == 2 {
            b.roll_in(10, 3);
        }
    }
    let t = match side {
        Player => b.turn(DOUBLE_KICK, SPLASH)?,
        Opponent => b.turn(SPLASH, DOUBLE_KICK)?,
    };
    assert_eq!(t.hits.len(), expected_hits);
    let attacker = t.after.active(side);
    if expected_hits == 1 {
        assert!(matches!(attacker.status, Status::Sleep(_)));
    } else {
        assert_eq!(attacker.status, Status::Healthy);
    }
    assert_eq!(
        attacker.item,
        if held == SAFE_GOGGLES { held } else { NO_ITEM }
    );
    Ok(())
}

#[test]
fn player_sleep_stops_the_second_kick() -> Result<()> {
    sleep(Player, NO_ITEM, 2, 1)
}

#[test]
fn player_a_failed_sleep_roll_allows_both_kicks() -> Result<()> {
    sleep(Player, NO_ITEM, 3, 2)
}

#[test]
fn player_lum_berry_allows_both_kicks() -> Result<()> {
    sleep(Player, LUM_BERRY, 2, 2)
}

#[test]
fn player_chesto_berry_allows_both_kicks() -> Result<()> {
    sleep(Player, CHESTO_BERRY, 2, 2)
}

#[test]
fn player_goggles_prevent_effect_spore_on_both_kicks() -> Result<()> {
    sleep(Player, SAFE_GOGGLES, 2, 2)
}

#[test]
fn opponent_sleep_stops_the_second_kick() -> Result<()> {
    sleep(Opponent, NO_ITEM, 2, 1)
}

#[test]
fn opponent_a_failed_sleep_roll_allows_both_kicks() -> Result<()> {
    sleep(Opponent, NO_ITEM, 3, 2)
}

#[test]
fn opponent_lum_berry_allows_both_kicks() -> Result<()> {
    sleep(Opponent, LUM_BERRY, 2, 2)
}

#[test]
fn opponent_chesto_berry_allows_both_kicks() -> Result<()> {
    sleep(Opponent, CHESTO_BERRY, 2, 2)
}

#[test]
fn opponent_goggles_prevent_effect_spore_on_both_kicks() -> Result<()> {
    sleep(Opponent, SAFE_GOGGLES, 2, 2)
}
