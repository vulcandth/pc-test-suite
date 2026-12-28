use pc_test_suite::prelude::*;

#[test]
fn clears_spikes() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        mon(SQUIRTLE, [SPLASH, RAPID_SPIN]),
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, RAPID_SPIN)?;
    assert_eq!(b.opponent().spikes, 0);
    Ok(())
}

#[test]
fn spikes_remain_without_rapid_spin() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        mon(SQUIRTLE, [SPLASH, RAPID_SPIN]),
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}

#[test]
fn cannot_clear_spikes_if_it_hits_a_ghost() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [SPIKES, SPLASH]),
        mon(SQUIRTLE, [SPLASH, RAPID_SPIN]),
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, RAPID_SPIN)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}
