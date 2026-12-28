use pc_test_suite::prelude::*;

fn armored() -> Mon {
    mon(MEWTWO, [SPLASH])
        .form(form::ARMORED)
        .item(item::ARMOR_SUIT)
}

fn transform(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(mon(DITTO, [TRANSFORM]).ability(ability::LIMBER), target)?;
    b.turn(TRANSFORM, SPLASH)?;
    Ok(b)
}

fn remove(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [KNOCK_OFF]), target)?;
    b.turn(KNOCK_OFF, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

#[test]
fn cannot_copy_armored_mewtwo() -> Result<()> {
    let b = transform(armored())?;
    assert!(!b.player().transformed());
    Ok(())
}

#[test]
fn can_copy_ordinary_mewtwo() -> Result<()> {
    let b = transform(mon(MEWTWO, [SPLASH]))?;
    assert!(b.player().transformed());
    Ok(())
}

#[test]
fn knock_off_cannot_remove_the_suit_from_mewtwo() -> Result<()> {
    let b = remove(armored())?;
    assert_eq!(b.opponent().item, item::ARMOR_SUIT);
    Ok(())
}

#[test]
fn knock_off_removes_the_suit_from_other_species() -> Result<()> {
    let b = remove(mon(SNORLAX, [SPLASH]).item(item::ARMOR_SUIT))?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}
