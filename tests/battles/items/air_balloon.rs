use pc_test_suite::prelude::*;

#[test]
fn blocks_ground_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(ONIX, [EARTHQUAKE]),
    )?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn direct_hit_pops_the_air_balloon() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(MAGIKARP, [TACKLE]),
    )?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn earthquake_hits_without_air_balloon() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(ONIX, [EARTHQUAKE]))?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn status_move_does_not_pop_air_balloon() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(MAGIKARP, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().item, item::AIR_BALLOON);
    Ok(())
}
