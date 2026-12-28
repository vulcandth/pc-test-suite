use super::*;

// Use the same check for moves that restore half of the maximum HP in clear weather.
fn restore(
    side: Side,
    movement: Move,
    species: Species,
    initial: u16,
    expected: u16,
) -> Result<()> {
    let user = mon(species, [movement]).hp(initial);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]).level(5))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    let after = t.after_first.active(side);
    assert_eq!(after.hp, expected);
    assert_eq!(after.pp(movement), t.before.active(side).pp(movement) - 1);
    assert_eq!(t.messages.contains("regained health!"), expected > initial);
    assert_eq!(t.messages.contains("HP is full!"), initial == after.max_hp);
    assert_eq!(b.party(side, 1)?.hp, expected);
    Ok(())
}

macro_rules! healing {
    ($name:ident, $movement:ident) => {
        mod $name {
            use super::*;

            both_sides!(even_maximum, restore($movement, EEVEE, 1, 66));
            both_sides!(odd_maximum_rounds_down, restore($movement, MEW, 1, 88));
            both_sides!(restores_the_last_hp, restore($movement, MEW, 174, 175));
            both_sides!(fails_at_full_hp, restore($movement, MEW, 175, 175));
            both_sides!(
                stops_at_a_maximum_above_255,
                restore($movement, BLISSEY, 270, 330)
            );
            both_sides!(
                works_with_255_hp_missing,
                restore($movement, BLISSEY, 75, 240)
            );
            both_sides!(
                works_with_256_hp_missing,
                restore($movement, BLISSEY, 74, 239)
            );
        }
    };
}

healing!(recover, RECOVER);
healing!(fresh_snack, FRESH_SNACK);
healing!(healinglight, HEALINGLIGHT);
healing!(roost, ROOST);
