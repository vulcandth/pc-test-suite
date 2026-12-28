//! The game sets every layer before the replacement enters.
mod boots;
mod grounded;
mod mold_breaker;
mod rapid_spin;
mod synchronize;

use pc_test_suite::prelude::*;

fn setter() -> Mon {
    mon(EEVEE, [SPIKES, TOXIC_SPIKES, SPLASH, ROAR]).ability(ability::RUN_AWAY)
}

fn lead() -> Mon {
    mon(MAGIKARP, [SPLASH])
}

fn setup(side: Side, source: Mon, entrant: Mon, layers: &[Move]) -> Result<Battle> {
    let team = [lead(), entrant];
    let mut b = match side {
        Player => Battle::new(team, source)?,
        Opponent => Battle::new(source, team)?,
    };
    for &hazard in layers {
        match side {
            Player => b.turn(SPLASH, hazard)?,
            Opponent => b.turn(hazard, SPLASH)?,
        };
    }
    Ok(b)
}

fn switch_in(side: Side, entrant: Mon, layers: &[Move]) -> Result<Battle> {
    let mut b = setup(side, setter(), entrant, layers)?;
    match side {
        Player => b.turn(switch(2), SPLASH)?,
        Opponent => b.turn(SPLASH, switch(2))?,
    };
    assert_eq!(b.state().active(side).slot, 2);
    Ok(b)
}

fn enter(entrant: Mon, hazard: Move) -> Result<Battle> {
    switch_in(Opponent, entrant, &[hazard])
}
