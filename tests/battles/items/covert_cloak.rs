use pc_test_suite::prelude::*;

fn effect(held: pc_test_suite::Item, action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [action]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]).item(held),
    )?;
    b.turn(action, SPLASH)?;
    Ok(b)
}
#[test]
fn blocks_the_accuracy_drop_from_mud_slap() -> Result<()> {
    let b = effect(item::COVERT_CLOAK, MUD_SLAP)?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}

#[test]
fn mud_slap_still_damages_the_holder() -> Result<()> {
    let b = effect(item::COVERT_CLOAK, MUD_SLAP)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn mud_slap_lowers_accuracy_without_the_cloak() -> Result<()> {
    let b = effect(item::NO_ITEM, MUD_SLAP)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn does_not_prevent_a_direct_accuracy_drop() -> Result<()> {
    let b = effect(item::COVERT_CLOAK, FLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}
