use crate::support::sides::{battle, both_sides, play};
use item::{LEEK, LIGHT_BALL, LUCKY_PUNCH, THICK_CLUB};
use pc_test_suite::prelude::*;

// Switch the target to the same defender for the original and the copy.
// This keeps the attacker at level 50 and removes type and ability differences.
fn hit(
    side: Side,
    species: Species,
    item: Item,
    copied: bool,
    movement: Move,
    crit_roll: u8,
) -> Result<(Battle, Turn)> {
    let model = mon(species, [SPLASH, movement]);
    let holder = if copied {
        mon(MEW, [TRANSFORM])
    } else {
        model.clone()
    };
    let mut b = battle(side, holder.item(item), [model, mon(MEW, [SPLASH])])?;
    let begin = if copied { TRANSFORM } else { SPLASH };
    let first = play(&mut b, side, begin, SPLASH)?;
    assert_eq!(first.after.active(side).transformed(), copied);
    b.roll_in(24, crit_roll).roll_in(16, 15);
    let t = play(&mut b, side, movement, switch(2))?;
    assert_eq!(t.after_first.active(side.other()).slot, 2);
    Ok((b, t))
}

fn damage(
    side: Side,
    species: Species,
    item: Item,
    copied: bool,
    movement: Move,
    factor: u32,
) -> Result<()> {
    let (_battle, t) = hit(side, species, item, copied, movement, 23)?;
    let user = t.before.active(side);
    let target = t.after_first.active(side.other());
    let (power, offense, defense) = match movement {
        HEADBUTT => (70, user.attack, target.defense),
        SWIFT => (60, user.sp_attack, target.sp_defense),
        _ => unreachable!(),
    };
    let expected = 22 * power * factor * u32::from(offense) / u32::from(defense) / 50 + 2;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn critical(side: Side, species: Species, item: Item, copied: bool, expected: bool) -> Result<()> {
    let (_battle, t) = hit(side, species, item, copied, HEADBUTT, 11)?;
    assert_eq!(t.hits[0].critical, expected);
    Ok(())
}

both_sides!(
    light_ball_boosts_headbutt_for_pikachu,
    damage(PIKACHU, LIGHT_BALL, false, HEADBUTT, 2)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_light_ball_does_not_boost_headbutt_for_mew_as_pikachu() -> Result<()> {
    damage(Player, PIKACHU, LIGHT_BALL, true, HEADBUTT, 1)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_light_ball_does_not_boost_headbutt_for_mew_as_pikachu() -> Result<()> {
    damage(Opponent, PIKACHU, LIGHT_BALL, true, HEADBUTT, 1)
}

both_sides!(
    light_ball_boosts_swift_for_pikachu,
    damage(PIKACHU, LIGHT_BALL, false, SWIFT, 2)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_light_ball_does_not_boost_swift_for_mew_as_pikachu() -> Result<()> {
    damage(Player, PIKACHU, LIGHT_BALL, true, SWIFT, 1)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_light_ball_does_not_boost_swift_for_mew_as_pikachu() -> Result<()> {
    damage(Opponent, PIKACHU, LIGHT_BALL, true, SWIFT, 1)
}

both_sides!(
    thick_club_boosts_headbutt_for_cubone,
    damage(CUBONE, THICK_CLUB, false, HEADBUTT, 2)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_thick_club_does_not_boost_headbutt_for_mew_as_cubone() -> Result<()> {
    damage(Player, CUBONE, THICK_CLUB, true, HEADBUTT, 1)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_thick_club_does_not_boost_headbutt_for_mew_as_cubone() -> Result<()> {
    damage(Opponent, CUBONE, THICK_CLUB, true, HEADBUTT, 1)
}

both_sides!(
    thick_club_does_not_boost_swift_for_cubone,
    damage(CUBONE, THICK_CLUB, false, SWIFT, 1)
);

both_sides!(
    thick_club_does_not_boost_swift_for_mew_as_cubone,
    damage(CUBONE, THICK_CLUB, true, SWIFT, 1)
);

both_sides!(
    thick_club_boosts_headbutt_for_marowak,
    damage(MAROWAK, THICK_CLUB, false, HEADBUTT, 2)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_thick_club_does_not_boost_headbutt_for_mew_as_marowak() -> Result<()> {
    damage(Player, MAROWAK, THICK_CLUB, true, HEADBUTT, 1)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_thick_club_does_not_boost_headbutt_for_mew_as_marowak() -> Result<()> {
    damage(Opponent, MAROWAK, THICK_CLUB, true, HEADBUTT, 1)
}

both_sides!(
    thick_club_does_not_boost_swift_for_marowak,
    damage(MAROWAK, THICK_CLUB, false, SWIFT, 1)
);

both_sides!(
    thick_club_does_not_boost_swift_for_mew_as_marowak,
    damage(MAROWAK, THICK_CLUB, true, SWIFT, 1)
);

both_sides!(
    leek_gives_a_critical_hit_for_farfetchd,
    critical(FARFETCH_D, LEEK, false, true)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd() -> Result<()> {
    critical(Player, FARFETCH_D, LEEK, true, false)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd() -> Result<()> {
    critical(Opponent, FARFETCH_D, LEEK, true, false)
}

both_sides!(
    leek_gives_a_critical_hit_for_sirfetchd,
    critical(SIRFETCH_D, LEEK, false, true)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd() -> Result<()> {
    critical(Player, SIRFETCH_D, LEEK, true, false)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd() -> Result<()> {
    critical(Opponent, SIRFETCH_D, LEEK, true, false)
}

both_sides!(
    lucky_punch_gives_a_critical_hit_for_chansey,
    critical(CHANSEY, LUCKY_PUNCH, false, true)
);

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn player_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey() -> Result<()> {
    critical(Player, CHANSEY, LUCKY_PUNCH, true, false)
}

#[test]
#[ignore = "The game applies the item to the copied species. See docs/regressions.md."]
fn opponent_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey() -> Result<()> {
    critical(Opponent, CHANSEY, LUCKY_PUNCH, true, false)
}
