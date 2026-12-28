use super::*;
use ability::{INFILTRATOR, INNER_FOCUS, PICKPOCKET};
use item::{METAL_COAT, SILK_SCARF};

fn transfer(side: Side, movement: Move, ability: Ability, level: u8, setup: Move) -> Result<()> {
    let accessory = if movement == TRICK {
        SILK_SCARF
    } else {
        NO_ITEM
    };
    let user = mon(GOLBAT, [SPLASH, movement])
        .ability(ability)
        .level(level)
        .item(accessory);
    let target = mon(SNORLAX, [SUBSTITUTE, SPLASH]).item(METAL_COAT);
    let mut b = battle(side, user, target)?;
    let first = play(&mut b, side, SPLASH, setup)?;
    let sub = setup == SUBSTITUTE;
    assert_eq!(first.after.active(side.other()).behind_substitute(), sub);
    pair(&b, side, accessory, METAL_COAT)?;
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    let blocked = sub && ability != INFILTRATOR;
    if movement != TRICK {
        let hit = t.hits[0];
        assert_eq!(hit.hit_substitute, blocked);
        assert_eq!(hit.damage() == 0, blocked);
        assert_eq!(hit.substitute_after > 0, sub && (!blocked || level == 20));
    }
    let (own, other) = match movement {
        _ if blocked => (accessory, METAL_COAT),
        TRICK => (METAL_COAT, SILK_SCARF),
        THIEF => (METAL_COAT, NO_ITEM),
        _ => (NO_ITEM, NO_ITEM),
    };
    pair(&b, side, own, other)
}

fn pickpocket(side: Side, ability: Ability, level: u8, setup: Move) -> Result<()> {
    let user = mon(GOLBAT, [SPLASH, TACKLE])
        .ability(ability)
        .level(level)
        .item(METAL_COAT);
    let target = mon(SNEASEL, [SUBSTITUTE, SPLASH]).ability(PICKPOCKET);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, SPLASH, setup)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    let blocked = setup == SUBSTITUTE && ability != INFILTRATOR;
    assert_eq!(t.hits[0].hit_substitute, blocked);
    assert_eq!(
        t.hits[0].substitute_after > 0,
        setup == SUBSTITUTE && (!blocked || level == 20)
    );
    if blocked {
        pair(&b, side, METAL_COAT, NO_ITEM)
    } else {
        pair(&b, side, NO_ITEM, METAL_COAT)
    }
}

both_sides!(
    thief_is_blocked_by_an_intact_substitute,
    transfer(THIEF, INNER_FOCUS, 20, SUBSTITUTE)
);
both_sides!(
    thief_works_after_a_direct_hit,
    transfer(THIEF, INNER_FOCUS, 20, SPLASH)
);
both_sides!(
    thief_works_with_infiltrator,
    transfer(THIEF, INFILTRATOR, 20, SUBSTITUTE)
);
both_sides!(
    knock_off_is_blocked_by_an_intact_substitute,
    transfer(KNOCK_OFF, INNER_FOCUS, 20, SUBSTITUTE)
);
both_sides!(
    knock_off_works_after_a_direct_hit,
    transfer(KNOCK_OFF, INNER_FOCUS, 20, SPLASH)
);
both_sides!(
    knock_off_works_with_infiltrator,
    transfer(KNOCK_OFF, INFILTRATOR, 20, SUBSTITUTE)
);
both_sides!(
    trick_is_blocked_by_an_intact_substitute,
    transfer(TRICK, INNER_FOCUS, 20, SUBSTITUTE)
);
both_sides!(
    trick_works_without_a_substitute,
    transfer(TRICK, INNER_FOCUS, 20, SPLASH)
);
both_sides!(
    trick_works_with_infiltrator,
    transfer(TRICK, INFILTRATOR, 20, SUBSTITUTE)
);
both_sides!(
    pickpocket_works_after_a_direct_hit,
    pickpocket(INNER_FOCUS, 20, SPLASH)
);
both_sides!(
    pickpocket_works_with_infiltrator,
    pickpocket(INFILTRATOR, 20, SUBSTITUTE)
);

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn player_thief_is_blocked_when_the_substitute_breaks() -> Result<()> {
    transfer(Player, THIEF, INNER_FOCUS, 90, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn player_knock_off_is_blocked_when_the_substitute_breaks() -> Result<()> {
    transfer(Player, KNOCK_OFF, INNER_FOCUS, 90, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn player_pickpocket_is_blocked_by_an_intact_substitute() -> Result<()> {
    pickpocket(Player, INNER_FOCUS, 20, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn player_pickpocket_is_blocked_when_the_substitute_breaks() -> Result<()> {
    pickpocket(Player, INNER_FOCUS, 90, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn opponent_thief_is_blocked_when_the_substitute_breaks() -> Result<()> {
    transfer(Opponent, THIEF, INNER_FOCUS, 90, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn opponent_knock_off_is_blocked_when_the_substitute_breaks() -> Result<()> {
    transfer(Opponent, KNOCK_OFF, INNER_FOCUS, 90, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn opponent_pickpocket_is_blocked_by_an_intact_substitute() -> Result<()> {
    pickpocket(Opponent, INNER_FOCUS, 20, SUBSTITUTE)
}

#[test]
#[ignore = "The substitute took the hit but the game transferred or removed the item. See docs/regressions.md."]
fn opponent_pickpocket_is_blocked_when_the_substitute_breaks() -> Result<()> {
    pickpocket(Opponent, INNER_FOCUS, 90, SUBSTITUTE)
}
