use super::*;
use ability::{GLUTTONY, IMMUNITY, SHED_SKIN, UNNERVE};
use item::{APICOT_BERRY, GANLON_BERRY, LIECHI_BERRY, PETAYA_BERRY, SALAC_BERRY};

// Snorlax has 235 HP. Dragon Rage takes it to the specified HP on the first hit.
fn threshold(
    side: Side,
    berry: Item,
    stat: Stat,
    ability: Ability,
    hp: u16,
    foe: Ability,
    eats: bool,
) -> Result<()> {
    let user = mon(SNORLAX, [SPLASH])
        .hp(hp + 40)
        .item(berry)
        .ability(ability);
    let other = mon(EKANS, [DRAGON_RAGE]).ability(foe);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    let target = t.after.active(side);
    assert_eq!(target.max_hp, 235);
    assert_eq!(target.hp, hp);
    assert_eq!(stages(target), STATS.map(|s| i8::from(s == stat && eats)));
    held(&b, side, if eats { NO_ITEM } else { berry })
}

fn near_limit(side: Side, berry: Item, stat: Stat, initial: i8, expected: i8) -> Result<()> {
    let user = mon(SNORLAX, [SPLASH]).hp(98).item(berry).ability(IMMUNITY);
    let mut b = builder(side, user, mon(MEW, [DRAGON_RAGE]))
        .stage(side, stat, initial)
        .start()?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.active(side).stage(stat), expected);
    held(&b, side, NO_ITEM)
}

macro_rules! pinch {
    ($name:ident, $item:ident, $stat:ident) => {
        mod $name {
            use super::*;
            both_sides!(
                eats_at_a_quarter,
                threshold($item, $stat, IMMUNITY, 58, SHED_SKIN, true)
            );
            both_sides!(
                keeps_one_above_a_quarter,
                threshold($item, $stat, IMMUNITY, 59, SHED_SKIN, false)
            );
            both_sides!(
                gluttony_eats_at_half,
                threshold($item, $stat, GLUTTONY, 117, SHED_SKIN, true)
            );
            both_sides!(
                gluttony_keeps_one_above_half,
                threshold($item, $stat, GLUTTONY, 118, SHED_SKIN, false)
            );
            both_sides!(
                unnerve_stops_the_boost,
                threshold($item, $stat, IMMUNITY, 58, UNNERVE, false)
            );
            both_sides!(
                unnerve_stops_gluttony,
                threshold($item, $stat, GLUTTONY, 117, UNNERVE, false)
            );
            both_sides!(
                minus_six_becomes_minus_five,
                near_limit($item, $stat, -6, -5)
            );
            both_sides!(plus_five_becomes_plus_six, near_limit($item, $stat, 5, 6));
        }
    };
}

pinch!(liechi, LIECHI_BERRY, Attack);
pinch!(ganlon, GANLON_BERRY, Defense);
pinch!(salac, SALAC_BERRY, Speed);
pinch!(petaya, PETAYA_BERRY, SpAttack);
pinch!(apicot, APICOT_BERRY, SpDefense);
