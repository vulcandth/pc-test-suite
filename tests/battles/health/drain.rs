use super::*;
use ability::{CLEAR_BODY, LIQUID_OOZE};
use item::{BIG_ROOT, NO_ITEM};

// The target has less HP than the attack can remove. Use only the actual loss.
fn last_hp(
    side: Side,
    movement: Move,
    item: Item,
    ability: Ability,
    hp: u16,
    expected: u16,
) -> Result<()> {
    let user = mon(MEW, [movement]).level(75).hp(80).item(item);
    let other = mon(TENTACOOL, [SPLASH]).level(25).hp(hp).ability(ability);
    let mut b = battle(side, user, sleep_if_needed(other, movement))?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits[0].damage(), hp);
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(t.after.active(side).hp, expected);
    assert_eq!(t.after.active(side).item, item);
    Ok(())
}

fn full(side: Side, movement: Move, ability: Ability, loss: u16) -> Result<()> {
    let user = mon(MEW, [movement]).level(75);
    let other = mon(TENTACOOL, [SPLASH]).level(25).hp(20).ability(ability);
    let mut b = battle(side, user, sleep_if_needed(other, movement))?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 20);
    let after = t.after.active(side);
    assert_eq!(after.max_hp - after.hp, loss);
    Ok(())
}

// Each row gives the HP recovery for a 20 HP hit, without and with Big Root.
macro_rules! drain {
    ($name:ident, $attack:ident, $ordinary:expr, $root:expr) => {
        mod $name {
            use super::*;

            both_sides!(
                last_hp_restores_one,
                last_hp($attack, NO_ITEM, CLEAR_BODY, 1, 81)
            );
            both_sides!(
                last_hp_costs_one_with_ooze,
                last_hp($attack, NO_ITEM, LIQUID_OOZE, 1, 79)
            );
            both_sides!(
                last_twenty_hp_restore_health,
                last_hp($attack, NO_ITEM, CLEAR_BODY, 20, 80 + $ordinary)
            );
            both_sides!(
                last_twenty_hp_cost_health_with_ooze,
                last_hp($attack, NO_ITEM, LIQUID_OOZE, 20, 80 - $ordinary)
            );
            both_sides!(
                big_root_increases_recovery,
                last_hp($attack, BIG_ROOT, CLEAR_BODY, 20, 80 + $root)
            );
            both_sides!(
                big_root_increases_ooze_damage,
                last_hp($attack, BIG_ROOT, LIQUID_OOZE, 20, 80 - $root)
            );
            both_sides!(a_full_user_keeps_its_hp, full($attack, CLEAR_BODY, 0));
            both_sides!(
                ooze_hurts_a_user_at_full_hp,
                full($attack, LIQUID_OOZE, $ordinary)
            );
        }
    };
}

drain!(absorb, ABSORB, 10, 13);
drain!(mega_drain, MEGA_DRAIN, 10, 13);
drain!(giga_drain, GIGA_DRAIN, 10, 13);
drain!(drain_punch, DRAIN_PUNCH, 10, 13);
drain!(leech_life, LEECH_LIFE, 10, 13);
drain!(draining_kiss, DRAINING_KISS, 15, 19);
drain!(dream_eater, DREAM_EATER, 10, 13);
