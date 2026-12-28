use super::physical;
use crate::support::sides::{battle, both_sides, builder, play};
use pc_test_suite::prelude::*;

// Each range includes its last value. Check both ends of each interval.
fn tremor(side: Side, roll: u8, power: u32, level: u8) -> Result<()> {
    let user = mon(RAICHU, [MAGNITUDE]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, mon(EEVEE, [SPLASH]).level(70))?;
    b.rolls([roll]).roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, MAGNITUDE, SPLASH)?;
    t.messages.assert_contains(&format!("Magnitude {level}"));
    assert_eq!(u32::from(t.hits[0].damage()), physical(&t, side, power));
    Ok(())
}

fn accuracy(side: Side, roll: u8, hits: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [MAGNITUDE]), mon(EEVEE, [SPLASH]))
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll).roll_in(24, 23).rolls([128]);
    let t = play(&mut b, side, MAGNITUDE, SPLASH)?;
    assert_eq!(!t.hits.is_empty(), hits);
    if hits {
        t.messages.assert_contains("Magnitude 7");
        t.messages.assert_absent("missed");
    } else {
        t.messages.assert_order(&["Magnitude 7", "missed"]);
    }
    Ok(())
}

fn ability(side: Side, ability: Ability, message: &str) -> Result<()> {
    let user = mon(MEW, [MAGNITUDE]);
    let target = mon(KOFFING, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    b.accuracy_roll(side, 0).roll_in(24, 23).rolls([128]);
    let t = play(&mut b, side, MAGNITUDE, SPLASH)?;
    assert_eq!(t.hits.is_empty(), ability == ability::LEVITATE);
    t.messages.assert_order(&["Magnitude 7", message]);
    Ok(())
}

fn target(side: Side, species: Species, message: &str) -> Result<()> {
    let mut b = battle(side, mon(MEW, [MAGNITUDE]), mon(species, [SPLASH]))?;
    b.accuracy_roll(side, 0).roll_in(24, 23).rolls([128]);
    let t = play(&mut b, side, MAGNITUDE, SPLASH)?;
    assert_eq!(t.hits.is_empty(), species == PIDGEY);
    t.messages.assert_order(&["Magnitude 7", message]);
    Ok(())
}

fn underground(side: Side, response: Move, multiplier: u32) -> Result<()> {
    let user = mon(MEW, [MAGNITUDE]).item(item::LAGGING_TAIL);
    let target = mon(SQUIRTLE, [DIG, SPLASH]).level(70);
    let mut b = battle(side, user, target)?;
    b.accuracy_roll(side, 0)
        .roll_in(24, 23)
        .roll_in(16, 15)
        .rolls([128]);
    let t = play(&mut b, side, MAGNITUDE, response)?;
    assert_eq!(
        t.after_first.active(side.other()).underground(),
        response == DIG
    );
    t.messages.assert_contains("Magnitude 7");
    assert_eq!(
        u32::from(t.hits[0].damage()),
        multiplier * physical(&t, side, 70)
    );
    Ok(())
}

both_sides!(roll_0_gives_magnitude_4, tremor(0, 10, 4));

both_sides!(roll_13_gives_magnitude_4, tremor(13, 10, 4));

both_sides!(roll_14_gives_magnitude_5, tremor(14, 30, 5));

both_sides!(roll_38_gives_magnitude_5, tremor(38, 30, 5));

both_sides!(roll_39_gives_magnitude_6, tremor(39, 50, 6));

both_sides!(roll_89_gives_magnitude_6, tremor(89, 50, 6));

both_sides!(roll_90_gives_magnitude_7, tremor(90, 70, 7));

both_sides!(roll_166_gives_magnitude_7, tremor(166, 70, 7));

both_sides!(roll_167_gives_magnitude_8, tremor(167, 90, 8));

both_sides!(roll_217_gives_magnitude_8, tremor(217, 90, 8));

both_sides!(roll_218_gives_magnitude_9, tremor(218, 110, 9));

both_sides!(roll_242_gives_magnitude_9, tremor(242, 110, 9));

both_sides!(roll_243_gives_magnitude_10, tremor(243, 150, 10));

both_sides!(roll_255_gives_magnitude_10, tremor(255, 150, 10));

both_sides!(
    announces_the_level_before_the_miss_message,
    accuracy(75, false)
);

both_sides!(
    shows_the_level_when_accuracy_is_sufficient,
    accuracy(74, true)
);

both_sides!(
    shows_the_level_before_levitate,
    ability(ability::LEVITATE, "Levitate")
);

both_sides!(
    shows_the_level_before_super_effective_damage,
    ability(ability::STENCH, "super effective")
);

both_sides!(
    shows_the_level_before_flying_immunity,
    target(PIDGEY, "doesn't affect")
);

both_sides!(
    shows_the_level_before_grass_resistance,
    target(CHIKORITA, "not very effective")
);

both_sides!(doubles_damage_against_dig, underground(DIG, 2));

both_sides!(normal_damage_above_ground, underground(SPLASH, 1));
