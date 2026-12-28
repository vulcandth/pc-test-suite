use super::*;

fn koffing(ability: Ability, item: Item) -> Mon {
    mon(KOFFING, [SPLASH]).ability(ability).item(item)
}
fn balloon(held: Item) -> Mon {
    mon(EEVEE, [SPLASH]).item(held)
}
fn bird(held: Item) -> Mon {
    mon(PIDGEY, [SPLASH]).item(held)
}

#[test]
fn levitate_prevents_spikes_damage() -> Result<()> {
    let b = enter(koffing(ability::LEVITATE, item::NO_ITEM), SPIKES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn stench_does_not_prevent_spikes_damage() -> Result<()> {
    let b = enter(koffing(ability::STENCH, item::NO_ITEM), SPIKES)?;
    assert_eq!(
        b.opponent().hp,
        b.opponent().max_hp - b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn a_poison_type_with_levitate_leaves_toxic_spikes() -> Result<()> {
    let b = enter(koffing(ability::LEVITATE, item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_poison_type_without_levitate_absorbs_toxic_spikes() -> Result<()> {
    let b = enter(koffing(ability::STENCH, item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn an_iron_ball_grounds_a_poison_type_with_levitate() -> Result<()> {
    let b = enter(koffing(ability::LEVITATE, item::IRON_BALL), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 0);
    Ok(())
}

#[test]
fn an_iron_ball_exposes_a_holder_with_levitate_to_spikes() -> Result<()> {
    let b = enter(koffing(ability::LEVITATE, item::IRON_BALL), SPIKES)?;
    assert_eq!(
        b.opponent().hp,
        b.opponent().max_hp - b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn an_iron_ball_exposes_a_flying_type_to_spikes() -> Result<()> {
    let b = enter(bird(item::IRON_BALL), SPIKES)?;
    assert_eq!(
        b.opponent().hp,
        b.opponent().max_hp - b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn a_flying_type_avoids_spikes_without_an_iron_ball() -> Result<()> {
    let b = enter(bird(item::NO_ITEM), SPIKES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn an_iron_ball_exposes_a_flying_type_to_toxic_spikes() -> Result<()> {
    let b = enter(bird(item::IRON_BALL), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn a_flying_type_avoids_poison_without_an_iron_ball() -> Result<()> {
    let b = enter(bird(item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn an_air_balloon_prevents_spikes_damage() -> Result<()> {
    let b = enter(balloon(item::AIR_BALLOON), SPIKES)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn spikes_damage_the_same_member_without_a_balloon() -> Result<()> {
    let b = enter(balloon(item::NO_ITEM), SPIKES)?;
    assert_eq!(
        b.opponent().hp,
        b.opponent().max_hp - b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn an_air_balloon_prevents_poison() -> Result<()> {
    let b = enter(balloon(item::AIR_BALLOON), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn toxic_spikes_poison_the_same_member_without_a_balloon() -> Result<()> {
    let b = enter(balloon(item::NO_ITEM), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn entry_hazards_do_not_pop_the_balloon() -> Result<()> {
    let b = switch_in(Player, balloon(item::AIR_BALLOON), &[SPIKES, TOXIC_SPIKES])?;
    assert_eq!(b.player().item, item::AIR_BALLOON);
    Ok(())
}

#[test]
fn a_direct_hit_after_entry_pops_the_balloon() -> Result<()> {
    let mut b = setup(
        Player,
        mon(EEVEE, [SPIKES, TACKLE]),
        balloon(item::AIR_BALLOON),
        &[SPIKES],
    )?;
    b.turn(switch(2), TACKLE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_steel_type_avoids_poison() -> Result<()> {
    let b = enter(mon(STEELIX, [SPLASH]), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn a_steel_type_leaves_toxic_spikes_on_the_field() -> Result<()> {
    let b = enter(mon(STEELIX, [SPLASH]), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn an_existing_burn_prevents_poison() -> Result<()> {
    let b = enter(mon(EEVEE, [SPLASH]).status(Status::Burn), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn absorption_leaves_ordinary_spikes_on_the_field() -> Result<()> {
    let b = switch_in(
        Opponent,
        koffing(ability::STENCH, item::NO_ITEM),
        &[SPIKES, TOXIC_SPIKES],
    )?;
    assert_eq!(
        b.opponent().toxic_spikes,
        0,
        "the Poison type must remove Toxic Spikes first"
    );
    assert_eq!(b.opponent().spikes, 1);
    Ok(())
}
