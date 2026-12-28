use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn pair(species: pc_test_suite::Species, player: bool, foe: bool, expected: u8) -> Result<()> {
    let setup = Battle::builder(
        mon(species, [SPLASH]).female(player),
        mon(EEVEE, [SPLASH]).female(foe),
    )
    .wild();
    rate(setup, item::LOVE_BALL, expected)
}

#[test]
#[ignore = "No Love Ball increase for the same species on 8d20fd09. See docs/regressions.md."]
fn same_species_and_opposite_sexes_get_the_bonus() -> Result<()> {
    pair(EEVEE, false, true, 120)
}

#[test]
fn same_sex_gets_no_bonus() -> Result<()> {
    pair(EEVEE, false, false, 15)
}

#[test]
fn different_species_get_no_bonus() -> Result<()> {
    pair(SQUIRTLE, false, true, 15)
}

#[test]
#[ignore = "No Love Ball increase for the same species on 8d20fd09. See docs/regressions.md."]
fn the_female_player_can_also_get_the_bonus() -> Result<()> {
    pair(EEVEE, true, false, 120)
}

#[test]
fn two_genders_are_required() -> Result<()> {
    rate(
        Battle::builder(mon(MEW, [SPLASH]), mon(MEW, [SPLASH])).wild(),
        item::LOVE_BALL,
        15,
    )
}
