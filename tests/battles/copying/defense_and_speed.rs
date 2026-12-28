use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

use item::{EVIOLITE, METAL_POWDER, NO_ITEM, QUICK_POWDER};

// Neither 40-power move has a type bonus against the copied Fighting type.
// Use the copied stats and the original holder's eligibility for the item.
fn defense(
    side: Side,
    original: Species,
    copied: Species,
    item: Item,
    movement: Move,
    boosted: bool,
) -> Result<()> {
    let user = mon(original, [TRANSFORM]).item(item);
    let target = mon(copied, [SPLASH, movement]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, target)?;
    let first = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(first.after.active(side).species, copied);
    assert_eq!(b.party(side, 1)?.species, original);
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, SPLASH, movement)?;
    let attacker = t.before.active(side.other());
    let holder = t.before.active(side);
    let (offense, defense) = match movement {
        TACKLE => (attacker.attack, holder.defense),
        WATER_GUN => (attacker.sp_attack, holder.sp_defense),
        _ => unreachable!(),
    };
    let defense = if boosted { defense * 3 / 2 } else { defense };
    let expected = 22 * 40 * u32::from(offense) / u32::from(defense) / 50 + 2;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn speed(side: Side, original: Species, copy: bool, factor: u16) -> Result<()> {
    // Mew acts first. Ditto knows only Transform in both setups.
    let ditto = mon(DITTO, [TRANSFORM]).ability(ability::LIMBER);
    let mew = mon(MEW, [TRANSFORM, DEFENSE_CURL]).level(60);
    let (user, other) = if original == DITTO {
        (ditto, mew)
    } else {
        (mew, ditto)
    };
    let mut b = battle(side, user.item(QUICK_POWDER), other)?;
    if copy {
        let choice = if original == DITTO {
            DEFENSE_CURL
        } else {
            TRANSFORM
        };
        let t = play(&mut b, side, TRANSFORM, choice)?;
        assert!(t.after.active(side).transformed());
    }
    let value = b.state().active(side).speed;
    assert_eq!(b.effective_speed(side)?, value * factor);
    Ok(())
}

both_sides!(
    eviolite_reduces_physical_damage_to_eevee_as_machamp,
    defense(EEVEE, MACHAMP, EVIOLITE, TACKLE, true)
);

both_sides!(
    eviolite_does_not_reduce_physical_damage_to_ditto_as_machop,
    defense(DITTO, MACHOP, EVIOLITE, TACKLE, false)
);

both_sides!(
    eviolite_reduces_physical_damage_to_eevee_as_machop,
    defense(EEVEE, MACHOP, EVIOLITE, TACKLE, true)
);

both_sides!(
    eviolite_does_not_reduce_physical_damage_to_ditto_as_machamp,
    defense(DITTO, MACHAMP, EVIOLITE, TACKLE, false)
);

both_sides!(
    metal_powder_reduces_physical_damage_to_ditto_as_machop,
    defense(DITTO, MACHOP, METAL_POWDER, TACKLE, true)
);

both_sides!(
    metal_powder_does_not_reduce_physical_damage_to_mew_as_machop,
    defense(MEW, MACHOP, METAL_POWDER, TACKLE, false)
);

both_sides!(
    no_physical_defense_bonus_without_an_item,
    defense(EEVEE, MACHAMP, NO_ITEM, TACKLE, false)
);

both_sides!(
    eviolite_reduces_special_damage_to_eevee_as_machamp,
    defense(EEVEE, MACHAMP, EVIOLITE, WATER_GUN, true)
);

both_sides!(
    eviolite_does_not_reduce_special_damage_to_ditto_as_machop,
    defense(DITTO, MACHOP, EVIOLITE, WATER_GUN, false)
);

both_sides!(
    eviolite_reduces_special_damage_to_eevee_as_machop,
    defense(EEVEE, MACHOP, EVIOLITE, WATER_GUN, true)
);

both_sides!(
    eviolite_does_not_reduce_special_damage_to_ditto_as_machamp,
    defense(DITTO, MACHAMP, EVIOLITE, WATER_GUN, false)
);

both_sides!(
    metal_powder_does_not_reduce_special_damage_to_ditto_as_machop,
    defense(DITTO, MACHOP, METAL_POWDER, WATER_GUN, false)
);

both_sides!(
    metal_powder_does_not_reduce_special_damage_to_mew_as_machop,
    defense(MEW, MACHOP, METAL_POWDER, WATER_GUN, false)
);

both_sides!(
    no_special_defense_bonus_without_an_item,
    defense(EEVEE, MACHAMP, NO_ITEM, WATER_GUN, false)
);

both_sides!(
    quick_powder_doubles_dittos_speed_before_the_copy,
    speed(DITTO, false, 2)
);

both_sides!(
    quick_powder_stops_after_ditto_copies_mew,
    speed(DITTO, true, 1)
);

both_sides!(
    quick_powder_does_not_apply_to_mew_before_the_copy,
    speed(MEW, false, 1)
);

#[test]
#[ignore = "The two sources disagree on Quick Powder after Transform. See docs/regressions.md."]
fn player_quick_powder_does_not_apply_to_mew_as_ditto() -> Result<()> {
    speed(Player, MEW, true, 1)
}

#[test]
#[ignore = "The two sources disagree on Quick Powder after Transform. See docs/regressions.md."]
fn opponent_quick_powder_does_not_apply_to_mew_as_ditto() -> Result<()> {
    speed(Opponent, MEW, true, 1)
}
