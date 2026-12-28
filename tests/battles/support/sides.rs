use pc_test_suite::prelude::*;

// The first action belongs to the side under test.
pub(crate) fn play(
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

pub(crate) fn battle(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<Battle> {
    builder(side, user, target).start()
}

pub(crate) fn builder(
    side: Side,
    user: impl Into<Team>,
    target: impl Into<Team>,
) -> pc_test_suite::BattleBuilder {
    match side {
        Player => Battle::builder(user, target),
        Opponent => Battle::builder(target, user),
    }
}
