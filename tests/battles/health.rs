mod after_damage;
mod aftermath;
mod belly_drum;
mod crash;
mod curse;
mod destiny_bond;
mod drain;
mod dream_eater;
mod explosion;
mod healing;
mod innards_out;
mod leech_seed;
mod liquid_ooze;
mod pain_split;
mod reckless;
mod recoil;
mod roost;
mod substitute;

use crate::support::sides::{battle, both_sides, builder, play};
use pc_test_suite::prelude::*;

// Use the highest regular damage roll. Keep the move's other checks separate.
fn strike(b: &mut Battle, side: Side, movement: Move, answer: Move) -> Result<Turn> {
    b.roll_in(24, 23).roll_in(16, 15).accuracy_roll(side, 0);
    if movement == FLARE_BLITZ {
        b.optional_roll_in(100, 99);
    }
    let t = play(b, side, movement, answer)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert_eq!(hit.user, side);
    assert_eq!(hit.movement, movement);
    assert!(!hit.critical);
    Ok(t)
}

fn sleep_if_needed(target: Mon, movement: Move) -> Mon {
    if movement == DREAM_EATER {
        target.status(Status::Sleep(4))
    } else {
        target
    }
}
