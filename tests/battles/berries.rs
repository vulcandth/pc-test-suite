mod bug_bite;
mod conditions;
mod cud_chew;
mod defense;
mod enigma;
mod explosion;
mod harvest;
mod lansat_and_starf;
mod leppa;
mod mold_breaker;
mod pickup;
mod pinch;
mod recovery;
mod repeat_effects;
mod retaliation;
mod unnerve;

use crate::support::sides::{battle, both_sides, builder, held, play};
use item::NO_ITEM;
use pc_test_suite::prelude::*;

const STATS: [Stat; 5] = [Attack, Defense, Speed, SpAttack, SpDefense];

fn stages(member: &Active) -> [i8; 5] {
    STATS.map(|s| member.stage(s))
}
