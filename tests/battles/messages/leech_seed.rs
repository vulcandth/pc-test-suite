use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

fn text(side: Side, target: Species, repeated: bool) -> Result<()> {
    let user = mon(MACHOP, [LEECH_SEED]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, mon(target, [SPLASH]))?;
    if repeated {
        play(&mut b, side, LEECH_SEED, SPLASH)?;
        assert!(b.state().active(side.other()).seeded());
    }
    let t = play(&mut b, side, LEECH_SEED, SPLASH)?;
    if target == ODDISH {
        t.messages.assert_has(if side == Player {
            "It doesn't affect Foe Oddish!"
        } else {
            "It doesn't affect Oddish!"
        });
    } else {
        t.messages.assert_absent("doesn't affect");
    }
    if repeated {
        t.messages.assert_has("But it failed!");
    } else {
        t.messages.assert_absent("But it failed!");
    }
    assert_eq!(t.after.active(side.other()).seeded(), target != ODDISH);
    Ok(())
}

both_sides!(grass_target_has_the_immunity_message, text(ODDISH, false));

#[test]
#[ignore = "A second Leech Seed reports evasion. See docs/regressions.md."]
fn player_a_second_seed_has_the_failure_message() -> Result<()> {
    text(Player, SNORLAX, true)
}

#[test]
#[ignore = "A second Leech Seed reports evasion. See docs/regressions.md."]
fn opponent_a_second_seed_has_the_failure_message() -> Result<()> {
    text(Opponent, SNORLAX, true)
}

both_sides!(
    a_first_seed_has_neither_failure_message,
    text(SNORLAX, false)
);
