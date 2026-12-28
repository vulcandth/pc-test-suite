use super::*;
use ability::{INSOMNIA, PRESSURE};

fn spend(movement: Move, ability: Ability, amount: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [movement]).pp_ups(movement, 2),
        mon(MEWTWO, [SPLASH]).ability(ability),
    )?;
    let t = b.turn(movement, SPLASH)?;
    let left = t.before.player.pp(movement) - amount;
    assert_eq!(t.after.player.pp(movement), left);
    assert_eq!(b.party(Player, 1)?.pp(movement), left);
    assert_eq!(t.after.player.pp_ups(movement), 2);
    Ok(())
}

macro_rules! cost {
    ($name:ident,$movement:expr,$expected:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn cost_with_pressure() -> Result<()> {
                spend($movement, PRESSURE, $expected)
            }

            #[test]
            fn one_pp_without_pressure() -> Result<()> {
                spend($movement, INSOMNIA, 1)
            }
        }
    };
}

// A move can target one member, one side of the field, or the entire field.
cost!(tackle, TACKLE, 2);
cost!(double_kick, DOUBLE_KICK, 2);
cost!(growl, GROWL, 2);
cost!(thunder_wave, THUNDER_WAVE, 2);
cost!(spikes, SPIKES, 2);
cost!(toxic_spikes, TOXIC_SPIKES, 2);

// All seven moves target the entire field.
#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn rain_dance_costs_two_pp_against_pressure() -> Result<()> {
    spend(RAIN_DANCE, PRESSURE, 2)
}

#[test]
fn rain_dance_costs_one_pp_without_pressure() -> Result<()> {
    spend(RAIN_DANCE, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn sunny_day_costs_two_pp_against_pressure() -> Result<()> {
    spend(SUNNY_DAY, PRESSURE, 2)
}

#[test]
fn sunny_day_costs_one_pp_without_pressure() -> Result<()> {
    spend(SUNNY_DAY, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn hail_costs_two_pp_against_pressure() -> Result<()> {
    spend(HAIL, PRESSURE, 2)
}

#[test]
fn hail_costs_one_pp_without_pressure() -> Result<()> {
    spend(HAIL, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn sandstorm_costs_two_pp_against_pressure() -> Result<()> {
    spend(SANDSTORM, PRESSURE, 2)
}

#[test]
fn sandstorm_costs_one_pp_without_pressure() -> Result<()> {
    spend(SANDSTORM, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn trick_room_costs_two_pp_against_pressure() -> Result<()> {
    spend(TRICK_ROOM, PRESSURE, 2)
}

#[test]
fn trick_room_costs_one_pp_without_pressure() -> Result<()> {
    spend(TRICK_ROOM, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn haze_costs_two_pp_against_pressure() -> Result<()> {
    spend(HAZE, PRESSURE, 2)
}

#[test]
fn haze_costs_one_pp_without_pressure() -> Result<()> {
    spend(HAZE, INSOMNIA, 1)
}

#[test]
#[ignore = "Pressure does not increase the cost of this move. See docs/regressions.md."]
fn perish_song_costs_two_pp_against_pressure() -> Result<()> {
    spend(PERISH_SONG, PRESSURE, 2)
}

#[test]
fn perish_song_costs_one_pp_without_pressure() -> Result<()> {
    spend(PERISH_SONG, INSOMNIA, 1)
}

// Moves that target the user or the user's team.
cost!(swords_dance, SWORDS_DANCE, 1);
cost!(splash, SPLASH, 1);
cost!(substitute, SUBSTITUTE, 1);
cost!(recover, RECOVER, 1);
cost!(protect, PROTECT, 1);
cost!(heal_bell, HEAL_BELL, 1);
cost!(light_screen, LIGHT_SCREEN, 1);
cost!(reflect, REFLECT, 1);
cost!(safeguard, SAFEGUARD, 1);

fn last(side: Side, ability: Ability, pp: u8, remaining: u8) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, TACKLE])
        .pp_ups(TACKLE, 3)
        .pp(TACKLE, pp);
    let target = mon(MEWTWO, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let active = t.after.active(side);
    assert_eq!(active.pp(TACKLE), remaining);
    assert_eq!(active.pp_ups(TACKLE), 3);
    assert_eq!(b.party(side, 1)?.pp(TACKLE), remaining);
    assert_eq!(b.check_action(side, TACKLE).is_ok(), remaining > 0);
    Ok(())
}

#[test]
fn player_one_pp_still_permits_a_hit_against_pressure() -> Result<()> {
    last(Player, PRESSURE, 1, 0)
}

#[test]
fn player_one_pp_permits_a_hit_without_pressure() -> Result<()> {
    last(Player, INSOMNIA, 1, 0)
}

#[test]
fn player_two_pp_run_out_against_pressure() -> Result<()> {
    last(Player, PRESSURE, 2, 0)
}

#[test]
fn player_two_pp_allow_another_hit_without_pressure() -> Result<()> {
    last(Player, INSOMNIA, 2, 1)
}

#[test]
fn player_three_pp_allow_another_hit_against_pressure() -> Result<()> {
    last(Player, PRESSURE, 3, 1)
}

#[test]
fn opponent_one_pp_still_permits_a_hit_against_pressure() -> Result<()> {
    last(Opponent, PRESSURE, 1, 0)
}

#[test]
fn opponent_one_pp_permits_a_hit_without_pressure() -> Result<()> {
    last(Opponent, INSOMNIA, 1, 0)
}

#[test]
fn opponent_two_pp_run_out_against_pressure() -> Result<()> {
    last(Opponent, PRESSURE, 2, 0)
}

#[test]
fn opponent_two_pp_allow_another_hit_without_pressure() -> Result<()> {
    last(Opponent, INSOMNIA, 2, 1)
}

#[test]
fn opponent_three_pp_allow_another_hit_against_pressure() -> Result<()> {
    last(Opponent, PRESSURE, 3, 1)
}

fn blocked(ability: Ability, reply: Move, amount: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [AQUA_TAIL]),
        mon(MEWTWO, [reply]).ability(ability),
    )?;
    if reply == SPLASH {
        b.accuracy_roll(Player, 90);
    }
    let t = b.turn(AQUA_TAIL, reply)?;
    assert!(t.hits.is_empty());
    assert_eq!(
        t.before.player.pp(AQUA_TAIL) - t.after.player.pp(AQUA_TAIL),
        amount
    );
    Ok(())
}

#[test]
fn a_miss_costs_two_pp_against_pressure() -> Result<()> {
    blocked(PRESSURE, SPLASH, 2)
}

#[test]
fn a_miss_costs_one_pp_without_pressure() -> Result<()> {
    blocked(INSOMNIA, SPLASH, 1)
}

#[test]
fn protect_does_not_prevent_the_extra_cost() -> Result<()> {
    blocked(PRESSURE, PROTECT, 2)
}

#[test]
fn protect_costs_the_attacker_one_pp_without_pressure() -> Result<()> {
    blocked(INSOMNIA, PROTECT, 1)
}
