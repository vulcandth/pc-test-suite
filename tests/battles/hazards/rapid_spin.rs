use super::*;

fn spinner(ability: Ability) -> Mon {
    mon(FERALIGATR, [RAPID_SPIN, SPLASH, TACKLE, TOXIC_SPIKES]).ability(ability)
}
fn spin(ability: Ability, hazard: Move) -> Result<Battle> {
    let mut b = Battle::new(spinner(ability), setter())?;
    b.turn(SPLASH, hazard)?;
    b.turn(RAPID_SPIN, SPLASH)?;
    Ok(b)
}

#[test]
fn a_hit_adds_one_speed_stage() -> Result<()> {
    let b = spin(ability::TORRENT, SPIKES)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn sheer_force_prevents_the_speed_boost() -> Result<()> {
    let b = spin(ability::SHEER_FORCE, SPIKES)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn a_hit_removes_spikes() -> Result<()> {
    let b = spin(ability::TORRENT, SPIKES)?;
    assert_eq!(b.player().spikes, 0);
    Ok(())
}

#[test]
#[ignore = "Sheer Force does not prevent removal. See docs/regressions.md."]
fn sheer_force_leaves_spikes_on_the_field() -> Result<()> {
    let b = spin(ability::SHEER_FORCE, SPIKES)?;
    assert_eq!(b.player().spikes, 1);
    Ok(())
}

#[test]
fn a_hit_removes_toxic_spikes() -> Result<()> {
    let b = spin(ability::TORRENT, TOXIC_SPIKES)?;
    assert_eq!(b.player().toxic_spikes, 0);
    Ok(())
}

#[test]
#[ignore = "Sheer Force does not prevent removal. See docs/regressions.md."]
fn sheer_force_leaves_toxic_spikes_on_the_field() -> Result<()> {
    let b = spin(ability::SHEER_FORCE, TOXIC_SPIKES)?;
    assert_eq!(b.player().toxic_spikes, 1);
    Ok(())
}

#[test]
fn a_hit_leaves_the_opposing_layers() -> Result<()> {
    let mut b = Battle::new(spinner(ability::TORRENT), setter())?;
    b.turn(TOXIC_SPIKES, TOXIC_SPIKES)?;
    b.turn(RAPID_SPIN, SPLASH)?;
    assert_eq!(b.opponent().toxic_spikes, 1);
    Ok(())
}

#[test]
fn a_hit_removes_all_layers_of_toxic_spikes() -> Result<()> {
    let mut b = Battle::new(spinner(ability::TORRENT), setter())?;
    b.turn(SPLASH, TOXIC_SPIKES)?;
    b.turn(SPLASH, TOXIC_SPIKES)?;
    b.turn(RAPID_SPIN, SPLASH)?;
    assert_eq!(b.player().toxic_spikes, 0);
    Ok(())
}

#[test]
fn protect_prevents_removal() -> Result<()> {
    let mut b = Battle::new(
        spinner(ability::TORRENT),
        mon(EEVEE, [TOXIC_SPIKES, PROTECT]),
    )?;
    b.turn(SPLASH, TOXIC_SPIKES)?;
    b.turn(RAPID_SPIN, PROTECT)?;
    assert_eq!(b.player().toxic_spikes, 1);
    Ok(())
}

#[test]
fn protect_prevents_the_speed_boost() -> Result<()> {
    let mut b = Battle::new(spinner(ability::TORRENT), mon(EEVEE, [PROTECT]))?;
    b.turn(RAPID_SPIN, PROTECT)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn a_hit_still_raises_speed_on_a_clear_field() -> Result<()> {
    let b = spin(ability::TORRENT, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn an_immune_target_prevents_the_speed_boost() -> Result<()> {
    let mut b = Battle::new(spinner(ability::TORRENT), mon(GASTLY, [SPLASH]))?;
    b.turn(RAPID_SPIN, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn an_ordinary_hit_removes_leech_seed() -> Result<()> {
    let mut b = Battle::new(
        spinner(ability::TORRENT),
        mon(BULBASAUR, [LEECH_SEED, SPLASH]),
    )?;
    b.roll_in(100, 0).turn(SPLASH, LEECH_SEED)?;
    assert!(b.player().seeded());
    b.turn(RAPID_SPIN, SPLASH)?;
    assert!(!b.player().seeded());
    Ok(())
}

#[test]
#[ignore = "Sheer Force does not prevent removal. See docs/regressions.md."]
fn sheer_force_keeps_leech_seed_active() -> Result<()> {
    let mut b = Battle::new(
        spinner(ability::SHEER_FORCE),
        mon(BULBASAUR, [LEECH_SEED, SPLASH]),
    )?;
    b.roll_in(100, 0).turn(SPLASH, LEECH_SEED)?;
    assert!(b.player().seeded());
    b.turn(RAPID_SPIN, SPLASH)?;
    assert!(
        b.player().seeded(),
        "Leech Seed ended after Rapid Spin with Sheer Force"
    );
    Ok(())
}

#[test]
fn an_ordinary_hit_releases_the_user_from_wrap() -> Result<()> {
    let mut b = Battle::new(spinner(ability::TORRENT), mon(DRATINI, [WRAP, SPLASH]))?;
    b.roll_in(100, 0).turn(SPLASH, WRAP)?;
    assert!(b.player().wrap_turns > 0);
    b.turn(RAPID_SPIN, SPLASH)?;
    assert_eq!(b.player().wrap_turns, 0);
    Ok(())
}

#[test]
#[ignore = "Sheer Force does not prevent removal. See docs/regressions.md."]
fn sheer_force_keeps_wrap_active() -> Result<()> {
    let mut b = Battle::new(spinner(ability::SHEER_FORCE), mon(DRATINI, [WRAP, SPLASH]))?;
    b.roll_in(100, 0).turn(SPLASH, WRAP)?;
    assert!(b.player().wrap_turns > 0);
    b.turn(RAPID_SPIN, SPLASH)?;
    assert!(
        b.player().wrap_turns > 0,
        "Wrap ended after Rapid Spin with Sheer Force"
    );
    Ok(())
}
