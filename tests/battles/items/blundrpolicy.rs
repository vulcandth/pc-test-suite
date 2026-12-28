use pc_test_suite::prelude::*;

fn hypnosis(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [HYPNOSIS]).item(item::BLUNDRPOLICY),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(100, roll).turn(HYPNOSIS, SPLASH)?;
    Ok(b)
}

#[test]
fn a_miss_raises_speed_by_two() -> Result<()> {
    let b = hypnosis(60)?;
    assert_eq!(b.player().stage(Speed), 2);
    Ok(())
}

#[test]
fn a_hit_does_not_raise_speed() -> Result<()> {
    let b = hypnosis(59)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn the_boost_consumes_the_policy() -> Result<()> {
    let b = hypnosis(60)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_hit_preserves_the_policy() -> Result<()> {
    let b = hypnosis(59)?;
    assert_eq!(b.player().item, item::BLUNDRPOLICY);
    Ok(())
}

#[test]
fn a_type_immunity_does_not_count_as_a_miss() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).item(item::BLUNDRPOLICY),
        mon(GASTLY, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
