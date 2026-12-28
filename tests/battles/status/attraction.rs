use super::*;
use ability::{OBLIVIOUS, OWN_TEMPO};
use item::{DESTINY_KNOT, MENTAL_HERB, NO_ITEM};

fn gender(side: Side, target: Mon, user: Mon, expected: bool) -> Result<()> {
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, SPLASH, ATTRACT)?;
    assert_eq!(t.after.active(side).attracted(), expected);
    assert_eq!(t.messages.contains("fell in love!"), expected);
    Ok(())
}

fn barrier(side: Side, setup: Move, expected: bool) -> Result<()> {
    let target = mon(EEVEE, [setup]).female(true);
    let mut b = battle(side, target, mon(SNORLAX, [ATTRACT]))?;
    let t = play(&mut b, side, setup, ATTRACT)?;
    assert_eq!(t.first, side);
    let active = t.after.active(side);
    assert_eq!(active.behind_substitute(), setup == SUBSTITUTE);
    assert_eq!(active.safeguard > 0, setup == SAFEGUARD);
    assert_eq!(active.attracted(), expected);
    Ok(())
}

fn act(side: Side, byte: u8, stage: i8) -> Result<()> {
    let target = mon(EEVEE, [SPLASH, SWORDS_DANCE]).female(true);
    let mut b = battle(side, target, mon(SNORLAX, [ATTRACT, SPLASH]))?;
    play(&mut b, side, SPLASH, ATTRACT)?;
    b.rolls([byte]);
    let t = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert!(t.before.active(side).attracted());
    assert!(t.after.active(side).attracted());
    t.messages.assert_contains("is in love with");
    assert_eq!(
        t.messages.contains("infatuation kept it from attacking!"),
        stage == 0
    );
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), stage);
    assert_eq!(
        t.before.active(side).pp(SWORDS_DANCE) - user.pp(SWORDS_DANCE),
        u8::from(stage != 0)
    );
    Ok(())
}

fn knot(side: Side, held: Item, ability: Ability, other: Item, returned: bool) -> Result<()> {
    let target = mon(EEVEE, [SPLASH]).female(true).item(held);
    let user = mon(SLOWPOKE, [ATTRACT]).ability(ability).item(other);
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, SPLASH, ATTRACT)?;
    let owner = t.after.active(side);
    let source = t.after.active(side.other());
    assert!(owner.attracted());
    assert_eq!(owner.item, held);
    assert_eq!(source.attracted(), returned);
    let consumed = held == DESTINY_KNOT && ability != OBLIVIOUS && other == MENTAL_HERB;
    assert_eq!(source.item, if consumed { NO_ITEM } else { other });
    Ok(())
}

fn leaves(side: Side, source_leaves: bool, target_leaves: bool, remains: bool) -> Result<()> {
    let target = [mon(EEVEE, [SPLASH]).female(true), mon(MEW, [SPLASH])];
    let user = [mon(SNORLAX, [ATTRACT, SPLASH]), mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, target, user)?;
    play(&mut b, side, SPLASH, ATTRACT)?;
    let action = |leave| if leave { switch(2) } else { SPLASH.into() };
    let t = play(&mut b, side, action(target_leaves), action(source_leaves))?;
    assert!(t.before.active(side).attracted());
    assert_eq!(t.after.active(side).attracted(), remains);
    Ok(())
}

both_sides!(
    attract_works_on_a_female,
    gender(
        mon(EEVEE, [SPLASH]).female(true),
        mon(SNORLAX, [ATTRACT]),
        true
    )
);
both_sides!(
    attract_works_on_a_male,
    gender(
        mon(EEVEE, [SPLASH]),
        mon(SNORLAX, [ATTRACT]).female(true),
        true
    )
);
both_sides!(
    two_males_cannot_attract,
    gender(mon(EEVEE, [SPLASH]), mon(SNORLAX, [ATTRACT]), false)
);
both_sides!(
    two_females_cannot_attract,
    gender(
        mon(EEVEE, [SPLASH]).female(true),
        mon(SNORLAX, [ATTRACT]).female(true),
        false
    )
);
both_sides!(
    a_genderless_target_resists_attract,
    gender(
        mon(MAGNEMITE, [SPLASH]),
        mon(SNORLAX, [ATTRACT]).female(true),
        false
    )
);
both_sides!(
    a_genderless_user_cannot_attract,
    gender(
        mon(EEVEE, [SPLASH]).female(true),
        mon(MAGNEMITE, [ATTRACT]),
        false
    )
);
both_sides!(
    oblivious_prevents_attraction,
    gender(
        mon(SLOWPOKE, [SPLASH]).ability(OBLIVIOUS),
        mon(SNORLAX, [ATTRACT]).female(true),
        false
    )
);
both_sides!(
    own_tempo_allows_attraction,
    gender(
        mon(SLOWPOKE, [SPLASH]).ability(OWN_TEMPO),
        mon(SNORLAX, [ATTRACT]).female(true),
        true
    )
);
both_sides!(substitute_permits_attraction, barrier(SUBSTITUTE, true));
both_sides!(safeguard_permits_attraction, barrier(SAFEGUARD, true));
both_sides!(protect_stops_attraction, barrier(PROTECT, false));
both_sides!(splash_permits_attraction, barrier(SPLASH, true));
both_sides!(love_stops_the_move_on_0, act(0, 0));
both_sides!(love_stops_the_move_on_127, act(127, 0));
both_sides!(love_allows_the_move_on_128, act(128, 2));
both_sides!(love_allows_the_move_on_255, act(255, 2));
both_sides!(
    destiny_knot_returns_attraction,
    knot(DESTINY_KNOT, OWN_TEMPO, NO_ITEM, true)
);
both_sides!(
    no_return_without_destiny_knot,
    knot(NO_ITEM, OWN_TEMPO, NO_ITEM, false)
);
both_sides!(
    oblivious_prevents_the_return,
    knot(DESTINY_KNOT, OBLIVIOUS, NO_ITEM, false)
);
both_sides!(
    mental_herb_removes_the_return,
    knot(DESTINY_KNOT, OWN_TEMPO, MENTAL_HERB, false)
);
both_sides!(
    oblivious_keeps_mental_herb,
    knot(DESTINY_KNOT, OBLIVIOUS, MENTAL_HERB, false)
);
both_sides!(
    no_return_keeps_mental_herb,
    knot(NO_ITEM, OWN_TEMPO, MENTAL_HERB, false)
);
both_sides!(
    attraction_ends_when_the_source_leaves,
    leaves(true, false, false)
);
both_sides!(
    attraction_ends_when_the_target_leaves,
    leaves(false, true, false)
);
both_sides!(
    attraction_continues_while_both_stay,
    leaves(false, false, true)
);
