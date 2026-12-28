use pc_test_suite::prelude::*;

#[test]
fn saves_a_full_health_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).level(5).item(item::FOCUS_SASH),
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    b.turn(SPLASH, THUNDERBOLT)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn fails_if_already_damaged() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH])
            .level(5)
            .hp(2)
            .item(item::FOCUS_SASH),
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    b.turn(SPLASH, THUNDERBOLT)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn one_save_consumes_the_sash() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).level(5).item(item::FOCUS_SASH),
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    b.turn(SPLASH, THUNDERBOLT)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_sash_after_a_nonlethal_hit() -> Result<()> {
    let b = crate::support::items::on_hit(item::FOCUS_SASH, TACKLE)?;
    assert_eq!(b.opponent().item, item::FOCUS_SASH);
    Ok(())
}
