use super::*;

fn status(ability: Ability, action: impl Into<Action>, expected: Status) -> Result<()> {
    let mut b = wild(
        mon(STARYU, [QUICK_ATTACK])
            .ability(ability)
            .status(Status::Burn),
    )?;
    b.turn(action, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.status, expected);
    Ok(())
}

#[test]
fn natural_cure_heals_a_burn_after_victory() -> Result<()> {
    status(ability::NATURAL_CURE, QUICK_ATTACK, Status::Healthy)
}

#[test]
fn illuminate_leaves_a_burn_after_victory() -> Result<()> {
    status(ability::ILLUMINATE, QUICK_ATTACK, Status::Burn)
}

#[test]
fn natural_cure_heals_a_burn_after_capture() -> Result<()> {
    status(
        ability::NATURAL_CURE,
        use_item(item::MASTER_BALL),
        Status::Healthy,
    )
}

#[test]
fn illuminate_leaves_a_burn_after_capture() -> Result<()> {
    status(
        ability::ILLUMINATE,
        use_item(item::MASTER_BALL),
        Status::Burn,
    )
}

fn exp() -> Result<Battle> {
    Battle::builder(
        mon(BULBASAUR, [QUICK_ATTACK]).level(15).xp_to_next(1),
        target(),
    )
    .wild()
    .bag([(item::MASTER_BALL, 1)])
    .evolution(Evolution::AfterBattle)
    .start()
}
#[test]
fn a_capture_awards_experience() -> Result<()> {
    let mut b = exp()?;
    let xp = b.experience(Player, 1)?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert!(b.experience(Player, 1)? > xp);
    Ok(())
}

#[test]
fn escape_awards_no_experience() -> Result<()> {
    let mut b = exp()?;
    let xp = b.experience(Player, 1)?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.experience(Player, 1)?, xp);
    Ok(())
}

#[test]
fn the_capture_level_allows_evolution() -> Result<()> {
    let mut b = exp()?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn escape_does_not_trigger_evolution() -> Result<()> {
    let mut b = exp()?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, BULBASAUR);
    Ok(())
}

#[test]
fn a_capture_awards_no_experience_when_off() -> Result<()> {
    let mut b = wild(lead())?;
    let xp = b.experience(Player, 1)?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(b.experience(Player, 1)?, xp);
    Ok(())
}

#[test]
fn a_knockout_awards_no_experience_when_off() -> Result<()> {
    let mut b = wild(lead())?;
    let xp = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 1)?, xp);
    Ok(())
}
