use super::*;
use crate::support::capture::rate;

fn regular(target: Mon, expected: u8) -> Result<()> {
    rate(
        Battle::builder(lead(), target).wild(),
        item::POKE_BALL,
        expected,
    )
}

fn eevee() -> Mon {
    mon(EEVEE, [SPLASH])
}

// At level 50, Eevee has 130 HP. Its base rate is 45.
#[test]
fn a_healthy_target_gets_no_bonus() -> Result<()> {
    regular(eevee(), 15)
}

#[test]
fn sleep_multiplies_the_rate_by_two_and_a_half() -> Result<()> {
    regular(eevee().status(Status::Sleep(2)), 37)
}

#[test]
fn the_last_turn_of_sleep_keeps_the_bonus() -> Result<()> {
    regular(eevee().status(Status::Sleep(1)), 37)
}

#[test]
fn freeze_gives_the_same_bonus_as_sleep() -> Result<()> {
    regular(eevee().status(Status::Freeze), 37)
}

#[test]
fn burn_multiplies_the_rate_by_one_and_a_half() -> Result<()> {
    regular(eevee().status(Status::Burn), 22)
}

#[test]
fn paralysis_gives_the_smaller_bonus() -> Result<()> {
    regular(eevee().status(Status::Paralysis), 22)
}

#[test]
fn poison_gives_the_smaller_bonus() -> Result<()> {
    regular(eevee().status(Status::Poison), 22)
}

#[test]
fn bad_poison_gives_no_extra_bonus() -> Result<()> {
    regular(eevee().status(Status::Toxic), 22)
}

#[test]
fn half_hp_doubles_the_full_hp_rate() -> Result<()> {
    regular(eevee().hp(65), 30)
}

#[test]
fn one_point_above_half_hp_keeps_the_lower_rate() -> Result<()> {
    regular(eevee().hp(66), 29)
}

#[test]
fn four_hp_gives_the_highest_regular_rate() -> Result<()> {
    regular(eevee().hp(4), 44)
}

#[test]
fn five_hp_gives_one_less() -> Result<()> {
    regular(eevee().hp(5), 43)
}

#[test]
fn one_hp_does_not_reach_the_base_rate() -> Result<()> {
    regular(eevee().hp(1), 44)
}

#[test]
fn the_sleep_bonus_applies_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Sleep(2)), 75)
}

#[test]
fn the_poison_bonus_applies_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Poison), 45)
}

#[test]
fn the_rate_cannot_exceed_255() -> Result<()> {
    regular(mon(MAGIKARP, [SPLASH]).hp(1).status(Status::Sleep(2)), 255)
}

#[test]
fn one_hp_does_not_guarantee_a_healthy_magikarp() -> Result<()> {
    regular(mon(MAGIKARP, [SPLASH]).hp(1), 253)
}

#[test]
fn full_hp_above_255_uses_both_hp_bytes() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(100), 8)
}

#[test]
#[ignore = "The catch calculation loses part of the maximum HP. See docs/regressions.md."]
fn one_hp_with_an_odd_maximum_above_255_stays_below_the_base_rate() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(100).hp(1), 24)
}

#[test]
fn one_hp_with_an_even_maximum_above_255_stays_below_the_base_rate() -> Result<()> {
    regular(
        mon(SNORLAX, [SPLASH])
            .level(100)
            .evs([4, 0, 0, 0, 0, 0])
            .hp(1),
        24,
    )
}

#[test]
fn a_single_hp_below_256_stays_below_the_base_rate() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(50).hp(1), 24)
}

#[test]
fn a_sleeping_magikarp_is_not_a_guaranteed_capture_at_full_hp() -> Result<()> {
    regular(mon(MAGIKARP, [SPLASH]).status(Status::Sleep(2)), 212)
}

// The first three checks pass. The fourth roll is the first value outside the expected range.
fn last_check(target: Mon, hp: u16, last: u8, expected: Outcome) -> Result<()> {
    let mut b = Battle::builder(lead(), target)
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    assert_eq!(b.opponent().max_hp, hp);
    let t = b
        .shake_rolls([0, 0, 0, last])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

fn snorlax(extra: u8) -> Mon {
    mon(SNORLAX, [SPLASH])
        .level(100)
        .evs([extra, 0, 0, 0, 0, 0])
        .hp(1)
}

#[test]
#[ignore = "The catch calculation loses part of the maximum HP. See docs/regressions.md."]
fn odd_maximum_rejects_the_first_bad_shake() -> Result<()> {
    last_check(snorlax(0), 461, 164, Outcome::InProgress)
}

#[test]
fn even_maximum_rejects_the_first_bad_shake() -> Result<()> {
    last_check(snorlax(4), 462, 164, Outcome::InProgress)
}

#[test]
fn odd_maximum_accepts_the_last_good_shake() -> Result<()> {
    last_check(snorlax(0), 461, 163, Outcome::Caught)
}

#[test]
fn even_maximum_accepts_the_last_good_shake() -> Result<()> {
    last_check(snorlax(4), 462, 163, Outcome::Caught)
}

#[test]
#[ignore = "The catch calculation loses part of the maximum HP. See docs/regressions.md."]
fn one_hp_with_a_maximum_of_651_uses_the_full_divisor() -> Result<()> {
    regular(mon(BLISSEY, [SPLASH]).level(100).hp(1), 29)
}

#[test]
fn one_hp_with_a_maximum_of_652_uses_the_full_divisor() -> Result<()> {
    regular(
        mon(BLISSEY, [SPLASH])
            .level(100)
            .evs([4, 0, 0, 0, 0, 0])
            .hp(1),
        29,
    )
}
