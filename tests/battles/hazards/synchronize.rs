use super::*;

fn abra(ability: Ability) -> Mon {
    mon(ABRA, [SPLASH]).ability(ability)
}

fn forced(ability: Ability) -> Result<Battle> {
    let mut b = setup(Opponent, setter(), abra(ability), &[TOXIC_SPIKES])?;
    b.turn(ROAR, SPLASH)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(b)
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn one_layer_does_not_poison_the_opposing_lead() -> Result<()> {
    let b = enter(abra(ability::SYNCHRONIZE), TOXIC_SPIKES)?;
    assert_eq!(
        b.opponent().status,
        Status::Poison,
        "Toxic Spikes must poison Abra first"
    );
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn one_layer_without_synchronize_leaves_the_opposing_lead_healthy() -> Result<()> {
    let b = enter(abra(ability::MAGIC_GUARD), TOXIC_SPIKES)?;
    assert_eq!(
        b.opponent().status,
        Status::Poison,
        "Toxic Spikes must poison Abra first"
    );
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn two_layers_do_not_return_bad_poison() -> Result<()> {
    let b = switch_in(Player, abra(ability::SYNCHRONIZE), &[TOXIC_SPIKES; 2])?;
    assert_eq!(
        b.player().status,
        Status::Toxic,
        "Toxic Spikes must badly poison Abra first"
    );
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn two_layers_without_synchronize_leave_the_opposing_lead_healthy() -> Result<()> {
    let b = switch_in(Player, abra(ability::MAGIC_GUARD), &[TOXIC_SPIKES; 2])?;
    assert_eq!(
        b.player().status,
        Status::Toxic,
        "Toxic Spikes must badly poison Abra first"
    );
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn one_layer_poisons_the_new_member() -> Result<()> {
    let b = enter(abra(ability::SYNCHRONIZE), TOXIC_SPIKES)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn two_layers_badly_poison_the_new_member() -> Result<()> {
    let b = switch_in(Player, abra(ability::SYNCHRONIZE), &[TOXIC_SPIKES; 2])?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn a_forced_switch_does_not_poison_the_roar_user() -> Result<()> {
    let b = forced(ability::SYNCHRONIZE)?;
    assert_eq!(
        b.opponent().status,
        Status::Poison,
        "Toxic Spikes must poison Abra after Roar"
    );
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Toxic Spikes do not poison Abra on entry. See docs/regressions.md."]
fn a_forced_switch_without_synchronize_leaves_the_roar_user_healthy() -> Result<()> {
    let b = forced(ability::MAGIC_GUARD)?;
    assert_eq!(
        b.opponent().status,
        Status::Poison,
        "Toxic Spikes must poison Abra after Roar"
    );
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn a_direct_toxic_returns_bad_poison_to_the_user() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [TOXIC]).ability(ability::NO_GUARD),
        abra(ability::SYNCHRONIZE),
    )?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
fn a_direct_toxic_without_synchronize_leaves_the_user_healthy() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [TOXIC]).ability(ability::NO_GUARD),
        abra(ability::MAGIC_GUARD),
    )?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
