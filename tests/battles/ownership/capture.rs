use super::*;
use item::{MASTER_BALL, METAL_COAT, ORAN_BERRY, SILK_SCARF};

// Check the original owner, the new party or box slot, and the bag after capture.
fn capture(
    size: usize,
    movement: Move,
    own: Item,
    other: Item,
    result: (Item, Item, u16),
) -> Result<()> {
    let user = mon(MEW, [movement]).item(own);
    let target = mon(SNORLAX, [SPLASH]).item(other);
    let mut team = vec![mon(EEVEE, [SPLASH]); size];
    team[0] = user;
    let mut b = Battle::builder(team, target)
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    b.turn(movement, SPLASH)?;
    assert_eq!(b.opponent().item, result.1);
    b.turn(use_item(MASTER_BALL), SPLASH)?;
    b.finish()?;
    assert_eq!(b.state().outcome, Outcome::Caught);
    let caught = if size == 6 {
        b.boxed(1, 1)?.expect("Snorlax in Box 1")
    } else {
        b.party(Player, 6)?
    };
    assert_eq!(caught.species, SNORLAX);
    assert_eq!(caught.item, result.1);
    assert_eq!(b.party(Player, 1)?.item, result.0);
    assert_eq!(b.quantity(other)?, result.2);
    Ok(())
}

#[test]
fn party_trick_exchanges_items() -> Result<()> {
    capture(
        5,
        TRICK,
        SILK_SCARF,
        METAL_COAT,
        (METAL_COAT, SILK_SCARF, 0),
    )
}

#[test]
fn party_trick_takes_the_only_item() -> Result<()> {
    capture(5, TRICK, NO_ITEM, METAL_COAT, (METAL_COAT, NO_ITEM, 0))
}

#[test]
fn party_thief_takes_the_only_item() -> Result<()> {
    capture(5, THIEF, NO_ITEM, METAL_COAT, (METAL_COAT, NO_ITEM, 0))
}

#[test]
fn party_thief_sends_the_extra_item_to_the_bag() -> Result<()> {
    capture(5, THIEF, SILK_SCARF, METAL_COAT, (SILK_SCARF, NO_ITEM, 1))
}

#[test]
fn party_thief_sends_the_extra_berry_to_the_bag() -> Result<()> {
    capture(5, THIEF, SILK_SCARF, ORAN_BERRY, (SILK_SCARF, NO_ITEM, 1))
}

#[test]
fn party_knock_off_removes_the_item() -> Result<()> {
    capture(
        5,
        KNOCK_OFF,
        SILK_SCARF,
        METAL_COAT,
        (SILK_SCARF, NO_ITEM, 0),
    )
}

#[test]
fn party_tackle_leaves_both_items() -> Result<()> {
    capture(
        5,
        TACKLE,
        SILK_SCARF,
        METAL_COAT,
        (SILK_SCARF, METAL_COAT, 0),
    )
}

#[test]
fn party_splash_leaves_the_berry() -> Result<()> {
    capture(5, SPLASH, NO_ITEM, ORAN_BERRY, (NO_ITEM, ORAN_BERRY, 0))
}

#[test]
fn box_trick_exchanges_items() -> Result<()> {
    capture(
        6,
        TRICK,
        SILK_SCARF,
        METAL_COAT,
        (METAL_COAT, SILK_SCARF, 0),
    )
}

#[test]
fn box_trick_takes_the_only_item() -> Result<()> {
    capture(6, TRICK, NO_ITEM, METAL_COAT, (METAL_COAT, NO_ITEM, 0))
}

#[test]
fn box_thief_takes_the_only_item() -> Result<()> {
    capture(6, THIEF, NO_ITEM, METAL_COAT, (METAL_COAT, NO_ITEM, 0))
}

#[test]
fn box_thief_sends_the_extra_item_to_the_bag() -> Result<()> {
    capture(6, THIEF, SILK_SCARF, METAL_COAT, (SILK_SCARF, NO_ITEM, 1))
}

#[test]
fn box_thief_sends_the_extra_berry_to_the_bag() -> Result<()> {
    capture(6, THIEF, SILK_SCARF, ORAN_BERRY, (SILK_SCARF, NO_ITEM, 1))
}

#[test]
fn box_knock_off_removes_the_item() -> Result<()> {
    capture(
        6,
        KNOCK_OFF,
        SILK_SCARF,
        METAL_COAT,
        (SILK_SCARF, NO_ITEM, 0),
    )
}

#[test]
fn box_tackle_leaves_both_items() -> Result<()> {
    capture(
        6,
        TACKLE,
        SILK_SCARF,
        METAL_COAT,
        (SILK_SCARF, METAL_COAT, 0),
    )
}

#[test]
fn box_splash_leaves_the_berry() -> Result<()> {
    capture(6, SPLASH, NO_ITEM, ORAN_BERRY, (NO_ITEM, ORAN_BERRY, 0))
}
