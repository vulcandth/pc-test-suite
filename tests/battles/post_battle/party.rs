use super::*;
use item::{ANTIDOTE, POTION, REPEL};

// The game checks the last party slot first. Each success uses one item roll.
fn two(first: u8, second: u8, lead_item: Item, reserve_item: Item) -> Result<()> {
    let mut b = victory([collector(PICKUP, 50), collector(PICKUP, 10)])?;
    b.roll_in(10, first).roll_in(10, second);
    for roll in [first, second] {
        if roll == 0 {
            b.pickup_roll(70);
        }
    }
    b.finish()?;
    assert_eq!(b.reward_checks().len(), 2);
    assert_eq!(b.party(Player, 1)?.item, lead_item);
    assert_eq!(b.party(Player, 2)?.item, reserve_item);
    Ok(())
}

fn mixed(honey_roll: u8, pickup_roll: u8, expected: (Item, Item)) -> Result<()> {
    let mut b = victory([collector(HONEY_GATHER, 50), collector(PICKUP, 10)])?;
    b.roll_in(20, honey_roll).roll_in(10, pickup_roll);
    if pickup_roll == 0 {
        b.pickup_roll(70);
    }
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, expected.0);
    assert_eq!(b.party(Player, 2)?.item, expected.1);
    Ok(())
}

fn ability_option(ability: Ability, enabled: bool, expected: Item) -> Result<()> {
    let mut b = Battle::builder([lead(), collector(ability, 50)], target())
        .abilities(enabled)
        .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    if enabled {
        if ability == PICKUP {
            b.roll_in(10, 0).pickup_roll(70);
        } else {
            b.roll_in(20, 0);
        }
    }
    b.finish()?;
    assert_eq!(b.reward_checks().len(), usize::from(enabled));
    assert_eq!(b.party(Player, 2)?.item, expected);
    Ok(())
}

fn gain(mode: Experience, start: u8, expected_level: u8, expected_item: Item) -> Result<()> {
    let user = collector(PICKUP, start).xp_to_next(1);
    let mut b = Battle::builder(user, target())
        .wild()
        .experience(mode)
        .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.roll_in(10, 0).pickup_roll(70).finish()?;
    let holder = b.party(Player, 1)?;
    assert_eq!(holder.level, expected_level);
    assert_eq!(holder.item, expected_item);
    Ok(())
}

fn rightmost(active: Ability) -> Result<()> {
    let mut b = victory([
        lead(),
        collector(QUICK_FEET, 10),
        collector(PICKUP, 10).hp(0),
        egg(TEDDIURSA, [SCRATCH]).ability(PICKUP),
        collector(QUICK_FEET, 10),
        collector(active, 50),
    ])?;
    if active == HONEY_GATHER {
        b.roll_in(20, 0);
    }
    b.roll_in(10, 0).pickup_roll(70).finish()?;
    assert_eq!(b.party(Player, 3)?.item, POTION);
    assert_eq!(b.party(Player, 4)?.item, NO_ITEM);
    assert_eq!(
        b.party(Player, 6)?.item,
        if active == HONEY_GATHER {
            SWEET_HONEY
        } else {
            NO_ITEM
        }
    );
    let slots: Vec<_> = b.reward_checks().iter().map(|check| check.slot).collect();
    if active == HONEY_GATHER {
        assert_eq!(slots, [6, 3]);
    } else {
        assert_eq!(slots, [3]);
    }
    Ok(())
}

#[test]
fn the_game_can_select_a_common_or_rare_item_without_an_override() -> Result<()> {
    let mut b = victory(collector(PICKUP, 50))?;
    b.roll_in(10, 0).finish()?;
    let check = b.reward_checks()[0];
    let roll = check.pickup_roll.expect("item choice");
    assert!(roll < 100);
    assert_eq!(check.rare_byte.is_some(), roll < 2);
    assert_eq!(check.offered, Some(b.party(Player, 1)?.item));
    Ok(())
}

#[test]
fn the_game_can_select_its_own_rare_byte() -> Result<()> {
    let mut b = victory(collector(PICKUP, 50))?;
    b.roll_in(10, 0).pickup_roll(1).finish()?;
    let byte = b.reward_checks()[0].rare_byte.expect("rare byte");
    let expected = if byte < 128 {
        item::ETHER
    } else {
        item::LUCKY_EGG
    };
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}

#[test]
fn two_pickup_users_can_both_receive_items() -> Result<()> {
    two(0, 0, REPEL, POTION)
}

#[test]
fn two_pickup_users_can_both_miss() -> Result<()> {
    two(1, 1, NO_ITEM, NO_ITEM)
}

#[test]
fn only_the_lead_succeeds() -> Result<()> {
    two(1, 0, REPEL, NO_ITEM)
}

#[test]
fn only_the_reserve_succeeds() -> Result<()> {
    two(0, 1, NO_ITEM, POTION)
}

#[test]
fn honey_gather_and_pickup_can_both_succeed() -> Result<()> {
    mixed(4, 0, (SWEET_HONEY, POTION))
}

#[test]
fn honey_gather_and_pickup_can_both_miss() -> Result<()> {
    mixed(5, 1, (NO_ITEM, NO_ITEM))
}

#[test]
fn a_failed_pickup_does_not_cancel_honey_gather() -> Result<()> {
    mixed(4, 1, (SWEET_HONEY, NO_ITEM))
}

#[test]
fn a_failed_honey_check_does_not_cancel_pickup() -> Result<()> {
    mixed(5, 0, (NO_ITEM, POTION))
}

#[test]
fn the_option_permits_pickup() -> Result<()> {
    ability_option(PICKUP, true, REPEL)
}

#[test]
fn the_option_disables_pickup() -> Result<()> {
    ability_option(PICKUP, false, NO_ITEM)
}

#[test]
fn the_option_permits_honey_gather() -> Result<()> {
    ability_option(HONEY_GATHER, true, SWEET_HONEY)
}

#[test]
fn the_option_disables_honey_gather() -> Result<()> {
    ability_option(HONEY_GATHER, false, NO_ITEM)
}

#[test]
fn level_11_uses_the_next_reward_band() -> Result<()> {
    gain(Experience::Fixed, 10, 11, ANTIDOTE)
}

#[test]
fn level_10_remains_in_the_first_band() -> Result<()> {
    gain(Experience::Fixed, 9, 10, POTION)
}

#[test]
fn experience_off_preserves_the_level_10_reward() -> Result<()> {
    gain(Experience::Off, 10, 10, POTION)
}

#[test]
fn slot_six_and_a_fainted_reserve_can_both_collect() -> Result<()> {
    rightmost(HONEY_GATHER)
}

#[test]
fn quick_feet_in_slot_six_does_not_collect() -> Result<()> {
    rightmost(QUICK_FEET)
}
