use super::*;

fn poison(held: Item) -> Mon {
    mon(BULBASAUR, [SPLASH]).item(held)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_grounded_poison_type_with_boots_removes_toxic_spikes() -> Result<()> {
    let b = enter(poison(item::HEAVY_BOOTS), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_grounded_poison_type_without_boots_removes_toxic_spikes() -> Result<()> {
    let b = enter(poison(item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_poison_type_with_boots_removes_both_layers() -> Result<()> {
    let b = switch_in(Player, poison(item::HEAVY_BOOTS), &[TOXIC_SPIKES; 2])?;
    assert_eq!(b.player().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_poison_type_without_boots_removes_both_layers() -> Result<()> {
    let b = switch_in(Player, poison(item::NO_ITEM), &[TOXIC_SPIKES; 2])?;
    assert_eq!(b.player().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_non_poison_type_with_boots_leaves_the_layer() -> Result<()> {
    let b = enter(mon(EEVEE, [SPLASH]).item(item::HEAVY_BOOTS), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn an_air_balloon_prevents_absorption() -> Result<()> {
    let b = enter(poison(item::AIR_BALLOON), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn an_airborne_poison_type_with_boots_leaves_the_layer() -> Result<()> {
    let b = enter(mon(ZUBAT, [SPLASH]).item(item::HEAVY_BOOTS), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn the_boots_preserve_hp_against_both_hazards() -> Result<()> {
    let b = switch_in(Player, poison(item::HEAVY_BOOTS), &[SPIKES, TOXIC_SPIKES])?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn a_poison_type_without_boots_takes_spikes_damage() -> Result<()> {
    let b = switch_in(Player, poison(item::NO_ITEM), &[SPIKES, TOXIC_SPIKES])?;
    assert_eq!(b.player().hp, b.player().max_hp - b.player().max_hp / 8);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn the_next_member_stays_healthy_after_absorption_with_boots() -> Result<()> {
    let mut b = enter(poison(item::HEAVY_BOOTS), TOXIC_SPIKES)?;
    assert_eq!(
        b.opponent().toxic_spikes,
        0,
        "the Poison type must remove the layer first"
    );
    b.turn(SPLASH, switch(1))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn the_next_member_stays_healthy_after_absorption_without_boots() -> Result<()> {
    let mut b = enter(poison(item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(
        b.opponent().toxic_spikes,
        0,
        "the Poison type must remove the layer first"
    );
    b.turn(SPLASH, switch(1))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn the_next_member_is_poisoned_if_the_layer_stays() -> Result<()> {
    let mut b = enter(poison(item::AIR_BALLOON), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    b.turn(SPLASH, switch(1))?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}
