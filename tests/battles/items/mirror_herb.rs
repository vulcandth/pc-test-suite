use pc_test_suite::prelude::*;

fn copy(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::MIRROR_HERB),
        mon(SNORLAX, [action]),
    )?;
    b.turn(SPLASH, action)?;
    Ok(b)
}
#[test]
fn copies_both_attack_stages() -> Result<()> {
    let b = copy(SWORDS_DANCE)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn does_not_copy_a_speed_drop() -> Result<()> {
    let b = copy(CURSE)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn a_copy_consumes_the_herb() -> Result<()> {
    let b = copy(SWORDS_DANCE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn no_consumption_without_a_boost() -> Result<()> {
    let b = copy(SPLASH)?;
    assert_eq!(b.player().item, item::MIRROR_HERB);
    Ok(())
}

#[test]
fn the_original_attack_boost_remains() -> Result<()> {
    let b = copy(SWORDS_DANCE)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}
