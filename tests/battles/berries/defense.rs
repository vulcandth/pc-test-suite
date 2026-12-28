use super::*;
use ability::{
    CONTRARY, IMMUNITY, PARENTAL_BOND, POISON_POINT, ROCK_HEAD, SHEER_FORCE, SOLID_ROCK, STENCH,
    STICKY_HOLD, UNNERVE,
};
use item::{KEE_BERRY, MARANGABERRY};

fn verify(b: &Battle, side: Side, berry: Item, stage: i8, kept: Item) -> Result<()> {
    let user = b.state().active(side);
    let stat = if berry == KEE_BERRY {
        Defense
    } else {
        SpDefense
    };
    assert_eq!(
        stages(user),
        STATS.map(|s| if s == stat { stage } else { 0 })
    );
    held(b, side, kept)
}

fn category(
    side: Side,
    berry: Item,
    movement: Move,
    ability: Ability,
    activates: bool,
) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH]).ability(IMMUNITY).item(berry);
    let user = mon(AERODACTYL, [movement]).ability(ability);
    let mut b = battle(side, holder, user)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.hits[0].damage() > 0);
    assert!(t.after.active(side).hp > 0);
    verify(
        &b,
        side,
        berry,
        i8::from(activates),
        if activates { NO_ITEM } else { berry },
    )
}

fn force(side: Side, berry: Item, movement: Move, ability: Ability, activates: bool) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH]).item(berry);
    let user = mon(NIDOKING, [movement]).ability(ability);
    let mut b = battle(side, holder, user)?;
    b.optional_roll_in(100, 99);
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.hits[0].damage() > 0);
    verify(
        &b,
        side,
        berry,
        i8::from(activates),
        if activates { NO_ITEM } else { berry },
    )
}

fn substitute(side: Side, berry: Item, movement: Move, level: u8) -> Result<()> {
    let holder = mon(PSYDUCK, [SUBSTITUTE, SPLASH]).item(berry);
    let user = mon(MEW, [SPLASH, movement]).level(level);
    let mut b = battle(side, holder, user)?;
    play(&mut b, side, SUBSTITUTE, SPLASH)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.hits[0].hit_substitute);
    assert_eq!(t.after.active(side).behind_substitute(), level == 20);
    assert_eq!(t.hits[0].damage(), 0);
    verify(&b, side, berry, 0, berry)
}

fn survive(side: Side, berry: Item, movement: Move, answer: Move) -> Result<()> {
    let holder = mon(EEVEE, [answer]).item(berry).hp(10);
    let mut b = battle(side, holder, mon(MEW, [movement]))?;
    let t = play(&mut b, side, answer, movement)?;
    let hp = match answer {
        ENDURE => 1,
        PROTECT => 10,
        _ => 0,
    };
    assert_eq!(t.after.active(side).hp, hp);
    verify(
        &b,
        side,
        berry,
        i8::from(answer == ENDURE),
        if answer == ENDURE { NO_ITEM } else { berry },
    )
}

fn knock_off(side: Side, ability: Ability, stage: i8) -> Result<()> {
    let holder = mon(GRIMER, [SPLASH]).item(KEE_BERRY).ability(ability);
    let mut b = battle(side, holder, mon(EEVEE, [KNOCK_OFF]))?;
    let t = play(&mut b, side, SPLASH, KNOCK_OFF)?;
    assert!(t.hits[0].damage() > 0);
    verify(&b, side, KEE_BERRY, stage, NO_ITEM)
}

fn limit(
    side: Side,
    berry: Item,
    movement: Move,
    ability: Ability,
    start: i8,
    expected: (i8, Item),
) -> Result<()> {
    let holder = mon(SHUCKLE, [SPLASH]).item(berry).ability(ability);
    let stat = if berry == KEE_BERRY {
        Defense
    } else {
        SpDefense
    };
    let mut b = builder(side, holder, mon(MEW, [movement]))
        .stage(side, stat, start)
        .start()?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.hits[0].damage() > 0);
    let user = t.after.active(side);
    assert_eq!((user.stage(stat), user.item), expected);
    verify(&b, side, berry, expected.0, expected.1)
}

fn twice(side: Side, berry: Item, movement: Move) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH]).item(berry);
    let user = mon(KANGASKHAN, [movement]).ability(PARENTAL_BOND);
    let mut b = battle(side, holder, user)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.hits.len(), 2);
    assert!(t.hits.iter().all(|h| h.damage() > 0));
    verify(&b, side, berry, 1, NO_ITEM)
}

both_sides!(knock_off_removes_kee_before_the_raise, knock_off(STENCH, 0));
both_sides!(
    sticky_hold_allows_kee_after_knock_off,
    knock_off(STICKY_HOLD, 1)
);
both_sides!(
    kee_accepts_its_category,
    category(KEE_BERRY, TACKLE, ROCK_HEAD, true)
);
both_sides!(
    kee_ignores_the_other_category,
    category(KEE_BERRY, WATER_GUN, ROCK_HEAD, false)
);
both_sides!(
    kee_uses_the_category_of_psystrike,
    category(KEE_BERRY, PSYSTRIKE, ROCK_HEAD, false)
);
both_sides!(
    kee_accepts_fixed_damage,
    category(KEE_BERRY, SEISMIC_TOSS, ROCK_HEAD, true)
);
both_sides!(
    kee_stays_held_under_unnerve,
    category(KEE_BERRY, TACKLE, UNNERVE, false)
);
both_sides!(
    kee_ignores_a_boosted_sheer_force_move,
    force(KEE_BERRY, FIRE_PUNCH, SHEER_FORCE, false)
);
both_sides!(
    kee_accepts_an_unboosted_sheer_force_move,
    force(KEE_BERRY, TACKLE, SHEER_FORCE, true)
);
both_sides!(
    kee_accepts_a_move_with_an_unused_secondary_effect,
    force(KEE_BERRY, FIRE_PUNCH, POISON_POINT, true)
);
both_sides!(
    kee_needs_the_holder_to_survive,
    survive(KEE_BERRY, SEISMIC_TOSS, SPLASH)
);
both_sides!(
    kee_activates_after_endure,
    survive(KEE_BERRY, SEISMIC_TOSS, ENDURE)
);
both_sides!(
    kee_does_not_activate_after_protect,
    survive(KEE_BERRY, SEISMIC_TOSS, PROTECT)
);
both_sides!(
    kee_raises_to_the_limit,
    limit(KEE_BERRY, SEISMIC_TOSS, SOLID_ROCK, 5, (6, NO_ITEM))
);
both_sides!(
    kee_lowers_with_contrary,
    limit(KEE_BERRY, SEISMIC_TOSS, CONTRARY, 0, (-1, NO_ITEM))
);
both_sides!(
    kee_raises_only_once_per_pair,
    twice(KEE_BERRY, SEISMIC_TOSS)
);
both_sides!(
    maranga_accepts_its_category,
    category(MARANGABERRY, WATER_GUN, ROCK_HEAD, true)
);
both_sides!(
    maranga_ignores_the_other_category,
    category(MARANGABERRY, TACKLE, ROCK_HEAD, false)
);
both_sides!(
    maranga_uses_the_category_of_psystrike,
    category(MARANGABERRY, PSYSTRIKE, ROCK_HEAD, true)
);
both_sides!(
    maranga_accepts_fixed_damage,
    category(MARANGABERRY, DRAGON_RAGE, ROCK_HEAD, true)
);
both_sides!(
    maranga_stays_held_under_unnerve,
    category(MARANGABERRY, WATER_GUN, UNNERVE, false)
);
both_sides!(
    maranga_ignores_a_boosted_sheer_force_move,
    force(MARANGABERRY, EMBER, SHEER_FORCE, false)
);
both_sides!(
    maranga_accepts_an_unboosted_sheer_force_move,
    force(MARANGABERRY, WATER_GUN, SHEER_FORCE, true)
);
both_sides!(
    maranga_accepts_a_move_with_an_unused_secondary_effect,
    force(MARANGABERRY, EMBER, POISON_POINT, true)
);
both_sides!(
    maranga_needs_the_holder_to_survive,
    survive(MARANGABERRY, DRAGON_RAGE, SPLASH)
);
both_sides!(
    maranga_activates_after_endure,
    survive(MARANGABERRY, DRAGON_RAGE, ENDURE)
);
both_sides!(
    maranga_does_not_activate_after_protect,
    survive(MARANGABERRY, DRAGON_RAGE, PROTECT)
);
both_sides!(
    maranga_raises_to_the_limit,
    limit(MARANGABERRY, DRAGON_RAGE, SOLID_ROCK, 5, (6, NO_ITEM))
);
both_sides!(
    maranga_lowers_with_contrary,
    limit(MARANGABERRY, DRAGON_RAGE, CONTRARY, 0, (-1, NO_ITEM))
);
both_sides!(
    maranga_raises_only_once_per_pair,
    twice(MARANGABERRY, DRAGON_RAGE)
);

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn player_kee_stays_held_behind_an_intact_substitute() -> Result<()> {
    substitute(Player, KEE_BERRY, SEISMIC_TOSS, 20)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn player_kee_stays_held_behind_a_broken_substitute() -> Result<()> {
    substitute(Player, KEE_BERRY, SEISMIC_TOSS, 50)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn player_maranga_stays_held_behind_an_intact_substitute() -> Result<()> {
    substitute(Player, MARANGABERRY, NIGHT_SHADE, 20)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn player_maranga_stays_held_behind_a_broken_substitute() -> Result<()> {
    substitute(Player, MARANGABERRY, NIGHT_SHADE, 50)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn opponent_kee_stays_held_behind_an_intact_substitute() -> Result<()> {
    substitute(Opponent, KEE_BERRY, SEISMIC_TOSS, 20)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn opponent_kee_stays_held_behind_a_broken_substitute() -> Result<()> {
    substitute(Opponent, KEE_BERRY, SEISMIC_TOSS, 50)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn opponent_maranga_stays_held_behind_an_intact_substitute() -> Result<()> {
    substitute(Opponent, MARANGABERRY, NIGHT_SHADE, 20)
}

#[test]
#[ignore = "A substitute can activate the Defense Berry. See docs/regressions.md."]
fn opponent_maranga_stays_held_behind_a_broken_substitute() -> Result<()> {
    substitute(Opponent, MARANGABERRY, NIGHT_SHADE, 50)
}

// Check the stat and the item separately at each limit.
both_sides!(
    kee_stays_held_at_plus_six,
    limit(KEE_BERRY, SEISMIC_TOSS, SOLID_ROCK, 6, (6, KEE_BERRY))
);
both_sides!(
    kee_raises_from_minus_six,
    limit(KEE_BERRY, SEISMIC_TOSS, SOLID_ROCK, -6, (-5, NO_ITEM))
);
both_sides!(
    kee_stays_held_at_minus_six_with_contrary,
    limit(KEE_BERRY, SEISMIC_TOSS, CONTRARY, -6, (-6, KEE_BERRY))
);
both_sides!(
    kee_lowers_to_minus_six_with_contrary,
    limit(KEE_BERRY, SEISMIC_TOSS, CONTRARY, -5, (-6, NO_ITEM))
);
both_sides!(
    kee_lowers_from_plus_five_with_contrary,
    limit(KEE_BERRY, SEISMIC_TOSS, CONTRARY, 5, (4, NO_ITEM))
);
both_sides!(
    maranga_stays_held_at_plus_six,
    limit(MARANGABERRY, DRAGON_RAGE, SOLID_ROCK, 6, (6, MARANGABERRY))
);
both_sides!(
    maranga_raises_from_minus_six,
    limit(MARANGABERRY, DRAGON_RAGE, SOLID_ROCK, -6, (-5, NO_ITEM))
);
both_sides!(
    maranga_stays_held_at_minus_six_with_contrary,
    limit(MARANGABERRY, DRAGON_RAGE, CONTRARY, -6, (-6, MARANGABERRY))
);
both_sides!(
    maranga_lowers_to_minus_six_with_contrary,
    limit(MARANGABERRY, DRAGON_RAGE, CONTRARY, -5, (-6, NO_ITEM))
);
both_sides!(
    maranga_lowers_from_plus_five_with_contrary,
    limit(MARANGABERRY, DRAGON_RAGE, CONTRARY, 5, (4, NO_ITEM))
);

#[test]
#[ignore = "Contrary uses the Berry at +6 and lowers the stat to +5. See docs/regressions.md."]
fn player_kee_stays_held_at_plus_six_with_contrary() -> Result<()> {
    limit(Player, KEE_BERRY, SEISMIC_TOSS, CONTRARY, 6, (6, KEE_BERRY))
}

#[test]
#[ignore = "Contrary uses the Berry at +6 and lowers the stat to +5. See docs/regressions.md."]
fn player_maranga_stays_held_at_plus_six_with_contrary() -> Result<()> {
    limit(
        Player,
        MARANGABERRY,
        DRAGON_RAGE,
        CONTRARY,
        6,
        (6, MARANGABERRY),
    )
}

#[test]
#[ignore = "Contrary uses the Berry at +6 and lowers the stat to +5. See docs/regressions.md."]
fn opponent_kee_stays_held_at_plus_six_with_contrary() -> Result<()> {
    limit(
        Opponent,
        KEE_BERRY,
        SEISMIC_TOSS,
        CONTRARY,
        6,
        (6, KEE_BERRY),
    )
}

#[test]
#[ignore = "Contrary uses the Berry at +6 and lowers the stat to +5. See docs/regressions.md."]
fn opponent_maranga_stays_held_at_plus_six_with_contrary() -> Result<()> {
    limit(
        Opponent,
        MARANGABERRY,
        DRAGON_RAGE,
        CONTRARY,
        6,
        (6, MARANGABERRY),
    )
}
