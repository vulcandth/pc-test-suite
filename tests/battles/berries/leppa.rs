use super::*;
use ability::{CUD_CHEW, SAP_SIPPER, SHED_SKIN, UNNERVE};
use item::LEPPA_BERRY;

const MOVES: [Move; 4] = [SPLASH, AGILITY, AMNESIA, DEFENSE_CURL];

fn slot(side: Side, index: usize, start: u8, other: Ability, after: u8, kept: Item) -> Result<()> {
    let movement = MOVES[index];
    let user = mon(MEW, MOVES)
        .item(LEPPA_BERRY)
        .pp_ups(movement, 2)
        .pp(movement, start);
    let mut b = battle(side, user, mon(EKANS, [SPLASH]).ability(other))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let user = t.after.active(side);
    let party = b.party(side, 1)?;
    for m in MOVES {
        let pp = if m == movement {
            after
        } else {
            t.before.active(side).pp(m)
        };
        assert_eq!(user.pp(m), pp);
        assert_eq!(party.pp(m), pp);
    }
    assert_eq!(user.pp_ups(movement), 2);
    assert_eq!(party.pp_ups(movement), 2);
    held(&b, side, kept)
}

// The second use restores the first move with missing PP. It skips all full slots.
fn second(side: Side, ability: Ability, earlier: u8, expected: u8, spent: u8) -> Result<()> {
    let user = mon(FARIGIRAF, MOVES)
        .item(LEPPA_BERRY)
        .ability(ability)
        .pp_ups(AGILITY, 1)
        .pp(AGILITY, earlier)
        .pp(AMNESIA, 1);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    let first = play(&mut b, side, AMNESIA, SPLASH)?;
    assert_eq!(first.after.active(side).pp(AMNESIA), 10);
    held(&b, side, NO_ITEM)?;
    let t = play(&mut b, side, DEFENSE_CURL, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.pp(SPLASH), 40);
    assert_eq!(user.pp(AGILITY), expected);
    assert_eq!(user.pp_ups(AGILITY), 1);
    assert_eq!(user.pp(AMNESIA), spent);
    assert_eq!(user.pp(DEFENSE_CURL), 39);
    assert_eq!(t.messages.contains("Cud Chew"), ability == CUD_CHEW);
    let party = b.party(side, 1)?;
    for m in MOVES {
        assert_eq!(party.pp(m), user.pp(m));
    }
    held(&b, side, NO_ITEM)
}

fn bite(side: Side, held_item: Item, earlier: u8, restored: u8, own: u8) -> Result<()> {
    let user = mon(MEW, [SPLASH, AGILITY, BUG_BITE, AMNESIA])
        .level(25)
        .pp_ups(AGILITY, 1)
        .pp(AGILITY, earlier)
        .pp(BUG_BITE, 6);
    let target = mon(SNORLAX, [SPLASH]).item(held_item);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, BUG_BITE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.pp(AGILITY), restored);
    assert_eq!(user.pp_ups(AGILITY), 1);
    assert_eq!(user.pp(BUG_BITE), own);
    assert_eq!(user.pp(SPLASH), 40);
    assert_eq!(user.pp(AMNESIA), 20);
    held(&b, side.other(), NO_ITEM)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn player_reuse_reaches_the_maximum_for_an_earlier_move() -> Result<()> {
    second(Player, CUD_CHEW, 35, 36, 10)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn player_reuse_skips_two_full_moves() -> Result<()> {
    second(Player, CUD_CHEW, 36, 36, 20)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn player_reuse_restores_at_most_ten_for_an_earlier_move() -> Result<()> {
    second(Player, CUD_CHEW, 12, 22, 10)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn opponent_reuse_reaches_the_maximum_for_an_earlier_move() -> Result<()> {
    second(Opponent, CUD_CHEW, 35, 36, 10)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn opponent_reuse_skips_two_full_moves() -> Result<()> {
    second(Opponent, CUD_CHEW, 36, 36, 20)
}

#[test]
#[ignore = "Cud Chew restores PP one turn late. See docs/regressions.md."]
fn opponent_reuse_restores_at_most_ten_for_an_earlier_move() -> Result<()> {
    second(Opponent, CUD_CHEW, 12, 22, 10)
}
both_sides!(
    slot_1_restores_ten_at_zero,
    slot(0, 1, SHED_SKIN, 10, NO_ITEM)
);
both_sides!(slot_1_waits_at_one, slot(0, 2, SHED_SKIN, 1, LEPPA_BERRY));
both_sides!(
    slot_1_unnerve_prevents_recovery,
    slot(0, 1, UNNERVE, 0, LEPPA_BERRY)
);
both_sides!(
    slot_2_restores_ten_at_zero,
    slot(1, 1, SHED_SKIN, 10, NO_ITEM)
);
both_sides!(slot_2_waits_at_one, slot(1, 2, SHED_SKIN, 1, LEPPA_BERRY));
both_sides!(
    slot_2_unnerve_prevents_recovery,
    slot(1, 1, UNNERVE, 0, LEPPA_BERRY)
);
both_sides!(
    slot_3_restores_ten_at_zero,
    slot(2, 1, SHED_SKIN, 10, NO_ITEM)
);
both_sides!(slot_3_waits_at_one, slot(2, 2, SHED_SKIN, 1, LEPPA_BERRY));
both_sides!(
    slot_3_unnerve_prevents_recovery,
    slot(2, 1, UNNERVE, 0, LEPPA_BERRY)
);
both_sides!(
    slot_4_restores_ten_at_zero,
    slot(3, 1, SHED_SKIN, 10, NO_ITEM)
);
both_sides!(slot_4_waits_at_one, slot(3, 2, SHED_SKIN, 1, LEPPA_BERRY));
both_sides!(
    slot_4_unnerve_prevents_recovery,
    slot(3, 1, UNNERVE, 0, LEPPA_BERRY)
);
both_sides!(
    reuse_sap_sipper_leaves_the_earlier_move_alone,
    second(SAP_SIPPER, 35, 35, 10)
);
both_sides!(
    reuse_sap_sipper_cannot_repeat_the_last_restore,
    second(SAP_SIPPER, 36, 36, 10)
);
both_sides!(
    bug_bite_caps_recovery_at_the_pp_up_limit,
    bite(LEPPA_BERRY, 35, 36, 5)
);
both_sides!(
    bug_bite_skips_two_moves_at_full_pp,
    bite(LEPPA_BERRY, 36, 36, 15)
);
both_sides!(
    bug_bite_restores_ten_to_an_earlier_move,
    bite(LEPPA_BERRY, 9, 19, 5)
);
both_sides!(
    bug_bite_no_recovery_for_the_earlier_move_without_a_berry,
    bite(NO_ITEM, 9, 9, 5)
);
both_sides!(
    bug_bite_no_recovery_for_the_attack_without_a_berry,
    bite(NO_ITEM, 36, 36, 5)
);
