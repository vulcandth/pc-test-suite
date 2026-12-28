use super::*;

// A full HP Magikarp gives a rate of 85. Start with the first N species in the Pokédex.
fn throw(
    count: usize,
    charm: bool,
    roll: u8,
    shakes: &[u8],
) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut setup = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]))
        .wild()
        .caught_species(Species::ALL[..count].iter().copied())
        .bag([(item::POKE_BALL, 1)]);
    if charm {
        setup = setup.catch_charm();
    }
    let mut b = setup.start()?;
    let t = b
        .critical_capture_roll(roll)
        .shake_rolls(shakes.iter().copied())
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    Ok((b, t))
}

fn limit(count: usize, expected: u8) -> Result<()> {
    let (_b, t) = throw(count, false, 255, &[255])?;
    let c = t.capture.expect("throw");
    assert_eq!(c.owned as usize, count);
    assert_eq!(c.critical_limit, expected);
    Ok(())
}

#[test]
fn a_count_of_30_sets_the_limit_to_0() -> Result<()> {
    limit(30, 0)
}

#[test]
fn a_count_of_31_sets_the_limit_to_7() -> Result<()> {
    limit(31, 7)
}

#[test]
fn a_count_of_100_sets_the_limit_to_7() -> Result<()> {
    limit(100, 7)
}

#[test]
fn a_count_of_101_sets_the_limit_to_14() -> Result<()> {
    limit(101, 14)
}

#[test]
fn a_count_of_150_sets_the_limit_to_14() -> Result<()> {
    limit(150, 14)
}

#[test]
fn a_count_of_151_sets_the_limit_to_21() -> Result<()> {
    limit(151, 21)
}

#[test]
fn a_count_of_200_sets_the_limit_to_21() -> Result<()> {
    limit(200, 21)
}

#[test]
fn a_count_of_201_sets_the_limit_to_28() -> Result<()> {
    limit(201, 28)
}

#[test]
fn a_count_of_250_sets_the_limit_to_28() -> Result<()> {
    limit(250, 28)
}

#[test]
fn a_count_of_251_sets_the_limit_to_35() -> Result<()> {
    limit(251, 35)
}

#[test]
fn the_first_tier_cannot_trigger_a_critical_capture() -> Result<()> {
    let (_b, t) = throw(30, false, 0, &[255])?;
    assert!(!t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn one_more_registration_enables_critical_captures() -> Result<()> {
    let (_b, t) = throw(31, false, 0, &[255])?;
    assert!(t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn a_critical_capture_needs_one_good_check() -> Result<()> {
    let (_b, t) = throw(31, false, 6, &[207])?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), 1);
    Ok(())
}

#[test]
fn one_more_point_requires_four_checks() -> Result<()> {
    let (_b, t) = throw(31, false, 7, &[207; 4])?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), 4);
    Ok(())
}

#[test]
fn a_critical_capture_can_fail() -> Result<()> {
    let (_b, t) = throw(31, false, 6, &[208])?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert!(t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn a_normal_capture_can_fail_after_the_first_shake() -> Result<()> {
    let (_b, t) = throw(31, false, 7, &[207, 208])?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), 2);
    Ok(())
}

#[test]
fn the_charm_doubles_the_critical_capture_limit() -> Result<()> {
    let (_b, t) = throw(31, true, 13, &[255])?;
    assert_eq!(t.capture.expect("throw").critical_limit, 14);
    Ok(())
}

#[test]
fn the_charm_does_not_raise_the_shake_limit() -> Result<()> {
    let (_b, t) = throw(31, true, 13, &[255])?;
    assert_eq!(t.capture.expect("throw").shake_limit, Some(208));
    Ok(())
}

#[test]
fn the_charm_allows_the_last_roll_below_fourteen() -> Result<()> {
    let (_b, t) = throw(31, true, 13, &[255])?;
    assert!(t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn the_charm_does_not_allow_fourteen() -> Result<()> {
    let (_b, t) = throw(31, true, 14, &[255])?;
    assert!(!t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn the_same_roll_fails_without_the_charm() -> Result<()> {
    let (_b, t) = throw(31, false, 13, &[255])?;
    assert!(!t.capture.expect("throw").critical);
    Ok(())
}

#[test]
fn the_charm_does_not_create_a_bonus_in_the_first_tier() -> Result<()> {
    let (_b, t) = throw(30, true, 0, &[255])?;
    assert_eq!(t.capture.expect("throw").critical_limit, 0);
    Ok(())
}

// With 31 species, use floor(final rate / 12). The final rate cannot exceed 255.
fn capped(hp: u16) -> Result<(Battle, Capture)> {
    let mut b = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]).hp(hp))
        .wild()
        .caught_species(Species::ALL[..31].iter().copied())
        .bag([(item::ULTRA_BALL, 1)])
        .start()?;
    assert_eq!(b.opponent().max_hp, 95);
    let t = b
        .critical_capture_roll(21)
        .turn(use_item(item::ULTRA_BALL), SPLASH)?;
    assert_eq!(t.catch_rate, Some(255));
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok((b, t.capture.expect("Ultra Ball")))
}

#[test]
fn the_limit_at_the_exact_rate_cap_is_21() -> Result<()> {
    let (_b, c) = capped(71)?;
    assert_eq!(c.critical_limit, 21);
    Ok(())
}

#[test]
#[ignore = "The critical capture uses the rate before the limit of 255. See docs/regressions.md."]
fn the_limit_above_the_rate_cap_stays_at_21() -> Result<()> {
    let (_b, c) = capped(68)?;
    assert_eq!(c.critical_limit, 21);
    Ok(())
}

#[test]
fn roll_21_is_not_critical_at_69_hp() -> Result<()> {
    let (_b, c) = capped(69)?;
    assert!(!c.critical);
    Ok(())
}

#[test]
#[ignore = "The critical capture uses the rate before the limit of 255. See docs/regressions.md."]
fn roll_21_is_not_critical_at_68_hp() -> Result<()> {
    let (_b, c) = capped(68)?;
    assert!(!c.critical);
    Ok(())
}

#[test]
fn a_throw_at_the_cap_skips_random_shakes() -> Result<()> {
    let (_b, c) = capped(71)?;
    assert_eq!(c.shake_rolls.len(), 0);
    Ok(())
}

#[test]
fn a_throw_above_the_cap_skips_random_shakes() -> Result<()> {
    let (_b, c) = capped(68)?;
    assert_eq!(c.shake_rolls.len(), 0);
    Ok(())
}
