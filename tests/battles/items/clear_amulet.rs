use pc_test_suite::prelude::*;

#[test]
fn blocks_a_stat_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::CLEAR_AMULET),
        mon(PIKACHU, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_lowers_attack_without_clear_amulet() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(PIKACHU, [GROWL]))?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}
