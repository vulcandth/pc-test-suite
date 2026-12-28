use super::*;

// The limits for a roll from 0 to 23 are 1, 3, and 12.
// The game skips the roll when three independent bonuses guarantee a critical hit.
fn hit(ability: Ability, item: Item, attack: Move, roll: Option<u8>, critical: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(MURKROW, [attack]).ability(ability).item(item),
        mon(SNORLAX, [SPLASH]),
    )?;
    if let Some(value) = roll {
        b.roll_in(24, value);
    }
    let t = b.turn(attack, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    assert_eq!(t.messages.has("A critical hit!"), critical);
    Ok(())
}

use ability::{INSOMNIA, SUPER_LUCK};
use item::{NO_ITEM, SCOPE_LENS};

#[test]
fn zero_is_critical_without_a_bonus() -> Result<()> {
    hit(INSOMNIA, NO_ITEM, TACKLE, Some(0), true)
}

#[test]
fn one_is_ordinary_without_a_bonus() -> Result<()> {
    hit(INSOMNIA, NO_ITEM, TACKLE, Some(1), false)
}

#[test]
fn one_bonus_includes_roll_two() -> Result<()> {
    hit(INSOMNIA, NO_ITEM, SLASH, Some(2), true)
}

#[test]
fn one_bonus_excludes_roll_three() -> Result<()> {
    hit(INSOMNIA, NO_ITEM, SLASH, Some(3), false)
}

#[test]
fn an_item_and_a_move_include_roll_eleven() -> Result<()> {
    hit(INSOMNIA, SCOPE_LENS, SLASH, Some(11), true)
}

#[test]
fn an_item_and_a_move_exclude_roll_twelve() -> Result<()> {
    hit(INSOMNIA, SCOPE_LENS, SLASH, Some(12), false)
}

#[test]
fn an_ability_and_a_move_include_roll_eleven() -> Result<()> {
    hit(SUPER_LUCK, NO_ITEM, SLASH, Some(11), true)
}

#[test]
fn an_ability_and_a_move_exclude_roll_twelve() -> Result<()> {
    hit(SUPER_LUCK, NO_ITEM, SLASH, Some(12), false)
}

#[test]
fn an_ability_and_an_item_include_roll_eleven() -> Result<()> {
    hit(SUPER_LUCK, SCOPE_LENS, TACKLE, Some(11), true)
}

#[test]
fn an_ability_and_an_item_exclude_roll_twelve() -> Result<()> {
    hit(SUPER_LUCK, SCOPE_LENS, TACKLE, Some(12), false)
}

#[test]
fn three_bonuses_guarantee_a_critical_hit() -> Result<()> {
    hit(SUPER_LUCK, SCOPE_LENS, SLASH, None, true)
}

#[test]
fn a_different_move_removes_the_guarantee() -> Result<()> {
    hit(SUPER_LUCK, SCOPE_LENS, TACKLE, Some(23), false)
}

fn armor(ability: Ability, expected: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(GYARADOS, [FOCUS_ENERGY, SLASH]).ability(ability),
        mon(CUBONE, [SPLASH]).ability(ability::BATTLE_ARMOR),
    )?;
    b.turn(FOCUS_ENERGY, SPLASH)?;
    let t = b.turn(SLASH, SPLASH)?;
    assert_eq!(t.messages.has("A critical hit!"), expected);
    Ok(())
}

#[test]
fn mold_breaker_bypasses_battle_armor() -> Result<()> {
    armor(ability::MOLD_BREAKER, true)
}

#[test]
fn battle_armor_blocks_a_guaranteed_critical_hit_without_mold_breaker() -> Result<()> {
    armor(ability::MOXIE, false)
}

fn special(side: Side, stat: Stat, stage: i8, expected: u16) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [POWER_GEM]),
        mon(MEW, [SPLASH]).evs([0, 0, 0, 4, 0, 0]),
    )
    .stage(side, stat, stage)
    .start()?;
    let t = b.roll_in(24, 0).roll_in(16, 15).turn(POWER_GEM, SPLASH)?;
    t.messages.assert_has("A critical hit!");
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, expected);
    Ok(())
}

// Power Gem has 80 power. The two stats are 120. The critical multiplier is 3/2.
#[test]
fn a_special_critical_hit_ignores_a_special_attack_drop() -> Result<()> {
    special(Player, SpAttack, -2, 54)
}

#[test]
fn a_special_critical_hit_keeps_a_special_attack_boost() -> Result<()> {
    special(Player, SpAttack, 2, 107)
}

#[test]
fn a_special_critical_hit_ignores_a_special_defense_boost() -> Result<()> {
    special(Opponent, SpDefense, 2, 54)
}

#[test]
fn a_special_critical_hit_keeps_a_special_defense_drop() -> Result<()> {
    special(Opponent, SpDefense, -2, 107)
}
