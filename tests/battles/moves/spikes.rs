use pc_test_suite::prelude::*;

#[test]
fn adds_one_layer() -> Result<()> {
    let mut b = Battle::new(mon(PINECO, [SPIKES, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(SPIKES, SPLASH)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}

#[test]
fn caps_at_three_layers() -> Result<()> {
    let mut b = Battle::new(mon(PINECO, [SPIKES, SPLASH]), mon(EEVEE, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(SPIKES, SPLASH)?;
    }
    assert_eq!(b.opponent().spikes, 3);
    Ok(())
}

#[test]
fn one_layer_of_spikes_costs_an_eighth() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn flying_switch_in_avoids_spikes() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(PIDGEY, [GUST])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn boots_protect_a_grounded_switch_in() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [
            mon(MAGIKARP, [SPLASH]),
            mon(EEVEE, [SPLASH]).item(item::HEAVY_BOOTS),
        ],
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn switching_into_a_clear_field_keeps_full_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPLASH, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn two_layers_of_spikes_cost_a_sixth() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 6
    );
    Ok(())
}

#[test]
fn three_layers_of_spikes_cost_a_quarter() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 4
    );
    Ok(())
}

#[test]
fn wait_for_a_switch() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
