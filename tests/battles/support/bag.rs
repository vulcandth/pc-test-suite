use pc_test_suite::prelude::*;

pub(crate) fn stock(player: Mon, supply: Item) -> Result<Battle> {
    Battle::builder(player, mon(SNORLAX, [SPLASH]))
        .bag([(supply, 1)])
        .start()
}

/// Use the item once. The player must have no more of this item.
pub(crate) fn apply(player: Mon, supply: Item) -> Result<Battle> {
    let mut b = stock(player, supply)?;
    assert_eq!(b.quantity(supply)?, 1);
    b.turn(use_item(supply), SPLASH)?;
    assert_eq!(b.quantity(supply)?, 0);
    Ok(b)
}

/// After a refusal the player can select a move in the same turn.
pub(crate) fn refused(player: Mon, supply: Item) -> Result<Battle> {
    let mut b = stock(player, supply)?;
    let t = b.expect_refusal(use_item(supply)).turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(supply)?, 1);
    assert_eq!(t.before.player.pp(SPLASH) - t.after.player.pp(SPLASH), 1);
    Ok(b)
}

pub(crate) fn heal(supply: Item, amount: u16) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]).hp(10), supply)?;
    assert_eq!(b.player().hp, 10 + amount);
    Ok(())
}

pub(crate) fn heal_fraction(supply: Item, divisor: u16) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]).hp(10), supply)?;
    assert_eq!(b.player().hp, 10 + b.player().max_hp / divisor);
    Ok(())
}

pub(crate) fn full_hp(supply: Item) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]), supply)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

pub(crate) fn cure(supply: Item, status: Status) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]).status(status), supply)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

pub(crate) fn wrong_status(supply: Item, status: Status) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]).status(status), supply)?;
    assert_eq!(b.player().status, status);
    Ok(())
}

pub(crate) fn revive(supply: Item, divisor: u16) -> Result<Battle> {
    let mut b = Battle::builder(
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH])],
        mon(MEW, [DRAGON_RAGE, SPLASH]),
    )
    .bag([(supply, 1)])
    .start()?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert!(b.party(Player, 1)?.fainted());
    b.turn(use_item(supply).on(1), SPLASH)?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.hp, member.max_hp / divisor);
    assert_eq!(b.quantity(supply)?, 0);
    Ok(b)
}

pub(crate) fn conscious(supply: Item) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]).hp(1), supply)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

pub(crate) fn restore_pp(supply: Item, selected: Option<Move>) -> Result<Battle> {
    let mut b = stock(mon(MEW, [GROWL, TACKLE]).pp(GROWL, 2).pp(TACKLE, 3), supply)?;
    if let Some(movement) = selected {
        b.choose_move(movement);
    }
    b.turn(use_item(supply), SPLASH)?;
    assert_eq!(b.quantity(supply)?, 0);
    Ok(b)
}

pub(crate) fn stat(supply: Item, stat: Stat, expected: i8) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]), supply)?;
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}

pub(crate) fn berry_no_effect(berry: Item) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]).hp(10), berry)?;
    assert_eq!(b.player().hp, 10);
    Ok(())
}

/// The same target can use a different Berry from the same pocket.
pub(crate) fn berry_control(berry: Item) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]).hp(10), mon(SNORLAX, [SPLASH]))
        .bag([(berry, 1), (item::ORAN_BERRY, 1)])
        .start()?;
    b.expect_refusal(use_item(berry))
        .turn(use_item(item::ORAN_BERRY), SPLASH)?;
    assert_eq!(b.quantity(berry)?, 1);
    assert_eq!(b.quantity(item::ORAN_BERRY)?, 0);
    assert_eq!(b.player().hp, 20);
    Ok(())
}
