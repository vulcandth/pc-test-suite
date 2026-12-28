mod brick_break;
mod damage;
mod duration;
mod indirect;
mod mist;
mod safeguard;
mod timing;

use crate::support::sides::{battle, builder, play};
use pc_test_suite::prelude::*;

// The side under test has the screen.
fn turns(owner: &Active, barrier: Move) -> u8 {
    match barrier {
        REFLECT => owner.reflect,
        LIGHT_SCREEN => owner.light_screen,
        SAFEGUARD => owner.safeguard,
        _ => unreachable!(),
    }
}
