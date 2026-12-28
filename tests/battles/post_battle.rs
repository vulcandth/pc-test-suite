mod destinations;
mod eggs;
mod honey_gather;
mod natural_cure;
mod outcomes;
mod party;
mod pickup;

use ability::{HONEY_GATHER, PICKUP, QUICK_FEET};
use item::{NO_ITEM, SWEET_HONEY};
use pc_test_suite::prelude::*;

fn collector(ability: Ability, level: u8) -> Mon {
    mon(TEDDIURSA, [QUICK_ATTACK, SPLASH])
        .ability(ability)
        .level(level)
}

fn lead() -> Mon {
    mon(MEW, [QUICK_ATTACK, SPLASH])
}

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}

// The reserve cannot get experience from this battle.
fn victory(team: impl Into<Team>) -> Result<Battle> {
    let mut b = Battle::new(team, target())?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(b)
}
