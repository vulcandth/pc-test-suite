mod categories;
mod hits;
mod immunity;
mod pivots;
mod substitute;
mod timing;

use crate::support::sides::{battle, both_sides, builder, play};
use pc_test_suite::prelude::*;

// The side under test uses Counter or Mirror Coat.
fn answer(t: &Turn, side: Side, expected: u16) {
    let user_before = t.before.active(side.other());
    let user_after = t.after.active(side.other());
    assert_eq!(user_before.slot, user_after.slot);
    assert_eq!(user_before.hp - user_after.hp, expected);
}

fn one_hit(t: &Turn, side: Side) -> u16 {
    let mut hits = t.hits_by(side.other());
    let hit = hits.next().expect("incoming hit");
    assert_eq!(hit.target, side);
    assert!(!hit.hit_substitute);
    assert!(hits.next().is_none());
    hit.damage()
}

fn failed(t: &Turn, side: Side) {
    answer(t, side, 0);
    t.messages.assert_has("But it failed!");
    t.messages.assert_absent("doesn't affect");
}

fn immune(t: &Turn, side: Side) {
    answer(t, side, 0);
    t.messages.assert_contains("It doesn't affect");
    t.messages.assert_absent("But it failed!");
}
