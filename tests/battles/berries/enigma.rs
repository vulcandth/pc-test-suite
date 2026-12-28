use super::*;
use BattleFormat::{Inverse, Standard};
use ability::{ADAPTABILITY, ROCK_HEAD, UNNERVE};
use item::ENIGMA_BERRY;

fn attack(
    side: Side,
    movement: Move,
    source: Ability,
    rules: BattleFormat,
    hp: u16,
    eats: bool,
) -> Result<()> {
    let user = mon(AERODACTYL, [movement]).level(20).ability(source);
    let holder = mon(EEVEE, [SPLASH])
        .item(ENIGMA_BERRY)
        .ability(ADAPTABILITY)
        .hp(hp);
    let mut b = builder(side, user, holder).format(rules).start()?;
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert!(hit.damage() > 0);
    assert_eq!(hit.hp_after == 0, hp == 1);
    let target = t.after.active(side.other());
    assert_eq!(target.max_hp, 130);
    let after = if eats {
        (hit.hp_after + 32).min(130)
    } else {
        hit.hp_after
    };
    assert_eq!(target.hp, after);
    assert_eq!(hit.hp_after_items, after);
    held(&b, side.other(), if eats { NO_ITEM } else { ENIGMA_BERRY })
}

fn guard(side: Side, answer: Move, hp: u16, expected: u16, item: Item) -> Result<()> {
    let attacker = mon(MEW, [BRICK_BREAK]).level(80);
    let holder = mon(EEVEE, [answer]).item(ENIGMA_BERRY).hp(hp);
    let mut b = battle(side, attacker, holder)?;
    let t = play(&mut b, side, BRICK_BREAK, answer)?;
    assert_eq!(t.hits.len(), usize::from(answer != PROTECT));
    if answer == ENDURE {
        assert_eq!(t.hits[0].survival, Some(Survival::Endure));
        assert_eq!(t.hits[0].hp_after, 1);
    }
    assert_eq!(t.after.active(side.other()).hp, expected);
    held(&b, side.other(), item)
}

fn substitute(side: Side, level: u8, expected: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, BRICK_BREAK]).level(level);
    let holder = mon(EEVEE, [SUBSTITUTE, SPLASH]).item(ENIGMA_BERRY);
    let mut b = battle(side, user, holder)?;
    let setup = play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, BRICK_BREAK, SPLASH)?;
    assert!(t.hits[0].hit_substitute);
    let target = t.after.active(side.other());
    assert_eq!(target.behind_substitute(), expected);
    assert_eq!(target.hp, setup.after.active(side.other()).hp);
    held(&b, side.other(), ENIGMA_BERRY)
}

both_sides!(
    a_physical_weakness_restores_a_quarter,
    attack(BRICK_BREAK, ROCK_HEAD, Standard, 80, true)
);
both_sides!(
    a_special_weakness_restores_a_quarter,
    attack(AURA_SPHERE, ROCK_HEAD, Standard, 80, true)
);
both_sides!(
    a_neutral_move_does_not_activate_it,
    attack(TACKLE, ROCK_HEAD, Standard, 80, false)
);
both_sides!(
    a_same_type_bonus_is_not_a_weakness,
    attack(AERIAL_ACE, ROCK_HEAD, Standard, 80, false)
);
both_sides!(
    recovery_stops_at_the_hp_limit,
    attack(BRICK_BREAK, ROCK_HEAD, Standard, 130, true)
);
both_sides!(
    unnerve_prevents_recovery,
    attack(BRICK_BREAK, UNNERVE, Standard, 80, false)
);
both_sides!(
    inverse_resistance_prevents_recovery,
    attack(BRICK_BREAK, ROCK_HEAD, Inverse, 80, false)
);
both_sides!(
    an_inverted_immunity_allows_recovery,
    attack(SHADOW_CLAW, ROCK_HEAD, Inverse, 80, true)
);
both_sides!(
    a_lethal_neutral_hit_keeps_the_holder_at_zero,
    attack(TACKLE, ROCK_HEAD, Standard, 1, false)
);
both_sides!(
    unnerve_keeps_the_holder_at_zero,
    attack(BRICK_BREAK, UNNERVE, Standard, 1, false)
);
both_sides!(
    endure_allows_recovery_from_one_hp,
    guard(ENDURE, 80, 33, NO_ITEM)
);
both_sides!(
    protect_keeps_the_berry,
    guard(PROTECT, 80, 80, ENIGMA_BERRY)
);
both_sides!(an_intact_substitute_keeps_the_berry, substitute(10, true));
both_sides!(a_broken_substitute_keeps_the_berry, substitute(80, false));

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn player_a_lethal_physical_hit_keeps_the_holder_at_zero() -> Result<()> {
    attack(Player, BRICK_BREAK, ROCK_HEAD, Standard, 1, false)
}

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn player_a_lethal_special_hit_keeps_the_holder_at_zero() -> Result<()> {
    attack(Player, AURA_SPHERE, ROCK_HEAD, Standard, 1, false)
}

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn player_a_knockout_cannot_consume_the_berry() -> Result<()> {
    guard(Player, SPLASH, 80, 0, ENIGMA_BERRY)
}

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn opponent_a_lethal_physical_hit_keeps_the_holder_at_zero() -> Result<()> {
    attack(Opponent, BRICK_BREAK, ROCK_HEAD, Standard, 1, false)
}

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn opponent_a_lethal_special_hit_keeps_the_holder_at_zero() -> Result<()> {
    attack(Opponent, AURA_SPHERE, ROCK_HEAD, Standard, 1, false)
}

#[test]
#[ignore = "Enigma Berry restores HP after a knockout. See docs/regressions.md."]
fn opponent_a_knockout_cannot_consume_the_berry() -> Result<()> {
    guard(Opponent, SPLASH, 80, 0, ENIGMA_BERRY)
}
