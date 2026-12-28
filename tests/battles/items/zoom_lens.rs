use crate::support::items::hypnosis;
use pc_test_suite::prelude::*;

#[test]
fn hypnosis_hits_on_roll_71() -> Result<()> {
    hypnosis(SNORLAX, item::ZOOM_LENS, 71, true)
}

#[test]
fn hypnosis_misses_on_roll_72() -> Result<()> {
    hypnosis(SNORLAX, item::ZOOM_LENS, 72, false)
}

#[test]
fn the_same_roll_misses_without_the_lens() -> Result<()> {
    hypnosis(SNORLAX, item::NO_ITEM, 71, false)
}

#[test]
fn no_bonus_for_a_faster_user() -> Result<()> {
    hypnosis(JOLTEON, item::ZOOM_LENS, 71, false)
}
