use super::*;

fn transfer(wild: bool, action: Move, item: Item) -> Result<Battle> {
    let builder = Battle::builder(
        mon(MEW, [action, QUICK_ATTACK]).item(item),
        mon(EEVEE, [SPLASH]).item(item::METAL_COAT).hp(1),
    );
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    b.turn(action, SPLASH)?;
    if action == TRICK {
        b.turn(QUICK_ATTACK, SPLASH)?;
    }
    b.finish()?;
    Ok(b)
}

#[test]
fn thief_keeps_a_wild_item() -> Result<()> {
    let b = transfer(true, THIEF, item::NO_ITEM)?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}

#[test]
fn thief_returns_a_trainer_item() -> Result<()> {
    let b = transfer(false, THIEF, item::NO_ITEM)?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn trick_keeps_the_wild_exchange() -> Result<()> {
    let b = transfer(true, TRICK, item::LEFTOVERS)?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}

#[test]
fn trick_undoes_a_trainer_exchange() -> Result<()> {
    let b = transfer(false, TRICK, item::LEFTOVERS)?;
    assert_eq!(b.party(Player, 1)?.item, item::LEFTOVERS);
    Ok(())
}

#[test]
fn the_bag_receives_a_wild_item_if_the_user_has_one() -> Result<()> {
    let b = transfer(true, THIEF, item::LEFTOVERS)?;
    assert_eq!(b.quantity(item::METAL_COAT)?, 1);
    Ok(())
}

#[test]
fn the_bag_does_not_receive_a_trainer_item() -> Result<()> {
    let b = transfer(false, THIEF, item::LEFTOVERS)?;
    assert_eq!(b.quantity(item::METAL_COAT)?, 0);
    Ok(())
}

fn pocket(stacks: usize) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(MEW, [THIEF]).item(item::LEFTOVERS),
        mon(SNORLAX, [SPLASH]).item(item::METAL_COAT),
    )
    .wild()
    .bag(vec![(item::LEFTOVERS, 99); stacks])
    .start()?;
    b.turn(THIEF, SPLASH)?;
    Ok(b)
}
#[test]
fn one_free_slot_accepts_the_stolen_item() -> Result<()> {
    let b = pocket(74)?;
    assert_eq!(b.quantity(item::METAL_COAT)?, 1);
    Ok(())
}

#[test]
fn a_full_pocket_prevents_the_theft() -> Result<()> {
    let b = pocket(75)?;
    assert_eq!(b.quantity(item::METAL_COAT)?, 0);
    Ok(())
}

#[test]
fn one_free_slot_removes_the_item_from_the_wild_member() -> Result<()> {
    let b = pocket(74)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_full_pocket_leaves_the_item_on_the_wild_member() -> Result<()> {
    let b = pocket(75)?;
    assert_eq!(b.opponent().item, item::METAL_COAT);
    Ok(())
}

fn used(held: Item, hp: u16, action: Move) -> Result<Battle> {
    let mut b = Battle::new(lead().item(held).hp(hp), mon(MAGIKARP, [action]).hp(1))?;
    b.turn(SPLASH, action)?;
    Ok(b)
}
fn restored(held: Item, hp: u16, action: Move, expected: Item) -> Result<()> {
    let mut b = used(held, hp, action)?;
    b.turn(QUICK_ATTACK, action)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}
#[test]
fn an_eaten_berry_stays_consumed() -> Result<()> {
    restored(item::ORAN_BERRY, 20, SPLASH, item::NO_ITEM)
}

#[test]
fn an_unused_berry_stays_with_the_holder() -> Result<()> {
    restored(item::ORAN_BERRY, 165, SPLASH, item::ORAN_BERRY)
}

#[test]
fn victory_restores_a_white_herb() -> Result<()> {
    restored(item::WHITE_HERB, 100, GROWL, item::WHITE_HERB)
}

#[test]
fn victory_restores_a_knocked_off_item() -> Result<()> {
    restored(item::METAL_COAT, 130, KNOCK_OFF, item::METAL_COAT)
}

#[test]
fn a_white_herb_is_unavailable_before_victory() -> Result<()> {
    let b = used(item::WHITE_HERB, 100, GROWL)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_knocked_off_item_is_unavailable_before_victory() -> Result<()> {
    let b = used(item::METAL_COAT, 130, KNOCK_OFF)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_forfeit_restores_a_knocked_off_item() -> Result<()> {
    let mut b = used(item::METAL_COAT, 130, KNOCK_OFF)?;
    b.turn(Forfeit, KNOCK_OFF)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}

#[test]
fn a_forfeit_does_not_restore_an_eaten_berry() -> Result<()> {
    let mut b = used(item::ORAN_BERRY, 20, SPLASH)?;
    b.turn(Forfeit, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn an_escape_restores_the_white_herb() -> Result<()> {
    let mut b = Battle::wild(lead().item(item::WHITE_HERB), mon(MAGIKARP, [GROWL]))?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    b.turn(Run, GROWL)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::WHITE_HERB);
    Ok(())
}

#[test]
fn an_escape_does_not_restore_the_berry() -> Result<()> {
    let mut b = Battle::wild(
        lead().item(item::ORAN_BERRY).hp(20),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}
