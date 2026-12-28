//! Compare the necessary move with Splash in the same slot.
use super::*;

fn knows(timing: Evolution, species: Species, movement: Move, expected: Species) -> Result<()> {
    let lead = mon(species, [QUICK_ATTACK, movement])
        .level(30)
        .xp_to_next(1);
    let b = level_gain(trainer(lead, timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(aipom_knows_double_slap, knows(AIPOM, DOUBLE_SLAP, AMBIPOM));
both_timings!(aipom_lacks_double_slap, knows(AIPOM, SPLASH, AIPOM));

both_timings!(
    bonsly_knows_rock_throw,
    knows(BONSLY, ROCK_THROW, SUDOWOODO)
);
both_timings!(bonsly_lacks_rock_throw, knows(BONSLY, SPLASH, BONSLY));

both_timings!(
    girafarig_knows_zen_headbutt,
    knows(GIRAFARIG, ZEN_HEADBUTT, FARIGIRAF)
);
both_timings!(
    girafarig_lacks_zen_headbutt,
    knows(GIRAFARIG, SPLASH, GIRAFARIG)
);

both_timings!(
    lickitung_knows_rollout,
    knows(LICKITUNG, ROLLOUT, LICKILICKY)
);
both_timings!(lickitung_lacks_rollout, knows(LICKITUNG, SPLASH, LICKITUNG));

both_timings!(
    piloswine_knows_ancientpower,
    knows(PILOSWINE, ANCIENTPOWER, MAMOSWINE)
);
both_timings!(
    piloswine_lacks_ancientpower,
    knows(PILOSWINE, SPLASH, PILOSWINE)
);

both_timings!(primeape_knows_outrage, knows(PRIMEAPE, OUTRAGE, ANNIHILAPE));
both_timings!(primeape_lacks_outrage, knows(PRIMEAPE, SPLASH, PRIMEAPE));

both_timings!(
    tangela_knows_ancientpower,
    knows(TANGELA, ANCIENTPOWER, TANGROWTH)
);
both_timings!(tangela_lacks_ancientpower, knows(TANGELA, SPLASH, TANGELA));

both_timings!(
    yanma_knows_ancientpower,
    knows(YANMA, ANCIENTPOWER, YANMEGA)
);
both_timings!(yanma_lacks_ancientpower, knows(YANMA, SPLASH, YANMA));

fn last_slot(timing: Evolution, movement: Move, expected: Species) -> Result<()> {
    let user = mon(LICKITUNG, [QUICK_ATTACK, GROWL, TACKLE, movement])
        .level(33)
        .xp_to_next(1);
    let b = level_gain(trainer(user, timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(
    rollout_in_the_fourth_slot_qualifies,
    last_slot(ROLLOUT, LICKILICKY)
);
both_timings!(
    splash_in_the_fourth_slot_does_not_qualify,
    last_slot(SPLASH, LICKITUNG)
);

fn learn(timing: Evolution, accept: bool, expected: Species) -> Result<()> {
    let user = mon(BONSLY, [QUICK_ATTACK, TACKLE, LEER, SPLASH])
        .level(14)
        .xp_to_next(1);
    let mut b = trainer(user, timing).start()?;
    if accept {
        b.replace_move(SPLASH, ROCK_THROW);
        // Sudowoodo then offers its evolution move.
        if timing == DuringBattle {
            b.decline_move(STONE_EDGE);
        }
    } else {
        b.decline_move(ROCK_THROW);
    }
    knockout(&mut b)?;
    assert_eq!(b.party(Player, 1)?.moves.contains(&ROCK_THROW), accept);
    if timing == AfterBattle {
        knockout(&mut b)?;
        if accept {
            b.decline_move(STONE_EDGE);
        }
        b.finish()?;
    }
    check_species(&b, timing, expected)
}

both_timings!(the_new_rock_throw_permits_evolution, learn(true, SUDOWOODO));
both_timings!(
    declining_rock_throw_prevents_evolution,
    learn(false, BONSLY)
);

fn teammate(timing: Evolution, first: Move, other: Move, expected: Species) -> Result<()> {
    let user = mon(TANGELA, [QUICK_ATTACK, first]).level(30).xp_to_next(1);
    let b = level_gain(trainer([user, mon(MEW, [other])], timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(
    the_active_member_knows_ancientpower,
    teammate(ANCIENTPOWER, SPLASH, TANGROWTH)
);
both_timings!(
    only_a_reserve_knows_ancientpower,
    teammate(SPLASH, ANCIENTPOWER, TANGELA)
);
