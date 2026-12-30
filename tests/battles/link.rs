//! A console owns its local team. The other console gets a copy over the cable.
mod choices;
mod club;
mod entry;
mod parties;
mod random;
mod results;
mod simultaneous;
mod switches;
mod trade;
mod turns;

use crate::support::sides::both_sides;
use pc_test_suite::prelude::*;

const WIN: LinkScore = LinkScore {
    wins: 1,
    losses: 0,
    draws: 0,
};
const LOSS: LinkScore = LinkScore {
    wins: 0,
    losses: 1,
    draws: 0,
};
const DRAW: LinkScore = LinkScore {
    wins: 0,
    losses: 0,
    draws: 1,
};
const STREAM: [u8; 10] = [0, 8, 15, 65, 23, 51, 99, 9, 199, 252];
const MOVES: [Move; 4] = [SPLASH, TACKLE, DEFENSE_CURL, QUICK_ATTACK];

fn teams() -> LinkBattleBuilder {
    let a = [
        mon(SQUIRTLE, MOVES),
        mon(PIKACHU, [TACKLE, SPLASH]),
        mon(SANDSHREW, [DIG, SPLASH]).form(form::ALOLAN),
        mon(MARILL, [SPLASH, TACKLE]),
        mon(SYLVEON, [MOONBLAST, SPLASH]),
        mon(MEW, [SWIFT, SPLASH]).dvs([15, 14, 15, 13, 15, 15]),
    ];
    let b = [
        mon(BULBASAUR, MOVES),
        mon(EEVEE, [SPLASH, TACKLE]),
        mon(SANDSHREW, [DIG, SPLASH]),
        mon(CUBONE, [TACKLE, SPLASH]),
        mon(FLAREON, [SPLASH, EMBER]),
        mon(ABRA, [CONFUSION, SPLASH]).dvs([15, 15, 15, 13, 15, 14]),
    ];
    LinkBattle::builder(a, b)
        .random(STREAM)
        .trainer_ids(0xfe01, 0xfefe)
}

fn ready() -> Result<LinkBattle> {
    teams().start()
}

// Put the subject on the clock source or on the other console.
fn start(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<LinkBattle> {
    let [a, b] = match side {
        Player => [user.into(), target.into()],
        Opponent => [target.into(), user.into()],
    };
    LinkBattle::builder(a, b).random(STREAM).start()
}

fn play(
    b: &mut LinkBattle,
    side: Side,
    action: impl Into<Action>,
    response: impl Into<Action>,
) -> Result<LinkTurn> {
    match side {
        Player => b.turn(action, response),
        Opponent => b.turn(response, action),
    }
}

fn wall() -> Mon {
    mon(SNORLAX, MOVES).ability(ability::IMMUNITY)
}
