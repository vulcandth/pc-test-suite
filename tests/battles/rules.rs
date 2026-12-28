mod ability_option;
mod affection;
mod experience;
mod inverse;
mod split;
mod stats;
mod tower;
mod weather;

use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(MEW, [SPLASH])
}

fn foe() -> Mon {
    mon(MAGIKARP, [SPLASH])
}
