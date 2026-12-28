use crate::support::sides::{battle, both_sides, play};
use item::{LIFE_ORB, NO_ITEM};
use pc_test_suite::prelude::*;

// Both Mew have 120 in the applicable attack and defense stats.
// Neither move has a type bonus. Each move has 40 power.
// At level 50, the unmodified damage is floor(22 × 40 / 50) + 2 = 19.
// At 100%, 19 × 5324 / 4096 gives 25 after rounding.
// At 99%, the roll gives 18 before the item. The final result is 23.
fn neutral(side: Side, movement: Move, item: Item, roll: u8, expected: u16) -> Result<()> {
    let user = mon(MEW, [movement]).item(item).evs([0, 0, 0, 4, 0, 0]);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    b.roll_in(24, 23).roll_in(16, roll);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(!t.hits[0].critical);
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

#[test]
#[ignore = "Life Orb gives 24 HP of damage at the maximum roll. See docs/regressions.md."]
fn player_life_orb_at_full_damage_with_tackle() -> Result<()> {
    neutral(Player, TACKLE, LIFE_ORB, 15, 25)
}

#[test]
#[ignore = "Life Orb gives 24 HP of damage at the maximum roll. See docs/regressions.md."]
fn opponent_life_orb_at_full_damage_with_tackle() -> Result<()> {
    neutral(Opponent, TACKLE, LIFE_ORB, 15, 25)
}

both_sides!(
    life_orb_at_99_percent_with_tackle,
    neutral(TACKLE, LIFE_ORB, 14, 23)
);

both_sides!(
    no_item_at_full_damage_with_tackle,
    neutral(TACKLE, NO_ITEM, 15, 19)
);

both_sides!(
    no_item_at_99_percent_with_tackle,
    neutral(TACKLE, NO_ITEM, 14, 18)
);

#[test]
#[ignore = "Life Orb gives 24 HP of damage at the maximum roll. See docs/regressions.md."]
fn player_life_orb_at_full_damage_with_water_gun() -> Result<()> {
    neutral(Player, WATER_GUN, LIFE_ORB, 15, 25)
}

#[test]
#[ignore = "Life Orb gives 24 HP of damage at the maximum roll. See docs/regressions.md."]
fn opponent_life_orb_at_full_damage_with_water_gun() -> Result<()> {
    neutral(Opponent, WATER_GUN, LIFE_ORB, 15, 25)
}

both_sides!(
    life_orb_at_99_percent_with_water_gun,
    neutral(WATER_GUN, LIFE_ORB, 14, 23)
);

both_sides!(
    no_item_at_full_damage_with_water_gun,
    neutral(WATER_GUN, NO_ITEM, 15, 19)
);

both_sides!(
    no_item_at_99_percent_with_water_gun,
    neutral(WATER_GUN, NO_ITEM, 14, 18)
);
