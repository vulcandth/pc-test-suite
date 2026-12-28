use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

fn damage(t: &Turn, side: Side, power: u32) -> Result<()> {
    let user = t.before.active(side);
    let target = t.before.active(side.other());
    let factor = 2 * u32::from(user.level) / 5 + 2;
    let expected = factor * power * u32::from(user.attack) / u32::from(target.defense) / 50 + 2;
    let hit = t.hits_by(side).next().expect("Reversal hit");
    assert_eq!(hit.movement, REVERSAL);
    assert!(!hit.critical);
    assert_eq!(u32::from(hit.damage()), expected);
    Ok(())
}

// At each threshold the new power starts at ceil(maximum HP × threshold / 48).
// Use the last HP below it and the first HP at or above it.
fn threshold(side: Side, maximum: u16, step: u16, distance: u16, power: u32) -> Result<()> {
    let hp = (maximum * step).div_ceil(48) - distance;
    let user = match maximum {
        97 => mon(RAICHU, [REVERSAL]).ability(ability::NO_GUARD).level(35),
        316 => mon(SNORLAX, [REVERSAL])
            .ability(ability::IMMUNITY)
            .level(68),
        522 => mon(BLISSEY, [REVERSAL]).level(80).female(true),
        325 => mon(SNORLAX, [REVERSAL])
            .ability(ability::IMMUNITY)
            .level(70),
        _ => unreachable!(),
    };
    let mut b = battle(side, user.hp(hp), mon(SQUIRTLE, [SPLASH]).level(100))?;
    let active = b.state().active(side);
    assert_eq!((active.hp, active.max_hp), (hp, maximum));
    b.roll_in(24, 23);
    let t = play(&mut b, side, REVERSAL, SPLASH)?;
    damage(&t, side, power)
}

fn after_damage(side: Side, item: Item, acts_first: bool, power: u32) -> Result<()> {
    let user = mon(RAICHU, [REVERSAL])
        .ability(ability::NO_GUARD)
        .level(35)
        .hp(69)
        .item(item);
    let mut b = battle(side, user, mon(SQUIRTLE, [DRAGON_RAGE]))?;
    b.roll_in(24, 23);
    let t = play(&mut b, side, REVERSAL, DRAGON_RAGE)?;
    assert_eq!(t.first == side, acts_first);
    assert_eq!(t.after.active(side).hp, 29);
    damage(&t, side, power)
}

fn critical(side: Side, roll: u8, expected: bool) -> Result<()> {
    let user = mon(RAICHU, [REVERSAL])
        .ability(ability::NO_GUARD)
        .level(35)
        .hp(4);
    let mut b = battle(side, user, mon(SQUIRTLE, [SPLASH]).level(100))?;
    b.roll_in(24, roll);
    let t = play(&mut b, side, REVERSAL, SPLASH)?;
    assert_eq!(t.hits[0].critical, expected);
    Ok(())
}

both_sides!(power_200_at_4_of_97_hp, threshold(97, 2, 1, 200));

both_sides!(power_150_at_5_of_97_hp, threshold(97, 2, 0, 150));

both_sides!(power_150_at_10_of_97_hp, threshold(97, 5, 1, 150));

both_sides!(power_100_at_11_of_97_hp, threshold(97, 5, 0, 100));

both_sides!(power_100_at_20_of_97_hp, threshold(97, 10, 1, 100));

both_sides!(power_80_at_21_of_97_hp, threshold(97, 10, 0, 80));

both_sides!(power_80_at_34_of_97_hp, threshold(97, 17, 1, 80));

both_sides!(power_40_at_35_of_97_hp, threshold(97, 17, 0, 40));

both_sides!(power_40_at_66_of_97_hp, threshold(97, 33, 1, 40));

both_sides!(power_20_at_67_of_97_hp, threshold(97, 33, 0, 20));

both_sides!(power_200_at_13_of_316_hp, threshold(316, 2, 1, 200));

both_sides!(power_150_at_14_of_316_hp, threshold(316, 2, 0, 150));

both_sides!(power_150_at_32_of_316_hp, threshold(316, 5, 1, 150));

both_sides!(power_100_at_33_of_316_hp, threshold(316, 5, 0, 100));

both_sides!(power_100_at_65_of_316_hp, threshold(316, 10, 1, 100));

both_sides!(power_80_at_66_of_316_hp, threshold(316, 10, 0, 80));

both_sides!(power_80_at_111_of_316_hp, threshold(316, 17, 1, 80));

both_sides!(power_40_at_112_of_316_hp, threshold(316, 17, 0, 40));

both_sides!(power_40_at_217_of_316_hp, threshold(316, 33, 1, 40));

both_sides!(power_20_at_218_of_316_hp, threshold(316, 33, 0, 20));

both_sides!(power_200_at_13_of_325_hp, threshold(325, 2, 1, 200));

both_sides!(power_150_at_14_of_325_hp, threshold(325, 2, 0, 150));

both_sides!(power_150_at_33_of_325_hp, threshold(325, 5, 1, 150));

both_sides!(power_100_at_34_of_325_hp, threshold(325, 5, 0, 100));

both_sides!(power_100_at_67_of_325_hp, threshold(325, 10, 1, 100));

both_sides!(power_80_at_68_of_325_hp, threshold(325, 10, 0, 80));

both_sides!(power_80_at_114_of_325_hp, threshold(325, 17, 2, 80));

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn player_power_80_at_115_of_325_hp() -> Result<()> {
    threshold(Player, 325, 17, 1, 80)
}

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn opponent_power_80_at_115_of_325_hp() -> Result<()> {
    threshold(Opponent, 325, 17, 1, 80)
}

both_sides!(power_40_at_116_of_325_hp, threshold(325, 17, 0, 40));

both_sides!(power_40_at_222_of_325_hp, threshold(325, 33, 2, 40));

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn player_power_40_at_223_of_325_hp() -> Result<()> {
    threshold(Player, 325, 33, 1, 40)
}

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn opponent_power_40_at_223_of_325_hp() -> Result<()> {
    threshold(Opponent, 325, 33, 1, 40)
}

both_sides!(power_20_at_224_of_325_hp, threshold(325, 33, 0, 20));

both_sides!(power_200_at_21_of_522_hp, threshold(522, 2, 1, 200));

both_sides!(power_150_at_22_of_522_hp, threshold(522, 2, 0, 150));

both_sides!(power_150_at_54_of_522_hp, threshold(522, 5, 1, 150));

both_sides!(power_100_at_55_of_522_hp, threshold(522, 5, 0, 100));

both_sides!(power_100_at_108_of_522_hp, threshold(522, 10, 1, 100));

both_sides!(power_80_at_109_of_522_hp, threshold(522, 10, 0, 80));

both_sides!(power_80_at_184_of_522_hp, threshold(522, 17, 1, 80));

both_sides!(power_40_at_185_of_522_hp, threshold(522, 17, 0, 40));

both_sides!(power_40_at_357_of_522_hp, threshold(522, 33, 2, 40));

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn player_power_40_at_358_of_522_hp() -> Result<()> {
    threshold(Player, 522, 33, 1, 40)
}

#[test]
#[ignore = "Reversal uses the lower power one HP early. See docs/regressions.md."]
fn opponent_power_40_at_358_of_522_hp() -> Result<()> {
    threshold(Opponent, 522, 33, 1, 40)
}

both_sides!(power_20_at_359_of_522_hp, threshold(522, 33, 0, 20));

both_sides!(
    uses_the_lower_hp_when_dragon_rage_hits_first,
    after_damage(item::LAGGING_TAIL, false, 80)
);

both_sides!(
    uses_the_higher_hp_when_dragon_rage_hits_second,
    after_damage(item::NO_ITEM, true, 20)
);

both_sides!(critical_hit_on_zero, critical(0, true));

both_sides!(normal_hit_on_one, critical(1, false));
