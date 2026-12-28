use super::*;

fn award(mode: Experience, level: u8) -> Result<(Battle, u32)> {
    let mut b = Battle::builder(mon(MEW, [QUICK_ATTACK]).level(level), foe().level(20).hp(1))
        .wild()
        .experience(mode)
        .start()?;
    let start = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    let gain = b.experience(Player, 1)? - start;
    Ok((b, gain))
}

#[test]
fn fixed_award_for_the_same_level() -> Result<()> {
    let (_b, amount) = award(Experience::Fixed, 20)?;
    assert_eq!(amount, 57);
    Ok(())
}

#[test]
fn fixed_award_for_a_higher_level() -> Result<()> {
    let (_b, amount) = award(Experience::Fixed, 40)?;
    assert_eq!(amount, 57);
    Ok(())
}

#[test]
fn scaling_gives_less_to_a_higher_level() -> Result<()> {
    let (_same, normal) = award(Experience::Scaled, 20)?;
    let (_high, amount) = award(Experience::Scaled, 40)?;
    assert!(amount < normal && amount > 0);
    Ok(())
}

#[test]
fn scaling_gives_more_to_a_lower_level() -> Result<()> {
    let (_same, normal) = award(Experience::Scaled, 20)?;
    let (_low, amount) = award(Experience::Scaled, 10)?;
    assert!(amount > normal);
    Ok(())
}

#[test]
fn the_off_option_gives_no_award() -> Result<()> {
    let (_b, amount) = award(Experience::Off, 20)?;
    assert_eq!(amount, 0);
    Ok(())
}

#[test]
fn a_scaled_award_can_trigger_evolution() -> Result<()> {
    let mut b = Battle::builder(
        mon(BULBASAUR, [QUICK_ATTACK]).level(15).xp_to_next(1),
        foe().level(5).hp(1),
    )
    .experience(Experience::Scaled)
    .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}
