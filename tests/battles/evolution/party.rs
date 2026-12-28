//! The required species is Remoraid. Its position and its HP can change.
use super::*;

fn partner(timing: Evolution, reserve: Mon, expected: Species) -> Result<()> {
    let b = level_gain(trainer([candidate(MANTYKE), reserve], timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(
    remoraid_permits_evolution,
    partner(candidate(REMORAID), MANTINE)
);
both_timings!(
    octillery_cannot_replace_remoraid,
    partner(candidate(OCTILLERY), MANTYKE)
);
both_timings!(
    a_fainted_remoraid_permits_evolution,
    partner(candidate(REMORAID).hp(0), MANTINE)
);
both_timings!(
    a_fainted_octillery_does_not_permit_evolution,
    partner(candidate(OCTILLERY).hp(0), MANTYKE)
);
both_timings!(
    a_remoraid_egg_has_the_required_species,
    partner(egg(REMORAID, [TACKLE]), MANTINE)
);
both_timings!(
    a_magikarp_egg_lacks_the_required_species,
    partner(egg(MAGIKARP, [SPLASH]), MANTYKE)
);

fn last(timing: Evolution, species: Species, expected: Species) -> Result<()> {
    let mut team = vec![candidate(MANTYKE)];
    team.extend(vec![candidate(MAGIKARP); 4]);
    team.push(candidate(species));
    let b = level_gain(trainer(team, timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(the_last_slot_can_contain_remoraid, last(REMORAID, MANTINE));
both_timings!(
    six_members_do_not_suffice_without_remoraid,
    last(MAGIKARP, MANTYKE)
);

fn retained(timing: Evolution, partner: Species) -> Result<()> {
    let b = level_gain(
        trainer([candidate(MANTYKE), candidate(partner)], timing),
        timing,
    )?;
    assert_eq!(b.party(Player, 2)?.species, partner);
    Ok(())
}
both_timings!(mantine_keeps_its_partner, retained(REMORAID));
both_timings!(mantyke_keeps_its_other_teammate, retained(OCTILLERY));

// Both participants gain a level. The game checks slot 1 before slot 2.
fn shared(timing: Evolution, remoraid_first: bool, cancel: bool, expected: Species) -> Result<()> {
    let fish = candidate(REMORAID).level(24);
    let ray = candidate(MANTYKE);
    let (team, fish_slot, ray_slot) = if remoraid_first {
        ([fish, ray], 1, 2)
    } else {
        ([ray, fish], 2, 1)
    };
    let mut b = trainer(team, timing).frame_budget(3600).start()?;
    b.turn(switch(2), SPLASH)?;
    if timing == AfterBattle {
        knockout(&mut b)?;
        knockout(&mut b)?;
    }
    if cancel {
        b.cancel_evolution(fish_slot);
    }
    if timing == DuringBattle {
        knockout(&mut b)?;
    } else {
        b.finish()?;
    }
    let fish = b.party(Player, fish_slot)?;
    let ray = b.party(Player, ray_slot)?;
    assert_eq!((fish.level, ray.level), (25, 31));
    assert_eq!(fish.species, if cancel { REMORAID } else { OCTILLERY });
    assert_eq!(ray.species, expected);
    Ok(())
}

both_timings!(
    octillery_in_slot_one_prevents_the_second_evolution,
    shared(true, false, MANTYKE)
);
both_timings!(
    cancelling_the_first_evolution_keeps_remoraid_for_mantyke,
    shared(true, true, MANTINE)
);
both_timings!(
    mantyke_in_slot_one_evolves_before_remoraid,
    shared(false, false, MANTINE)
);
both_timings!(
    cancelling_the_second_evolution_leaves_mantine_in_slot_one,
    shared(false, true, MANTINE)
);
