use super::*;
use ability::{EARLY_BIRD, PARENTAL_BOND, PICKUP, SKILL_LINK};
use item::{LOADED_DICE, NO_ITEM};

fn verify(t: &Turn, side: Side, movement: Move, count: usize) {
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.accuracy_checks.len(), 1);
    let mut hp = t.before.active(side.other()).hp;
    for hit in &t.hits {
        assert_eq!(hit.user, side);
        assert_eq!(hit.movement, movement);
        assert_eq!(hit.hp_before, hp);
        assert!(hit.damage() > 0);
        hp = hit.hp_after;
    }
    assert_eq!(hp, t.after.active(side.other()).hp);
    assert_eq!(
        t.before.active(side).pp(movement) - t.after.active(side).pp(movement),
        1
    );
    if count >= 2 {
        t.messages.assert_contains(&format!("{count} times!"));
    }
}

fn count(side: Side, movement: Move, roll: u8, expected: usize) -> Result<()> {
    let user = mon(AIPOM, [movement]).level(25).ability(PICKUP);
    let target = mon(SNORLAX, [SPLASH]);
    let mut b = match side {
        Player => Battle::new(user, target)?,
        Opponent => Battle::new(target, user)?,
    };
    b.accuracy_roll(side, 0).roll_in(6, roll);
    let t = match side {
        Player => b.turn(movement, SPLASH)?,
        Opponent => b.turn(SPLASH, movement)?,
    };
    verify(&t, side, movement, expected);
    Ok(())
}

#[test]
fn player_roll_0_gives_2_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 0, 2)
}

#[test]
fn player_roll_1_gives_3_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 1, 3)
}

#[test]
fn player_roll_2_gives_4_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 2, 4)
}

#[test]
fn player_roll_3_gives_5_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 3, 5)
}

#[test]
fn player_roll_4_gives_2_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 4, 2)
}

#[test]
fn player_roll_5_gives_3_hits() -> Result<()> {
    count(Player, ICICLE_SPEAR, 5, 3)
}

#[test]
fn opponent_roll_0_gives_2_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 0, 2)
}

#[test]
fn opponent_roll_1_gives_3_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 1, 3)
}

#[test]
fn opponent_roll_2_gives_4_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 2, 4)
}

#[test]
fn opponent_roll_3_gives_5_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 3, 5)
}

#[test]
fn opponent_roll_4_gives_2_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 4, 2)
}

#[test]
fn opponent_roll_5_gives_3_hits() -> Result<()> {
    count(Opponent, ICICLE_SPEAR, 5, 3)
}

macro_rules! variable {
    ($name:ident,$movement:expr,$limit:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn three_strikes_share_one_accuracy_check() -> Result<()> {
                count(Player, $movement, 1, 3)
            }
            #[test]
            fn four_strikes_share_one_accuracy_check() -> Result<()> {
                count(Opponent, $movement, 2, 4)
            }
            #[test]
            fn the_first_miss_prevents_all_strikes() -> Result<()> {
                let mut b = Battle::new(
                    mon(AIPOM, [$movement]).ability(PICKUP),
                    mon(SNORLAX, [SPLASH]),
                )?;
                let t = b.accuracy_roll(Player, $limit).turn($movement, SPLASH)?;
                verify(&t, Player, $movement, 0);
                Ok(())
            }
            #[test]
            fn the_last_hit_permits_five_strikes() -> Result<()> {
                let mut b = Battle::new(
                    mon(AIPOM, [$movement]).level(25).ability(PICKUP),
                    mon(SNORLAX, [SPLASH]),
                )?;
                let t = b
                    .accuracy_roll(Player, $limit - 1)
                    .roll_in(6, 3)
                    .turn($movement, SPLASH)?;
                verify(&t, Player, $movement, 5);
                Ok(())
            }
        }
    };
}

variable!(double_slap, DOUBLE_SLAP, 85);
variable!(fury_strikes, FURY_STRIKES, 85);
variable!(rock_blast, ROCK_BLAST, 90);
variable!(pin_missile, PIN_MISSILE, 95);

fn modifiers(
    movement: Move,
    ability: Ability,
    item: Item,
    byte: Option<u8>,
    expected: usize,
) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [movement]).level(25).ability(ability).item(item),
        mon(SNORLAX, [SPLASH]),
    )?;
    if let Some(roll) = byte {
        b.rolls([roll]);
    }
    let t = b.accuracy_roll(Player, 0).turn(movement, SPLASH)?;
    verify(&t, Player, movement, expected);
    assert_eq!(t.after.player.item, item);
    Ok(())
}

#[test]
fn skill_link_gives_five_strikes() -> Result<()> {
    modifiers(PIN_MISSILE, SKILL_LINK, NO_ITEM, None, 5)
}

#[test]
fn skill_link_takes_precedence_over_loaded_dice() -> Result<()> {
    modifiers(PIN_MISSILE, SKILL_LINK, LOADED_DICE, None, 5)
}

#[test]
fn loaded_dice_gives_four_strikes_on_an_even_byte() -> Result<()> {
    modifiers(PIN_MISSILE, PICKUP, LOADED_DICE, Some(254), 4)
}

#[test]
fn loaded_dice_gives_five_strikes_on_an_odd_byte() -> Result<()> {
    modifiers(PIN_MISSILE, PICKUP, LOADED_DICE, Some(255), 5)
}

#[test]
fn double_kick_without_modifiers() -> Result<()> {
    modifiers(DOUBLE_KICK, PICKUP, NO_ITEM, None, 2)
}

#[test]
fn double_kick_ignores_skill_link() -> Result<()> {
    modifiers(DOUBLE_KICK, SKILL_LINK, NO_ITEM, None, 2)
}

#[test]
fn double_kick_ignores_loaded_dice() -> Result<()> {
    modifiers(DOUBLE_KICK, PICKUP, LOADED_DICE, None, 2)
}

#[test]
fn double_kick_ignores_both_modifiers() -> Result<()> {
    modifiers(DOUBLE_KICK, SKILL_LINK, LOADED_DICE, None, 2)
}

#[test]
fn bonemerang_without_modifiers() -> Result<()> {
    modifiers(BONEMERANG, PICKUP, NO_ITEM, None, 2)
}

#[test]
fn bonemerang_ignores_skill_link() -> Result<()> {
    modifiers(BONEMERANG, SKILL_LINK, NO_ITEM, None, 2)
}

#[test]
fn bonemerang_ignores_loaded_dice() -> Result<()> {
    modifiers(BONEMERANG, PICKUP, LOADED_DICE, None, 2)
}

#[test]
fn bonemerang_ignores_both_modifiers() -> Result<()> {
    modifiers(BONEMERANG, SKILL_LINK, LOADED_DICE, None, 2)
}

fn bond(ability: Ability, movement: Move, roll: Option<u8>, count: usize) -> Result<()> {
    let mut b = Battle::new(
        mon(KANGASKHAN, [movement]).level(25).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    if let Some(value) = roll {
        b.roll_in(6, value);
    }
    let t = b.accuracy_roll(Player, 0).turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.accuracy_checks.len(), 1);
    assert_eq!(
        t.before.player.pp(movement) - t.after.player.pp(movement),
        1
    );
    Ok(())
}

#[test]
fn parental_bond_adds_one_strike_to_tackle() -> Result<()> {
    bond(PARENTAL_BOND, TACKLE, None, 2)
}

#[test]
fn early_bird_does_not_repeat_tackle() -> Result<()> {
    bond(EARLY_BIRD, TACKLE, None, 1)
}

#[test]
fn parental_bond_does_not_repeat_double_kick() -> Result<()> {
    bond(PARENTAL_BOND, DOUBLE_KICK, None, 2)
}

#[test]
fn early_bird_keeps_double_kick_at_two() -> Result<()> {
    bond(EARLY_BIRD, DOUBLE_KICK, None, 2)
}

#[test]
fn parental_bond_does_not_repeat_a_variable_move() -> Result<()> {
    bond(PARENTAL_BOND, ICICLE_SPEAR, Some(1), 3)
}

#[test]
fn early_bird_keeps_the_three_strikes() -> Result<()> {
    bond(EARLY_BIRD, ICICLE_SPEAR, Some(1), 3)
}
