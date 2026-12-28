mod charge;
mod choice;
mod conflict;
mod disable;
mod encore;
mod exchange;
mod menu;
mod points;
mod pressure;
mod rage;
mod rampage;
mod recharge;
mod rollout;
mod struggle;

use pc_test_suite::prelude::*;

// The first action belongs to the side under test.
fn play(
    b: &mut Battle,
    side: Side,
    action: impl Into<Action>,
    other: impl Into<Action>,
) -> Result<Turn> {
    match side {
        Player => b.turn(action, other),
        Opponent => b.turn(other, action),
    }
}

fn battle(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<Battle> {
    match side {
        Player => Battle::new(user, target),
        Opponent => Battle::new(target, user),
    }
}
