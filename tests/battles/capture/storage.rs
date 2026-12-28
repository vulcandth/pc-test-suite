use super::*;

fn target() -> Mon {
    mon(EEVEE, [SPLASH, TACKLE])
        .item(item::ORAN_BERRY)
        .hp(10)
        .status(Status::Burn)
        .pp(TACKLE, 3)
}
fn thrown(size: usize, target: Mon) -> Result<Battle> {
    let mut b = Battle::builder(vec![lead(); size], target)
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Caught);
    Ok(b)
}
fn catch(size: usize, target: Mon) -> Result<Battle> {
    let mut b = thrown(size, target)?;
    b.finish()?;
    Ok(b)
}
fn stored(b: &Battle) -> Result<pc_test_suite::Member> {
    Ok(b.boxed(1, 1)?.expect("first box slot"))
}
#[test]
fn the_sixth_member_joins_the_party() -> Result<()> {
    let b = catch(5, target())?;
    assert_eq!(b.party(Player, 6)?.species, EEVEE);
    Ok(())
}

#[test]
fn the_seventh_member_does_not_replace_the_sixth() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(b.party(Player, 6)?.species, MEW);
    Ok(())
}

#[test]
fn the_sixth_member_does_not_fill_a_box() -> Result<()> {
    let b = catch(5, target())?;
    assert!(b.boxed(1, 1)?.is_none());
    Ok(())
}

#[test]
fn the_seventh_member_goes_to_the_first_slot() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(stored(&b)?.species, EEVEE);
    Ok(())
}

#[test]
fn one_capture_does_not_fill_the_second_slot() -> Result<()> {
    let b = catch(6, target())?;
    assert!(b.boxed(1, 2)?.is_none());
    Ok(())
}

#[test]
fn one_capture_does_not_fill_another_box() -> Result<()> {
    let b = catch(6, target())?;
    assert!(b.boxed(2, 1)?.is_none());
    Ok(())
}

#[test]
fn a_full_party_has_a_transfer_message() -> Result<()> {
    let b = thrown(6, target())?;
    b.messages().assert_has("Eevee was sent to Box 1.");
    Ok(())
}

#[test]
fn a_free_party_slot_has_no_transfer_message() -> Result<()> {
    let b = thrown(5, target())?;
    b.messages().assert_absent("was sent to Box");
    Ok(())
}

#[test]
fn the_party_keeps_the_missing_hp() -> Result<()> {
    let b = catch(5, target())?;
    assert_eq!(b.party(Player, 6)?.hp, 10);
    Ok(())
}

#[test]
fn the_box_restores_hp() -> Result<()> {
    let b = catch(6, target())?;
    let p = stored(&b)?;
    assert_eq!(p.hp, p.max_hp);
    Ok(())
}

#[test]
fn the_party_keeps_the_burn() -> Result<()> {
    let b = catch(5, target())?;
    assert_eq!(b.party(Player, 6)?.status, Status::Burn);
    Ok(())
}

#[test]
fn the_box_cures_the_burn() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(stored(&b)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn the_party_keeps_the_current_pp() -> Result<()> {
    let b = catch(5, target())?;
    assert_eq!(b.party(Player, 6)?.pp(TACKLE), 3);
    Ok(())
}

#[test]
fn the_box_restores_pp() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(stored(&b)?.pp(TACKLE), 35);
    Ok(())
}

#[test]
fn the_party_keeps_the_berry_after_exit() -> Result<()> {
    let b = catch(5, target())?;
    assert_eq!(b.party(Player, 6)?.item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn the_box_keeps_the_berry_after_exit() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(stored(&b)?.item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn the_box_does_not_supply_an_item() -> Result<()> {
    let b = catch(6, mon(EEVEE, [SPLASH]))?;
    assert_eq!(stored(&b)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn the_party_does_not_supply_an_item() -> Result<()> {
    let b = catch(5, mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.party(Player, 6)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn the_box_keeps_the_move_order() -> Result<()> {
    let b = catch(6, mon(EEVEE, [GROWL, TACKLE, QUICK_ATTACK, SPLASH]))?;
    assert_eq!(stored(&b)?.moves, [GROWL, TACKLE, QUICK_ATTACK, SPLASH]);
    Ok(())
}

#[test]
fn the_box_keeps_empty_move_slots() -> Result<()> {
    let b = catch(6, target())?;
    assert_eq!(stored(&b)?.moves, [SPLASH, TACKLE, NO_MOVE, NO_MOVE]);
    Ok(())
}

#[test]
fn the_box_keeps_the_ninth_species_bit() -> Result<()> {
    let b = catch(6, mon(TOGEKISS, [SPLASH]).level(47))?;
    assert_eq!(stored(&b)?.species, TOGEKISS);
    Ok(())
}

#[test]
fn the_box_does_not_add_a_ninth_species_bit() -> Result<()> {
    let b = catch(6, mon(TOGETIC, [SPLASH]).level(47))?;
    assert_eq!(stored(&b)?.species, TOGETIC);
    Ok(())
}

#[test]
fn the_box_keeps_a_regional_form() -> Result<()> {
    let b = catch(6, mon(VULPIX, [SPLASH]).form(form::ALOLAN))?;
    assert_eq!(stored(&b)?.form, form::ALOLAN);
    Ok(())
}

#[test]
fn the_box_keeps_a_plain_form() -> Result<()> {
    let b = catch(6, mon(VULPIX, [SPLASH]))?;
    assert_eq!(stored(&b)?.form, form::PLAIN);
    Ok(())
}

#[test]
fn a_failed_throw_keeps_the_first_box_empty() -> Result<()> {
    let mut b = Battle::builder(vec![lead(); 6], mon(EEVEE, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert!(b.boxed(1, 1)?.is_none());
    Ok(())
}

#[test]
fn the_last_slot_can_be_empty() -> Result<()> {
    let b = Battle::wild(lead(), target())?;
    assert!(b.boxed(20, 20)?.is_none());
    Ok(())
}

#[test]
fn the_slot_after_the_last_one_is_invalid() -> Result<()> {
    let b = Battle::wild(lead(), target())?;
    assert!(b.boxed(20, 21).is_err());
    Ok(())
}

#[test]
fn the_box_after_the_last_one_is_invalid() -> Result<()> {
    let b = Battle::wild(lead(), target())?;
    assert!(b.boxed(21, 20).is_err());
    Ok(())
}
