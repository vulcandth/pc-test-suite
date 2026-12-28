use super::*;
use crate::support::pockets::pocket_cases;
use item::{ANTIDOTE, GREAT_BALL, LEFTOVERS, LUCKY_EGG, METAL_COAT, POKE_BALL, POTION, REPEL};

#[derive(Clone, Copy)]
enum Source {
    Common(u8),
    Rare,
    Honey,
}
use Source::*;

fn collect(source: Source, own: Item, stock: Vec<(Item, u8)>) -> Result<Battle> {
    let holder = match source {
        Common(level) => collector(PICKUP, level),
        Rare => collector(PICKUP, 50),
        Honey => collector(HONEY_GATHER, 50),
    };
    let mut b = Battle::builder([lead(), holder.item(own)], target())
        .bag(stock)
        .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    match source {
        Common(_) => b.roll_in(10, 0).pickup_roll(70),
        Rare => b.roll_in(10, 0).pickup_roll(1).rare_pickup_byte(128),
        Honey => b.roll_in(20, 0),
    };
    b.finish()?;
    Ok(b)
}

fn pocket(
    source: Source,
    item: Item,
    filler: Item,
    slots: usize,
    last: u8,
    success: bool,
) -> Result<()> {
    let mut stock = vec![(filler, 99); slots];
    if last != 0 {
        stock.push((item, last));
    }
    let b = collect(source, METAL_COAT, stock)?;
    assert_eq!(b.reward_checks()[0].offered, Some(item));
    assert_eq!(b.party(Player, 2)?.item, METAL_COAT);
    assert_eq!(b.quantity(item)?, u16::from(last) + u16::from(success));
    assert_eq!(usize::from(b.quantity(filler)?), 99 * slots);
    assert_eq!(b.messages().contains("picked up "), success);
    Ok(())
}

pocket_cases!(honey, pocket(Honey), SWEET_HONEY, LEFTOVERS, 75);
pocket_cases!(general, pocket(Common(50)), REPEL, LEFTOVERS, 75);
pocket_cases!(medicine, pocket(Common(1)), POTION, ANTIDOTE, 37);
pocket_cases!(balls, pocket(Common(31)), GREAT_BALL, POKE_BALL, 25);
pocket_cases!(rare, pocket(Rare), LUCKY_EGG, LEFTOVERS, 75);

fn full(source: Source, item: Item, filler: Item, capacity: usize) -> Result<()> {
    let b = collect(source, NO_ITEM, vec![(filler, 99); capacity])?;
    assert_eq!(b.party(Player, 2)?.item, item);
    assert_eq!(b.quantity(item)?, 0);
    assert_eq!(usize::from(b.quantity(filler)?), capacity * 99);
    b.messages().assert_contains("picked up ");
    Ok(())
}

#[test]
fn full_item_pocket_permits_honey_in_an_empty_slot() -> Result<()> {
    full(Honey, SWEET_HONEY, LEFTOVERS, 75)
}

#[test]
fn full_item_pocket_permits_a_rare_reward_in_an_empty_slot() -> Result<()> {
    full(Rare, LUCKY_EGG, LEFTOVERS, 75)
}

#[test]
fn full_medicine_pocket_permits_a_potion_in_an_empty_slot() -> Result<()> {
    full(Common(1), POTION, ANTIDOTE, 37)
}

#[test]
fn full_ball_pocket_permits_a_great_ball_in_an_empty_slot() -> Result<()> {
    full(Common(31), GREAT_BALL, POKE_BALL, 25)
}

#[test]
fn a_full_medicine_pocket_leaves_room_for_a_great_ball() -> Result<()> {
    let b = collect(Common(31), METAL_COAT, vec![(ANTIDOTE, 99); 37])?;
    assert_eq!(b.party(Player, 2)?.item, METAL_COAT);
    assert_eq!(b.quantity(GREAT_BALL)?, 1);
    Ok(())
}

#[test]
fn a_full_ball_pocket_leaves_room_for_a_potion() -> Result<()> {
    let b = collect(Common(1), METAL_COAT, vec![(POKE_BALL, 99); 25])?;
    assert_eq!(b.party(Player, 2)?.item, METAL_COAT);
    assert_eq!(b.quantity(POTION)?, 1);
    Ok(())
}
