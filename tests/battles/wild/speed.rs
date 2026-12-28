use super::*;

// At 50 and 150 Speed, floor(50 × 32 / floor(150 / 4)) gives 43.
// Crystal accepts the limit. Each consecutive failure adds 30.
fn attempt(failures: u8, roll: u8, expected: Outcome) -> Result<()> {
    let mut b = slow()?;
    assert_eq!((b.player().speed, b.opponent().speed), (50, 150));
    for _ in 0..failures {
        let t = b.rolls([255]).turn(Run, SPLASH)?;
        assert_eq!(t.after.outcome, Outcome::InProgress);
    }
    let t = b.rolls([roll]).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn the_first_attempt_succeeds_at_the_limit() -> Result<()> {
    attempt(0, 43, Outcome::Escaped)
}

#[test]
fn the_first_attempt_fails_above_the_limit() -> Result<()> {
    attempt(0, 44, Outcome::InProgress)
}

#[test]
fn one_failure_increases_the_limit_by_thirty() -> Result<()> {
    attempt(1, 73, Outcome::Escaped)
}

#[test]
fn one_failure_is_insufficient_on_roll_74() -> Result<()> {
    attempt(1, 74, Outcome::InProgress)
}

#[test]
fn two_failures_increase_the_limit_by_sixty() -> Result<()> {
    attempt(2, 103, Outcome::Escaped)
}

#[test]
fn two_failures_are_insufficient_on_roll_104() -> Result<()> {
    attempt(2, 104, Outcome::InProgress)
}

#[test]
fn a_move_resets_the_escape_bonus() -> Result<()> {
    let mut b = slow()?;
    b.rolls([255]).turn(Run, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.rolls([73]).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn an_equal_speed_permits_escape_without_a_roll() -> Result<()> {
    let mut b = Battle::wild(mon(MEW, [SPLASH]), mon(MEW, [SPLASH]))?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn one_less_speed_can_prevent_escape() -> Result<()> {
    let mut b = Battle::wild(
        mon(MEW, [SPLASH]),
        mon(MEW, [SPLASH]).evs([0, 0, 0, 4, 0, 0]),
    )?;
    assert_eq!(b.player().speed + 1, b.opponent().speed);
    let t = b.rolls([255]).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn an_attack_after_failed_escape_can_end_the_battle() -> Result<()> {
    let mut b = Battle::wild(
        mon(SLOWPOKE, [SPLASH]).level(20).hp(40),
        mon(GASTLY, [DRAGON_RAGE]).level(20),
    )?;
    let t = b.rolls([255]).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn one_extra_hp_permits_another_escape_attempt() -> Result<()> {
    let mut b = Battle::wild(
        mon(SLOWPOKE, [SPLASH]).level(20).hp(41),
        mon(GASTLY, [DRAGON_RAGE]).level(20),
    )?;
    let t = b.rolls([255]).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}
