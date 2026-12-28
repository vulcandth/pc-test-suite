use super::*;
use item::{FOCUS_SASH, METAL_COAT, ORAN_BERRY, SILK_SCARF, SITRUS_BERRY, WHITE_HERB};

fn leave(b: &mut Battle, wild: bool) -> Result<()> {
    b.turn(if wild { Run } else { Forfeit }, SPLASH)?;
    b.finish()?;
    Ok(())
}

// A second item can enter the slot before the game restores the original item.
fn used_sash(wild: bool, item: Item, healed: u16) -> Result<()> {
    let user = mon(MEW, [SPLASH, THIEF]).level(5).item(FOCUS_SASH);
    let other = mon(SNORLAX, [DRAGON_RAGE, SPLASH]).level(8).item(item);
    let setup = Battle::builder(user, other);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.player().hp, 1);
    held(&b, Player, NO_ITEM)?;
    b.turn(THIEF, SPLASH)?;
    assert_eq!(b.player().hp, 1 + healed);
    held(&b, Player, if healed == 0 { item } else { NO_ITEM })?;
    assert_eq!(b.opponent().item, NO_ITEM);
    leave(&mut b, wild)?;
    assert_eq!(b.party(Player, 1)?.item, FOCUS_SASH);
    Ok(())
}

// A Berry is consumed permanently. A replacement from a Trainer is temporary.
fn empty(wild: bool, move_used: Move, expected: Item) -> Result<()> {
    let user = mon(MEW, [SPLASH, THIEF, TRICK]).level(15).item(ORAN_BERRY);
    let other = mon(SNORLAX, [DRAGON_RAGE, SPLASH])
        .level(20)
        .item(METAL_COAT);
    let setup = Battle::builder(user, other);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    held(&b, Player, NO_ITEM)?;
    b.turn(move_used, SPLASH)?;
    held(&b, Player, METAL_COAT)?;
    assert_eq!(b.opponent().item, NO_ITEM);
    leave(&mut b, wild)?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}

fn slot(wild: bool, movement: Move, own: Item, expected: Item) -> Result<()> {
    let lead = mon(EEVEE, [SPLASH]).item(SILK_SCARF);
    let user = mon(MEW, [movement]).item(own);
    let other = mon(SNORLAX, [SPLASH]).item(METAL_COAT);
    let setup = Battle::builder([lead, user], other);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    b.turn(switch(2), SPLASH)?;
    b.turn(movement, SPLASH)?;
    held(&b, Player, METAL_COAT)?;
    b.turn(switch(1), SPLASH)?;
    assert_eq!(b.party(Player, 2)?.item, METAL_COAT);
    leave(&mut b, wild)?;
    assert_eq!(b.party(Player, 1)?.item, SILK_SCARF);
    assert_eq!(b.party(Player, 2)?.item, expected);
    Ok(())
}

fn herb(wild: bool, gift: Item, expected: Item) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(SILK_SCARF);
    let other = mon(SNORLAX, [GROWL, SPLASH]).item(gift);
    let setup = Battle::builder(user, other);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    b.turn(TRICK, GROWL)?;
    held(&b, Player, if gift == WHITE_HERB { NO_ITEM } else { gift })?;
    assert_eq!(
        b.player().stage(Attack),
        if gift == WHITE_HERB { 0 } else { -1 }
    );
    leave(&mut b, wild)?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}

#[test]
fn escape_restores_the_sash_after_oran_berry() -> Result<()> {
    used_sash(true, ORAN_BERRY, 10)
}

#[test]
fn escape_restores_the_sash_after_sitrus_berry() -> Result<()> {
    used_sash(true, SITRUS_BERRY, 6)
}

#[test]
fn escape_restores_the_sash_after_no_item() -> Result<()> {
    used_sash(true, NO_ITEM, 0)
}

#[test]
fn escape_after_oran_and_thief() -> Result<()> {
    empty(true, THIEF, METAL_COAT)
}

#[test]
fn escape_checks_the_benched_user_of_thief() -> Result<()> {
    slot(true, THIEF, NO_ITEM, METAL_COAT)
}

#[test]
fn escape_after_oran_and_trick() -> Result<()> {
    empty(true, TRICK, METAL_COAT)
}

#[test]
fn escape_checks_the_benched_user_of_trick() -> Result<()> {
    slot(true, TRICK, WHITE_HERB, METAL_COAT)
}

#[test]
fn escape_after_receiving_white_herb() -> Result<()> {
    herb(true, WHITE_HERB, WHITE_HERB)
}

#[test]
fn escape_after_receiving_metal_coat() -> Result<()> {
    herb(true, METAL_COAT, METAL_COAT)
}

#[test]
fn forfeit_restores_the_sash_after_oran_berry() -> Result<()> {
    used_sash(false, ORAN_BERRY, 10)
}

#[test]
fn forfeit_restores_the_sash_after_sitrus_berry() -> Result<()> {
    used_sash(false, SITRUS_BERRY, 6)
}

#[test]
fn forfeit_restores_the_sash_after_no_item() -> Result<()> {
    used_sash(false, NO_ITEM, 0)
}

#[test]
fn forfeit_after_oran_and_thief() -> Result<()> {
    empty(false, THIEF, NO_ITEM)
}

#[test]
fn forfeit_checks_the_benched_user_of_thief() -> Result<()> {
    slot(false, THIEF, NO_ITEM, NO_ITEM)
}

#[test]
fn forfeit_after_oran_and_trick() -> Result<()> {
    empty(false, TRICK, NO_ITEM)
}

#[test]
fn forfeit_checks_the_benched_user_of_trick() -> Result<()> {
    slot(false, TRICK, WHITE_HERB, WHITE_HERB)
}

#[test]
fn forfeit_after_receiving_white_herb() -> Result<()> {
    herb(false, WHITE_HERB, SILK_SCARF)
}

#[test]
fn forfeit_after_receiving_metal_coat() -> Result<()> {
    herb(false, METAL_COAT, SILK_SCARF)
}
