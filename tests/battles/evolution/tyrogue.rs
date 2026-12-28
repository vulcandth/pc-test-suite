//! Tyrogue compares Attack with Defense at level 20. Without EVs it compares the two DVs.
use super::*;
use Effort::*;

fn evolve(timing: Evolution, effort: Effort, lead: Mon, expected: Species) -> Result<()> {
    let b = level_gain(trainer(lead, timing).effort(effort), timing)?;
    check_species(&b, timing, expected)
}

fn stats(
    timing: Evolution,
    effort: Effort,
    attack: u8,
    defense: u8,
    expected: Species,
) -> Result<()> {
    let user = candidate(TYROGUE)
        .level(19)
        .dvs([15, attack, defense, 15, 15, 15]);
    evolve(timing, effort, user, expected)
}

both_timings!(classic_with_higher_attack, stats(Classic, 15, 0, HITMONLEE));
both_timings!(
    classic_with_higher_defense,
    stats(Classic, 0, 15, HITMONCHAN)
);
both_timings!(classic_with_equal_stats, stats(Classic, 15, 15, HITMONTOP));

both_timings!(modern_with_higher_attack, stats(Modern, 15, 0, HITMONLEE));
both_timings!(modern_with_higher_defense, stats(Modern, 0, 15, HITMONCHAN));
both_timings!(modern_with_equal_stats, stats(Modern, 15, 15, HITMONTOP));

both_timings!(off_with_higher_attack, stats(Off, 15, 0, HITMONLEE));
both_timings!(off_with_higher_defense, stats(Off, 0, 15, HITMONCHAN));
both_timings!(off_with_equal_stats, stats(Off, 15, 15, HITMONTOP));

// Rounding gives equal stats at level 20. The DVs differ by one.
both_timings!(
    rounding_can_make_attack_and_defense_equal,
    stats(Modern, 14, 13, HITMONTOP)
);
both_timings!(
    without_evs_the_higher_attack_dv_wins,
    stats(Off, 14, 13, HITMONLEE)
);
both_timings!(
    rounding_can_hide_a_higher_defense_dv,
    stats(Modern, 13, 14, HITMONTOP)
);
both_timings!(
    without_evs_the_higher_defense_dv_wins,
    stats(Off, 13, 14, HITMONCHAN)
);

fn nature_check(
    timing: Evolution,
    effort: Effort,
    nature: Nature,
    expected: Species,
) -> Result<()> {
    let user = candidate(TYROGUE).level(19).nature(nature);
    evolve(timing, effort, user, expected)
}

both_timings!(
    adamant_increases_attack,
    nature_check(Modern, nature::ADAMANT, HITMONLEE)
);
both_timings!(
    adamant_cannot_break_a_dv_tie,
    nature_check(Off, nature::ADAMANT, HITMONTOP)
);
both_timings!(
    bold_increases_defense,
    nature_check(Modern, nature::BOLD, HITMONCHAN)
);
both_timings!(
    bold_cannot_break_a_dv_tie,
    nature_check(Off, nature::BOLD, HITMONTOP)
);

fn trained(
    timing: Evolution,
    effort: Effort,
    attack: u8,
    defense: u8,
    expected: Species,
) -> Result<()> {
    let user = candidate(TYROGUE)
        .level(19)
        .evs([0, attack, defense, 0, 0, 0]);
    evolve(timing, effort, user, expected)
}

both_timings!(
    attack_evs_select_hitmonlee,
    trained(Modern, 252, 0, HITMONLEE)
);
both_timings!(
    defense_evs_select_hitmonchan,
    trained(Modern, 0, 252, HITMONCHAN)
);
both_timings!(
    equal_evs_select_hitmontop,
    trained(Modern, 252, 252, HITMONTOP)
);
both_timings!(
    disabled_attack_evs_do_not_select_hitmonlee,
    trained(Off, 252, 0, HITMONTOP)
);
both_timings!(
    disabled_defense_evs_do_not_select_hitmonchan,
    trained(Off, 0, 252, HITMONTOP)
);

both_timings!(
    level_19_is_too_early,
    evolve(Modern, candidate(TYROGUE).level(18), TYROGUE)
);
both_timings!(
    level_21_is_still_eligible,
    evolve(Modern, candidate(TYROGUE).level(20), HITMONTOP)
);
