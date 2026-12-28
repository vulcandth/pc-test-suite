mod armor_suit;
mod capture;
mod knock_off;
mod life_orb;
mod pickpocket;
mod restoration;
mod substitute;
mod thief;
mod trick;
mod unburden;
mod wild;

use crate::support::sides::{battle, both_sides, builder, held, play};
use item::NO_ITEM;
use pc_test_suite::prelude::*;

fn pair(b: &Battle, side: Side, own: Item, other: Item) -> Result<()> {
    held(b, side, own)?;
    held(b, side.other(), other)
}
