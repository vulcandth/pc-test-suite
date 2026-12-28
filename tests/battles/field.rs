use pc_test_suite::prelude::*;

#[test]
fn spikes_adds_one_layer() -> Result<()> {
    let mut b = Battle::new(mon(PINECO, [SPIKES, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(SPIKES, SPLASH)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}

#[test]
fn spikes_caps_at_three_layers() -> Result<()> {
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
fn rapid_spin_clears_spikes() -> Result<()> {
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
fn reflect_ticks_after_its_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    assert_eq!(b.player().reflect, 4);
    Ok(())
}

#[test]
fn light_clay_extends_light_screen() -> Result<()> {
    let mut b = Battle::new(
        mon(ABRA, [LIGHT_SCREEN]).item(item::LIGHT_CLAY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(LIGHT_SCREEN, SPLASH)?;
    assert_eq!(b.player().light_screen, 7);
    Ok(())
}

#[test]
fn reflect_expires_after_five_turns() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    for _ in 0..4 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().reflect, 0);
    Ok(())
}

#[test]
fn safeguard_prevents_poison() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SAFEGUARD]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SAFEGUARD, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn using_trick_room_twice_cancels_it() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TRICK_ROOM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.state().trick_room, 0);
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
fn spikes_wait_for_a_switch() -> Result<()> {
    let mut b = Battle::new(
        mon(PINECO, [SPIKES, SPLASH]),
        [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.turn(SPIKES, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn toxic_spikes_do_not_poison_flying_types() -> Result<()> {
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
fn toxic_spikes_cap_at_two_layers() -> Result<()> {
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
fn rapid_spin_cannot_clear_spikes_if_it_hits_a_ghost() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [SPIKES, SPLASH]),
        mon(SQUIRTLE, [SPLASH, RAPID_SPIN]),
    )?;
    b.turn(SPIKES, SPLASH)?;
    b.turn(SPLASH, RAPID_SPIN)?;
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}

#[test]
fn light_screen_has_four_turns_left_without_light_clay() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [LIGHT_SCREEN]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(LIGHT_SCREEN, SPLASH)?;
    assert_eq!(b.player().light_screen, 4);
    Ok(())
}

#[test]
fn light_clay_extends_reflect() -> Result<()> {
    let mut b = Battle::new(
        mon(ABRA, [REFLECT]).item(item::LIGHT_CLAY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(REFLECT, SPLASH)?;
    assert_eq!(b.player().reflect, 7);
    Ok(())
}

#[test]
fn reflect_remains_on_the_fourth_turn() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().reflect, 1);
    Ok(())
}

#[test]
fn toxic_works_without_safeguard() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SAFEGUARD, SPLASH]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
fn trick_room_starts_on_first_use() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TRICK_ROOM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.state().trick_room, 4);
    Ok(())
}
