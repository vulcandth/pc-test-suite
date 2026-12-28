use super::*;
use ability::{CHLOROPHYLL, EARLY_BIRD, MAGIC_GUARD, NEUTRALIZING_GAS, PARENTAL_BOND};

fn innards() -> Ability {
    Ability::from_name("INNARDS_OUT").expect("This revision must have Innards Out")
}

// Dragon Rage removes 40 HP. With Parental Bond, a second hit can remove up to 40 more.
fn strike_count(
    side: Side,
    source: Ability,
    defense: Ability,
    hp: u16,
    expected: u16,
    cost: u16,
) -> Result<()> {
    let species = match source {
        NEUTRALIZING_GAS => KOFFING,
        MAGIC_GUARD => CLEFAIRY,
        _ => KANGASKHAN,
    };
    let user = mon(species, [DRAGON_RAGE]).ability(source);
    let target = mon(VICTREEBEL, [SPLASH]).hp(hp).ability(defense);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(
        t.hits.len(),
        if source == PARENTAL_BOND && hp > 40 {
            2
        } else {
            1
        }
    );
    assert_eq!(t.hits.iter().map(Hit::damage).sum::<u16>(), hp - expected);
    assert_eq!(t.after.active(side.other()).hp, expected);
    let user = t.after.active(side);
    assert_eq!(user.max_hp - user.hp, cost);
    Ok(())
}

fn residual(side: Side, ability: Ability) -> Result<()> {
    let target = mon(VICTREEBEL, [SPLASH])
        .hp(2)
        .status(Status::Burn)
        .ability(ability);
    let mut b = battle(side, mon(MEW, [SPLASH]), target)?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert!(t.after.active(side.other()).fainted());
    assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
    Ok(())
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn player_a_noncontact_hit_costs_the_last_seventeen_hp() -> Result<()> {
    strike_count(Player, EARLY_BIRD, innards(), 17, 0, 17)
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn player_a_second_hit_costs_the_total_loss() -> Result<()> {
    strike_count(Player, PARENTAL_BOND, innards(), 53, 0, 53)
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn player_magic_guard_prevents_damage_from_the_knockout() -> Result<()> {
    strike_count(Player, MAGIC_GUARD, innards(), 17, 0, 0)
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn opponent_a_noncontact_hit_costs_the_last_seventeen_hp() -> Result<()> {
    strike_count(Opponent, EARLY_BIRD, innards(), 17, 0, 17)
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn opponent_a_second_hit_costs_the_total_loss() -> Result<()> {
    strike_count(Opponent, PARENTAL_BOND, innards(), 53, 0, 53)
}

#[test]
#[ignore = "The game stops at Crash when Innards Out activates. See docs/regressions.md."]
fn opponent_magic_guard_prevents_damage_from_the_knockout() -> Result<()> {
    strike_count(Opponent, MAGIC_GUARD, innards(), 17, 0, 0)
}
both_sides!(
    chlorophyll_spares_the_attacker,
    strike_count(EARLY_BIRD, CHLOROPHYLL, 17, 0, 0)
);
both_sides!(
    chlorophyll_spares_the_attacker_after_two_hits,
    strike_count(PARENTAL_BOND, CHLOROPHYLL, 53, 0, 0)
);
both_sides!(
    a_single_hit_leaves_thirteen_hp,
    strike_count(EARLY_BIRD, innards(), 53, 13, 0)
);
both_sides!(
    two_hits_leave_one_hp,
    strike_count(PARENTAL_BOND, innards(), 81, 1, 0)
);
both_sides!(
    neutralizing_gas_suppresses_innards_out,
    strike_count(NEUTRALIZING_GAS, innards(), 17, 0, 0)
);
both_sides!(
    magic_guard_against_chlorophyll,
    strike_count(MAGIC_GUARD, CHLOROPHYLL, 17, 0, 0)
);
both_sides!(burn_does_not_trigger_innards_out, residual(innards()));
both_sides!(burn_does_not_trigger_chlorophyll, residual(CHLOROPHYLL));
