use super::*;
use Status::{Burn, Healthy, Paralysis, Poison, Toxic};
use ability::{
    HYPER_CUTTER, INFILTRATOR, INNER_FOCUS, MOLD_BREAKER, ROCK_HEAD, STENCH, STICKY_HOLD, UNNERVE,
};
use item::{
    APICOT_BERRY, BERRY_JUICE, CHERI_BERRY, ENIGMA_BERRY, FIGY_BERRY, GANLON_BERRY, JABOCA_BERRY,
    KEE_BERRY, LANSAT_BERRY, LIECHI_BERRY, LUM_BERRY, MARANGABERRY, METAL_COAT, ORAN_BERRY,
    PECHA_BERRY, PERSIM_BERRY, PETAYA_BERRY, POMEG_BERRY, RAWST_BERRY, ROWAP_BERRY, SALAC_BERRY,
    SITRUS_BERRY, STARF_BERRY,
};

// Bug Bite can use a Berry even if the attacker has its own item.
fn bite(side: Side, user: Mon, berry: Item) -> Result<(Battle, Turn)> {
    let target = mon(SNORLAX, [SPLASH]).item(berry);
    let mut b = battle(side, user.item(METAL_COAT), target)?;
    b.optional_roll_in(24, 23);
    if berry == STARF_BERRY {
        b.roll_in(5, 1);
    }
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert!(t.after.active(side.other()).hp > 117);
    held(&b, side, METAL_COAT)?;
    Ok((b, t))
}

fn heal(side: Side, berry: Item, hp: u16, after: u16, kept: Item) -> Result<()> {
    let (b, t) = bite(side, mon(EEVEE, [BUG_BITE]).hp(hp), berry)?;
    assert_eq!(t.after.active(side).hp, after);
    held(&b, side.other(), kept)
}

fn cure(side: Side, berry: Item, initial: Status, after: Status) -> Result<()> {
    let user = mon(MEW, [BUG_BITE]).status(initial);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]).item(berry))?;
    if initial == Paralysis {
        b.rolls([64]);
    }
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.before_residual.active(side).status, after);
    assert_eq!(b.party(side, 1)?.status, after);
    held(&b, side.other(), NO_ITEM)
}

fn boost(side: Side, berry: Item, expected: [i8; 5]) -> Result<()> {
    let (b, t) = bite(side, mon(EEVEE, [BUG_BITE]), berry)?;
    assert_eq!(stages(t.after.active(side)), expected);
    assert_eq!(t.after.active(side).focused(), berry == LANSAT_BERRY);
    assert_eq!(stages(t.after.active(side.other())), [0; 5]);
    held(&b, side.other(), NO_ITEM)
}

fn guard(side: Side, reply: Move, expected: Item) -> Result<()> {
    let user = mon(MEW, [BUG_BITE]).hp(50);
    let mut b = battle(side, user, mon(SNORLAX, [reply]).item(ORAN_BERRY))?;
    let t = play(&mut b, side, BUG_BITE, reply)?;
    assert_eq!(t.hits.is_empty(), reply == PROTECT);
    assert_eq!(
        t.after.active(side).hp,
        if expected == NO_ITEM { 60 } else { 50 }
    );
    held(&b, side.other(), expected)
}

fn grip(side: Side, source: Ability, grip: Ability, level: u8, expected: Item) -> Result<()> {
    let user = mon(PINSIR, [BUG_BITE]).hp(50).ability(source);
    let other = mon(GRIMER, [SPLASH])
        .level(level)
        .item(ORAN_BERRY)
        .ability(grip);
    let mut b = battle(side, user, other)?;
    b.roll_in(24, 23);
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert_eq!(t.hits[0].hp_after == 0, level == 5);
    assert_eq!(
        t.after.active(side).hp,
        if expected == NO_ITEM { 60 } else { 50 }
    );
    held(&b, side.other(), expected)
}

fn unnerve(side: Side, ability: Ability, expected: Item) -> Result<()> {
    let user = mon(MEW, [BUG_BITE]).hp(50);
    let other = mon(AERODACTYL, [SPLASH]).ability(ability).item(ORAN_BERRY);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(
        t.after.active(side).hp,
        if expected == NO_ITEM { 60 } else { 50 }
    );
    held(&b, side.other(), expected)
}

fn substitute(side: Side, level: u8, ability: Ability, remains: bool) -> Result<()> {
    let user = mon(GOLBAT, [SPLASH, BUG_BITE])
        .level(level)
        .hp(20)
        .ability(ability);
    let holder = mon(SNORLAX, [SUBSTITUTE, SPLASH]).item(ORAN_BERRY);
    let mut b = battle(side, user, holder)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    let blocked = ability != INFILTRATOR;
    assert_eq!(t.hits[0].hit_substitute, blocked);
    assert_eq!(t.after.active(side.other()).behind_substitute(), remains);
    assert_eq!(t.after.active(side).hp, if blocked { 20 } else { 30 });
    held(&b, side.other(), if blocked { ORAN_BERRY } else { NO_ITEM })
}

fn miss(side: Side, roll: u8, expected: Item) -> Result<()> {
    let user = mon(MEW, [BUG_BITE]).hp(50);
    let other = mon(SNORLAX, [SPLASH]).item(ORAN_BERRY);
    let mut b = builder(side, user, other)
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll);
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert_eq!(t.hits.is_empty(), expected == ORAN_BERRY);
    assert_eq!(
        t.after.active(side).hp,
        if expected == NO_ITEM { 60 } else { 50 }
    );
    held(&b, side.other(), expected)
}

both_sides!(
    oran_restores_above_half_hp,
    heal(ORAN_BERRY, 80, 90, NO_ITEM)
);
both_sides!(oran_stops_at_full_hp, heal(ORAN_BERRY, 129, 130, NO_ITEM));
both_sides!(
    oran_is_consumed_at_full_hp,
    heal(ORAN_BERRY, 130, 130, NO_ITEM)
);
both_sides!(
    sitrus_restores_above_half_hp,
    heal(SITRUS_BERRY, 80, 112, NO_ITEM)
);
both_sides!(
    sitrus_stops_at_full_hp,
    heal(SITRUS_BERRY, 129, 130, NO_ITEM)
);
both_sides!(
    sitrus_is_consumed_at_full_hp,
    heal(SITRUS_BERRY, 130, 130, NO_ITEM)
);
both_sides!(
    figy_restores_above_half_hp,
    heal(FIGY_BERRY, 80, 123, NO_ITEM)
);
both_sides!(figy_stops_at_full_hp, heal(FIGY_BERRY, 129, 130, NO_ITEM));
both_sides!(
    figy_is_consumed_at_full_hp,
    heal(FIGY_BERRY, 130, 130, NO_ITEM)
);
both_sides!(
    enigma_restores_above_half_hp,
    heal(ENIGMA_BERRY, 80, 112, NO_ITEM)
);
both_sides!(
    enigma_stops_at_full_hp,
    heal(ENIGMA_BERRY, 129, 130, NO_ITEM)
);
both_sides!(
    enigma_is_consumed_at_full_hp,
    heal(ENIGMA_BERRY, 130, 130, NO_ITEM)
);
both_sides!(
    berry_juice_restores_above_half_hp,
    heal(BERRY_JUICE, 80, 100, NO_ITEM)
);
both_sides!(
    berry_juice_stops_at_full_hp,
    heal(BERRY_JUICE, 129, 130, NO_ITEM)
);
both_sides!(
    berry_juice_is_consumed_at_full_hp,
    heal(BERRY_JUICE, 130, 130, NO_ITEM)
);
both_sides!(
    metal_coat_stays_with_the_holder,
    heal(METAL_COAT, 80, 80, METAL_COAT)
);
both_sides!(
    pomeg_stays_with_the_holder,
    heal(POMEG_BERRY, 80, 80, POMEG_BERRY)
);
both_sides!(
    appropriate_berry_cures_poison,
    cure(PECHA_BERRY, Poison, Healthy)
);
both_sides!(lum_cures_poison, cure(LUM_BERRY, Poison, Healthy));
both_sides!(
    other_berry_is_used_without_curing_poison,
    cure(RAWST_BERRY, Poison, Poison)
);
both_sides!(
    appropriate_berry_cures_bad_poison,
    cure(PECHA_BERRY, Toxic, Healthy)
);
both_sides!(lum_cures_bad_poison, cure(LUM_BERRY, Toxic, Healthy));
both_sides!(
    other_berry_is_used_without_curing_bad_poison,
    cure(RAWST_BERRY, Toxic, Toxic)
);
both_sides!(
    appropriate_berry_cures_burn,
    cure(RAWST_BERRY, Burn, Healthy)
);
both_sides!(lum_cures_burn, cure(LUM_BERRY, Burn, Healthy));
both_sides!(
    other_berry_is_used_without_curing_burn,
    cure(PECHA_BERRY, Burn, Burn)
);
both_sides!(
    appropriate_berry_cures_paralysis,
    cure(CHERI_BERRY, Paralysis, Healthy)
);
both_sides!(lum_cures_paralysis, cure(LUM_BERRY, Paralysis, Healthy));
both_sides!(
    other_berry_is_used_without_curing_paralysis,
    cure(PECHA_BERRY, Paralysis, Paralysis)
);
both_sides!(
    liechi_benefits_the_attacker,
    boost(LIECHI_BERRY, [1, 0, 0, 0, 0])
);
both_sides!(
    ganlon_benefits_the_attacker,
    boost(GANLON_BERRY, [0, 1, 0, 0, 0])
);
both_sides!(
    salac_benefits_the_attacker,
    boost(SALAC_BERRY, [0, 0, 1, 0, 0])
);
both_sides!(
    petaya_benefits_the_attacker,
    boost(PETAYA_BERRY, [0, 0, 0, 1, 0])
);
both_sides!(
    apicot_benefits_the_attacker,
    boost(APICOT_BERRY, [0, 0, 0, 0, 1])
);
both_sides!(kee_benefits_the_attacker, boost(KEE_BERRY, [0, 1, 0, 0, 0]));
both_sides!(
    maranga_benefits_the_attacker,
    boost(MARANGABERRY, [0, 0, 0, 0, 1])
);
both_sides!(
    starf_benefits_the_attacker,
    boost(STARF_BERRY, [0, 2, 0, 0, 0])
);
both_sides!(
    lansat_benefits_the_attacker,
    boost(LANSAT_BERRY, [0, 0, 0, 0, 0])
);
both_sides!(
    persim_does_not_raise_a_stat,
    boost(PERSIM_BERRY, [0, 0, 0, 0, 0])
);
both_sides!(
    jaboca_reacts_before_the_theft,
    heal(JABOCA_BERRY, 80, 64, NO_ITEM)
);
both_sides!(
    rowap_is_eaten_without_retaliation,
    heal(ROWAP_BERRY, 80, 80, NO_ITEM)
);
both_sides!(protect_prevents_the_theft, guard(PROTECT, ORAN_BERRY));
both_sides!(splash_allows_the_theft, guard(SPLASH, NO_ITEM));
both_sides!(
    sticky_hold_keeps_the_berry,
    grip(HYPER_CUTTER, STICKY_HOLD, 50, ORAN_BERRY)
);
both_sides!(
    stench_cannot_keep_the_berry,
    grip(HYPER_CUTTER, STENCH, 50, NO_ITEM)
);
both_sides!(
    mold_breaker_ignores_sticky_hold,
    grip(MOLD_BREAKER, STICKY_HOLD, 50, NO_ITEM)
);
both_sides!(
    knocking_out_sticky_hold_releases_the_berry,
    grip(HYPER_CUTTER, STICKY_HOLD, 5, NO_ITEM)
);
both_sides!(
    knocking_out_stench_releases_the_berry,
    grip(HYPER_CUTTER, STENCH, 5, NO_ITEM)
);
both_sides!(
    unnerve_stops_a_stolen_berry_in_this_game,
    unnerve(UNNERVE, ORAN_BERRY)
);
both_sides!(rock_head_permits_the_theft, unnerve(ROCK_HEAD, NO_ITEM));
both_sides!(
    infiltrator_reaches_the_holder,
    substitute(20, INFILTRATOR, true)
);
both_sides!(a_miss_prevents_theft, miss(99, ORAN_BERRY));
both_sides!(low_accuracy_can_still_hit, miss(0, NO_ITEM));

#[test]
#[ignore = "Bug Bite takes the Berry through a substitute. See docs/regressions.md."]
fn player_an_intact_substitute_prevents_theft() -> Result<()> {
    substitute(Player, 20, INNER_FOCUS, true)
}

#[test]
#[ignore = "Bug Bite takes the Berry through a substitute. See docs/regressions.md."]
fn player_a_broken_substitute_prevents_theft() -> Result<()> {
    substitute(Player, 90, INNER_FOCUS, false)
}

#[test]
#[ignore = "Bug Bite takes the Berry through a substitute. See docs/regressions.md."]
fn opponent_an_intact_substitute_prevents_theft() -> Result<()> {
    substitute(Opponent, 20, INNER_FOCUS, true)
}

#[test]
#[ignore = "Bug Bite takes the Berry through a substitute. See docs/regressions.md."]
fn opponent_a_broken_substitute_prevents_theft() -> Result<()> {
    substitute(Opponent, 90, INNER_FOCUS, false)
}
