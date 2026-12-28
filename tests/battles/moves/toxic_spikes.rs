use pc_test_suite::prelude::*;

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn one_toxic_spikes_layer_poisons() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn two_toxic_spikes_layers_badly_poison() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().status, Status::Toxic);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn grounded_poison_type_absorbs_toxic_spikes() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(BULBASAUR, [VINE_WHIP])],
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
fn do_not_poison_flying_types() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(PIDGEY, [SPLASH])],
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn airborne_poison_type_leaves_toxic_spikes_on_the_field() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(ZUBAT, [SPLASH])],
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn cap_at_two_layers() -> Result<()> {
    let mut b = Battle::new(
        mon(TENTACOOL, [TOXIC_SPIKES, SPLASH]),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    b.turn(TOXIC_SPIKES, SPLASH)?;
    assert_eq!(b.opponent().toxic_spikes, 2);
    Ok(())
}
