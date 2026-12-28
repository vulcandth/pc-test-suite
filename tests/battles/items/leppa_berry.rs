use pc_test_suite::prelude::*;

#[test]
fn restores_depleted_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).pp(SPLASH, 1).item(item::LEPPA_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), 10);
    Ok(())
}

#[test]
fn waits_for_zero_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).pp(SPLASH, 2).item(item::LEPPA_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), 1);
    Ok(())
}

fn use_splash(pp: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).pp(SPLASH, pp).item(item::LEPPA_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}
#[test]
fn restoration_consumes_the_berry() -> Result<()> {
    let b = use_splash(1)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_at_one_pp() -> Result<()> {
    let b = use_splash(2)?;
    assert_eq!(b.player().item, item::LEPPA_BERRY);
    Ok(())
}

#[test]
fn restoration_stops_at_the_pp_limit() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [FIRE_BLAST])
            .pp(FIRE_BLAST, 1)
            .item(item::LEPPA_BERRY),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(FIRE_BLAST, SPLASH)?;
    assert_eq!(b.player().pp(FIRE_BLAST), 5);
    Ok(())
}
