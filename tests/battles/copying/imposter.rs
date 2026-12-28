use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

use ability::{IMPOSTER, LIMBER};

fn ditto(ability: Ability) -> Mon {
    mon(DITTO, [TRANSFORM]).ability(ability).pp(TRANSFORM, 4)
}

fn entry(side: Side, ability: Ability, species: Species) -> Result<()> {
    let b = battle(side, ditto(ability), mon(JOLTEON, [SPLASH, THUNDERSHOCK]))?;
    let active = b.state().active(side);
    assert_eq!(active.species, species);
    assert_eq!(active.transformed(), ability == IMPOSTER);
    assert_eq!(b.party(side, 1)?.species, DITTO);
    Ok(())
}

fn pp(side: Side, ability: Ability, expected: u8) -> Result<()> {
    let mut b = battle(side, ditto(ability), mon(EEVEE, [SPLASH]).pp(SPLASH, 1))?;
    if ability == LIMBER {
        play(&mut b, side, TRANSFORM, SPLASH)?;
    }
    assert_eq!(b.state().active(side).pp(SPLASH), 5);
    assert_eq!(b.party(side, 1)?.pp(TRANSFORM), expected);
    Ok(())
}

fn intimidate(side: Side, ability: Ability, expected: i8) -> Result<()> {
    let target = mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE);
    let b = battle(side, ditto(ability), target)?;
    assert_eq!(b.state().active(side.other()).stage(Attack), expected);
    Ok(())
}

fn twins(side: Side, level: u8, expected: bool) -> Result<()> {
    let b = battle(side, ditto(IMPOSTER).level(level), ditto(IMPOSTER))?;
    assert_eq!(b.state().active(side).transformed(), expected);
    assert_eq!(b.state().active(side.other()).transformed(), !expected);
    Ok(())
}

fn gas(side: Side, ability: Ability, expected: bool) -> Result<()> {
    let b = battle(
        side,
        ditto(IMPOSTER),
        mon(KOFFING, [SPLASH]).ability(ability),
    )?;
    assert_eq!(b.state().active(side).transformed(), expected);
    Ok(())
}

fn gas_ends(side: Side, reenter: bool) -> Result<()> {
    let user = [
        mon(DITTO, [SPLASH]).ability(IMPOSTER),
        mon(SNORLAX, [SPLASH]),
    ];
    let target = [
        mon(KOFFING, [SPLASH]).ability(ability::NEUTRALIZING_GAS),
        mon(EEVEE, [SPLASH]),
    ];
    let mut b = battle(side, user, target)?;
    assert!(!b.state().active(side).transformed());
    // Splash isolates the ability from a manual Transform.
    let t = play(&mut b, side, SPLASH, switch(2))?;
    if reenter {
        play(&mut b, side, switch(2), SPLASH)?;
        let t = play(&mut b, side, switch(1), SPLASH)?;
        assert!(t.after.active(side).transformed());
    } else {
        assert_eq!(t.after_first.active(side.other()).species, EEVEE);
        assert!(!t.after.active(side).transformed());
    }
    Ok(())
}

fn entry_against(side: Side, choice: Move, expected: bool) -> Result<()> {
    let user = [mon(EEVEE, [SPLASH]), ditto(IMPOSTER)];
    let mut b = battle(side, user, mon(MEW, [choice, SPLASH]))?;
    let first = play(&mut b, side, SPLASH, choice)?;
    let target = first.after.active(side.other());
    assert_eq!(target.behind_substitute(), choice == SUBSTITUTE);
    assert_eq!(target.transformed(), choice == TRANSFORM);
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

fn armor(side: Side, item: Item, expected: bool) -> Result<()> {
    let b = battle(side, ditto(IMPOSTER), mon(MEWTWO, [SPLASH]).item(item))?;
    assert_eq!(b.state().active(side).transformed(), expected);
    Ok(())
}

fn same_turn(side: Side, user_level: u8, expected: Species) -> Result<()> {
    let user = [mon(MEW, [SPLASH]).level(user_level), ditto(IMPOSTER)];
    let target = [mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])];
    let mut b = battle(side, user, target)?;
    let t = b.turn(switch(2), switch(2))?;
    assert_eq!(t.after.active(side.other()).species, EEVEE);
    assert_eq!(t.after.active(side).species, expected);
    Ok(())
}

both_sides!(imposter_copies_at_entry, entry(IMPOSTER, JOLTEON));

both_sides!(limber_does_not_copy_at_entry, entry(LIMBER, DITTO));

both_sides!(imposter_spends_no_transform_pp, pp(IMPOSTER, 4));

both_sides!(manual_transform_costs_one_pp, pp(LIMBER, 3));

both_sides!(
    copied_intimidate_lowers_the_foes_attack,
    intimidate(IMPOSTER, -1)
);

both_sides!(limber_does_not_lower_the_foes_attack, intimidate(LIMBER, 0));

both_sides!(the_faster_imposter_copies_first, twins(60, true));

both_sides!(the_slower_imposter_cannot_copy_the_copy, twins(40, false));

both_sides!(
    neutralizing_gas_blocks_imposter,
    gas(ability::NEUTRALIZING_GAS, false)
);

both_sides!(stench_allows_imposter, gas(ability::STENCH, true));

both_sides!(
    losing_neutralizing_gas_cannot_start_imposter,
    gas_ends(false)
);

both_sides!(
    reentering_after_neutralizing_gas_starts_imposter,
    gas_ends(true)
);

both_sides!(
    a_substitute_blocks_imposter,
    entry_against(SUBSTITUTE, false)
);

both_sides!(
    an_exposed_target_allows_imposter,
    entry_against(DEFENSE_CURL, true)
);

both_sides!(
    a_transformed_target_blocks_imposter,
    entry_against(TRANSFORM, false)
);

both_sides!(
    a_target_with_only_a_stat_change_allows_imposter,
    entry_against(SWORDS_DANCE, true)
);

both_sides!(armor_suit_blocks_imposter, armor(item::ARMOR_SUIT, false));

both_sides!(unarmored_mewtwo_allows_imposter, armor(item::NO_ITEM, true));

both_sides!(
    switching_first_copies_the_departing_target,
    same_turn(60, MEW)
);

both_sides!(
    switching_second_copies_the_replacement,
    same_turn(40, EEVEE)
);
