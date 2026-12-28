//! Give the candidate Everstone or a held item that has no effect on evolution.
use super::*;
use Method::*;
use item::{EVERSTONE, LEFTOVERS};

enum Method {
    KnownMove,
    Location,
    Party,
    Friendship,
    Stats,
    Level,
}

fn check(timing: Evolution, method: Method, held: Item, expected: Species) -> Result<()> {
    let setup = match method {
        KnownMove => trainer(
            mon(AIPOM, [QUICK_ATTACK, DOUBLE_SLAP])
                .level(30)
                .xp_to_next(1)
                .item(held),
            timing,
        ),
        Location => trainer(candidate(EEVEE).item(held), timing).map(map::ICE_PATH_1F),
        Party => trainer([candidate(MANTYKE).item(held), candidate(REMORAID)], timing),
        Friendship => trainer(candidate(PICHU).happiness(200).item(held), timing),
        Stats => trainer(candidate(TYROGUE).level(19).item(held), timing),
        Level => trainer(bulbasaur().item(held), timing),
    };
    let b = level_gain(setup, timing)?;
    check_species(&b, timing, expected)
}

both_timings!(
    leftovers_permits_known_move_evolution,
    check(KnownMove, LEFTOVERS, AMBIPOM)
);

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_known_move_evolution_during_battle() -> Result<()> {
    check(DuringBattle, KnownMove, EVERSTONE, AIPOM)
}

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_known_move_evolution_after_battle() -> Result<()> {
    check(AfterBattle, KnownMove, EVERSTONE, AIPOM)
}

both_timings!(
    leftovers_permits_location_evolution,
    check(Location, LEFTOVERS, GLACEON)
);

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_location_evolution_during_battle() -> Result<()> {
    check(DuringBattle, Location, EVERSTONE, EEVEE)
}

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_location_evolution_after_battle() -> Result<()> {
    check(AfterBattle, Location, EVERSTONE, EEVEE)
}

both_timings!(
    leftovers_permits_party_evolution,
    check(Party, LEFTOVERS, MANTINE)
);

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_party_evolution_during_battle() -> Result<()> {
    check(DuringBattle, Party, EVERSTONE, MANTYKE)
}

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_blocks_party_evolution_after_battle() -> Result<()> {
    check(AfterBattle, Party, EVERSTONE, MANTYKE)
}

both_timings!(
    leftovers_permits_friendship_evolution,
    check(Friendship, LEFTOVERS, PIKACHU)
);

both_timings!(
    everstone_blocks_friendship_evolution,
    check(Friendship, EVERSTONE, PICHU)
);

both_timings!(
    leftovers_permits_stats_evolution,
    check(Stats, LEFTOVERS, HITMONTOP)
);

both_timings!(
    everstone_blocks_stats_evolution,
    check(Stats, EVERSTONE, TYROGUE)
);

both_timings!(
    leftovers_permits_level_evolution,
    check(Level, LEFTOVERS, IVYSAUR)
);

both_timings!(
    everstone_blocks_level_evolution,
    check(Level, EVERSTONE, BULBASAUR)
);
