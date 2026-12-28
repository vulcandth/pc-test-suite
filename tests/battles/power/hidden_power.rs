use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

fn power(side: Side, dvs: [u8; 6]) -> Result<(Battle, Turn)> {
    let user = mon(EEVEE, [HIDDEN_POWER])
        .ability(ability::RUN_AWAY)
        .dvs(dvs);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, HIDDEN_POWER, SPLASH)?;
    Ok((b, t))
}

// Bits 0 to 5 select odd DVs for HP, Attack, Defense, Speed, Special Attack and Special Defense.
// The non-Faithful rule uses floor(mask × 16 / 63) as the index from Fighting to Fairy.
fn parity(side: Side, mask: u8, expected: Type) -> Result<()> {
    let dvs = std::array::from_fn(|i| 14 + ((mask >> i) & 1));
    let (_battle, t) = power(side, dvs)?;
    assert_eq!(t.hits[0].move_type, expected);
    Ok(())
}

fn damage(side: Side, value: u8, type_factor: u32) -> Result<()> {
    let (_battle, t) = power(side, [value; 6])?;
    let offense = u32::from(t.before.active(side).sp_attack);
    let defense = u32::from(t.before.active(side.other()).sp_defense);
    let expected = (22 * 70 * offense / defense / 50 + 2) / type_factor;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn pixilate(side: Side, choice: Move, ability: Ability, expected: Type) -> Result<()> {
    let user = mon(SYLVEON, [choice]).ability(ability).dvs([14; 6]);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(t.hits[0].move_type, expected);
    Ok(())
}

// The user and the target have opposite DV parity in every slot.
fn transformed(side: Side, first: Move, value: u8, expected: Type) -> Result<()> {
    let user = mon(MEW, [TRANSFORM, DEFENSE_CURL, HIDDEN_POWER]).dvs([value; 6]);
    let target = mon(MEW, [SPLASH, HIDDEN_POWER]).dvs([29 - value; 6]);
    let mut b = battle(side, user, target)?;
    let first_turn = play(&mut b, side, first, SPLASH)?;
    assert_eq!(
        first_turn.after.active(side).transformed(),
        first == TRANSFORM
    );
    let t = play(&mut b, side, HIDDEN_POWER, SPLASH)?;
    assert_eq!(t.hits[0].move_type, expected);
    Ok(())
}

both_sides!(mask_00_selects_fighting, parity(0, types::FIGHTING));

both_sides!(mask_01_selects_fighting, parity(1, types::FIGHTING));

both_sides!(mask_02_selects_fighting, parity(2, types::FIGHTING));

both_sides!(mask_03_selects_fighting, parity(3, types::FIGHTING));

both_sides!(mask_04_selects_flying, parity(4, types::FLYING));

both_sides!(mask_05_selects_flying, parity(5, types::FLYING));

both_sides!(mask_06_selects_flying, parity(6, types::FLYING));

both_sides!(mask_07_selects_flying, parity(7, types::FLYING));

both_sides!(mask_08_selects_poison, parity(8, types::POISON));

both_sides!(mask_09_selects_poison, parity(9, types::POISON));

both_sides!(mask_10_selects_poison, parity(10, types::POISON));

both_sides!(mask_11_selects_poison, parity(11, types::POISON));

both_sides!(mask_12_selects_ground, parity(12, types::GROUND));

both_sides!(mask_13_selects_ground, parity(13, types::GROUND));

both_sides!(mask_14_selects_ground, parity(14, types::GROUND));

both_sides!(mask_15_selects_ground, parity(15, types::GROUND));

both_sides!(mask_16_selects_rock, parity(16, types::ROCK));

both_sides!(mask_17_selects_rock, parity(17, types::ROCK));

both_sides!(mask_18_selects_rock, parity(18, types::ROCK));

both_sides!(mask_19_selects_rock, parity(19, types::ROCK));

both_sides!(mask_20_selects_bug, parity(20, types::BUG));

both_sides!(mask_21_selects_bug, parity(21, types::BUG));

both_sides!(mask_22_selects_bug, parity(22, types::BUG));

both_sides!(mask_23_selects_bug, parity(23, types::BUG));

both_sides!(mask_24_selects_ghost, parity(24, types::GHOST));

both_sides!(mask_25_selects_ghost, parity(25, types::GHOST));

both_sides!(mask_26_selects_ghost, parity(26, types::GHOST));

both_sides!(mask_27_selects_ghost, parity(27, types::GHOST));

both_sides!(mask_28_selects_steel, parity(28, types::STEEL));

both_sides!(mask_29_selects_steel, parity(29, types::STEEL));

both_sides!(mask_30_selects_steel, parity(30, types::STEEL));

both_sides!(mask_31_selects_steel, parity(31, types::STEEL));

both_sides!(mask_32_selects_fire, parity(32, types::FIRE));

both_sides!(mask_33_selects_fire, parity(33, types::FIRE));

both_sides!(mask_34_selects_fire, parity(34, types::FIRE));

both_sides!(mask_35_selects_fire, parity(35, types::FIRE));

both_sides!(mask_36_selects_water, parity(36, types::WATER));

both_sides!(mask_37_selects_water, parity(37, types::WATER));

both_sides!(mask_38_selects_water, parity(38, types::WATER));

both_sides!(mask_39_selects_water, parity(39, types::WATER));

both_sides!(mask_40_selects_grass, parity(40, types::GRASS));

both_sides!(mask_41_selects_grass, parity(41, types::GRASS));

both_sides!(mask_42_selects_grass, parity(42, types::GRASS));

both_sides!(mask_43_selects_grass, parity(43, types::GRASS));

both_sides!(mask_44_selects_electric, parity(44, types::ELECTRIC));

both_sides!(mask_45_selects_electric, parity(45, types::ELECTRIC));

both_sides!(mask_46_selects_electric, parity(46, types::ELECTRIC));

both_sides!(mask_47_selects_electric, parity(47, types::ELECTRIC));

both_sides!(mask_48_selects_psychic, parity(48, types::PSYCHIC));

both_sides!(mask_49_selects_psychic, parity(49, types::PSYCHIC));

both_sides!(mask_50_selects_psychic, parity(50, types::PSYCHIC));

both_sides!(mask_51_selects_psychic, parity(51, types::PSYCHIC));

both_sides!(mask_52_selects_ice, parity(52, types::ICE));

both_sides!(mask_53_selects_ice, parity(53, types::ICE));

both_sides!(mask_54_selects_ice, parity(54, types::ICE));

both_sides!(mask_55_selects_ice, parity(55, types::ICE));

both_sides!(mask_56_selects_dragon, parity(56, types::DRAGON));

both_sides!(mask_57_selects_dragon, parity(57, types::DRAGON));

both_sides!(mask_58_selects_dragon, parity(58, types::DRAGON));

both_sides!(mask_59_selects_dragon, parity(59, types::DRAGON));

both_sides!(mask_60_selects_dark, parity(60, types::DARK));

both_sides!(mask_61_selects_dark, parity(61, types::DARK));

both_sides!(mask_62_selects_dark, parity(62, types::DARK));

both_sides!(mask_63_selects_fairy, parity(63, types::FAIRY));

both_sides!(minimum_dvs_give_the_resisted_fighting_hit, damage(0, 2));

both_sides!(all_even_dvs_give_the_resisted_fighting_hit, damage(14, 2));

both_sides!(low_odd_dvs_give_a_neutral_fairy_hit, damage(1, 1));

both_sides!(maximum_dvs_give_a_neutral_fairy_hit, damage(15, 1));

both_sides!(
    pixilate_keeps_hidden_power_fighting,
    pixilate(HIDDEN_POWER, ability::PIXILATE, types::FIGHTING)
);

both_sides!(
    cute_charm_keeps_hidden_power_fighting,
    pixilate(HIDDEN_POWER, ability::CUTE_CHARM, types::FIGHTING)
);

both_sides!(
    pixilate_changes_tackle_to_fairy,
    pixilate(TACKLE, ability::PIXILATE, types::FAIRY)
);

both_sides!(
    cute_charm_keeps_tackle_normal,
    pixilate(TACKLE, ability::CUTE_CHARM, types::NORMAL)
);

#[test]
#[ignore = "Hidden Power uses the copied DVs. See docs/regressions.md."]
fn player_even_dvs_keep_the_fighting_type_after_transform() -> Result<()> {
    transformed(Player, TRANSFORM, 14, types::FIGHTING)
}

#[test]
#[ignore = "Hidden Power uses the copied DVs. See docs/regressions.md."]
fn opponent_even_dvs_keep_the_fighting_type_after_transform() -> Result<()> {
    transformed(Opponent, TRANSFORM, 14, types::FIGHTING)
}

both_sides!(
    even_dvs_give_the_fighting_type_without_transform,
    transformed(DEFENSE_CURL, 14, types::FIGHTING)
);

#[test]
#[ignore = "Hidden Power uses the copied DVs. See docs/regressions.md."]
fn player_odd_dvs_keep_the_fairy_type_after_transform() -> Result<()> {
    transformed(Player, TRANSFORM, 15, types::FAIRY)
}

#[test]
#[ignore = "Hidden Power uses the copied DVs. See docs/regressions.md."]
fn opponent_odd_dvs_keep_the_fairy_type_after_transform() -> Result<()> {
    transformed(Opponent, TRANSFORM, 15, types::FAIRY)
}

both_sides!(
    odd_dvs_give_the_fairy_type_without_transform,
    transformed(DEFENSE_CURL, 15, types::FAIRY)
);
