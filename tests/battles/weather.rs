mod boosts;
mod cloud_nine;
mod damage;
mod defense;
mod duration;
mod freeze;
mod leaf_guard;
mod mega_sol;
mod order;
mod power;
mod solar_beam;
mod transition;

use crate::support::sides::{battle, builder, play};
use pc_test_suite::prelude::*;

fn weather(movement: Move) -> Weather {
    match movement {
        SUNNY_DAY => Weather::Sun,
        RAIN_DANCE => Weather::Rain,
        SANDSTORM => Weather::Sandstorm,
        HAIL => Weather::Hail,
        SPLASH => Weather::Clear,
        _ => unreachable!(),
    }
}

fn setter(movement: Move) -> Mon {
    match movement {
        SUNNY_DAY => mon(NINETALES, [SPLASH]).ability(ability::DROUGHT),
        RAIN_DANCE => mon(POLITOED, [SPLASH]).ability(ability::DRIZZLE),
        SANDSTORM => mon(TYRANITAR, [SPLASH]).ability(ability::SAND_STREAM),
        HAIL => mon(NINETALES, [SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SNOW_WARNING),
        _ => unreachable!(),
    }
}

fn observer(species: Species, setup: Move) -> Mon {
    if setup == SPLASH {
        mon(species, [SPLASH])
    } else {
        mon(species, [SPLASH, setup])
    }
}
