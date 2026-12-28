use crate::support::items::hypnosis;
use pc_test_suite::prelude::*;

#[test]
fn hypnosis_hits_on_roll_65() -> Result<()> {
    hypnosis(SNORLAX, item::WIDE_LENS, 65, true)
}

#[test]
fn hypnosis_misses_on_roll_66() -> Result<()> {
    hypnosis(SNORLAX, item::WIDE_LENS, 66, false)
}

#[test]
fn the_same_roll_misses_without_the_lens() -> Result<()> {
    hypnosis(SNORLAX, item::NO_ITEM, 65, false)
}

#[test]
fn also_helps_a_faster_user() -> Result<()> {
    hypnosis(JOLTEON, item::WIDE_LENS, 65, true)
}
