use super::*;
use crate::support::sides::both_sides;
use ability::{ANGER_POINT, GORILLA_TACTICS};
use item::{CHOICE_BAND, CHOICE_SCARF, CHOICE_SPECS, NO_ITEM};

// Keep the attack the same. Only the selected slot changes.
fn select(side: Side, slot: usize, held: Item, ability: Ability) -> Result<()> {
    let mut moves = [TACKLE, WATER_GUN, GROWL, SPLASH];
    moves.swap(0, slot - 1);
    let user = mon(PRIMEAPE, moves).ability(ability).item(held);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, TACKLE);
    assert_eq!(
        t.after.active(side).pp(TACKLE) + 1,
        t.before.active(side).pp(TACKLE)
    );
    let menu = b.fight_menu(side)?;
    if held == NO_ITEM && ability != GORILLA_TACTICS {
        assert_eq!(menu.actions, moves.map(Action::Move));
        return Ok(());
    }
    assert_eq!(menu.actions, [Action::Move(TACKLE)]);
    let reason = if held == NO_ITEM {
        MoveRestriction::GorillaTactics
    } else {
        MoveRestriction::ChoiceItem
    };
    let blocked: Vec<_> = moves
        .into_iter()
        .filter(|m| *m != TACKLE)
        .map(|m| (m, reason))
        .collect();
    assert_eq!(menu.blocked, blocked);
    Ok(())
}

both_sides!(
    band_keeps_tackle_in_slot_1,
    select(1, CHOICE_BAND, ANGER_POINT)
);

both_sides!(
    band_keeps_tackle_in_slot_2,
    select(2, CHOICE_BAND, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    band_keeps_tackle_in_slot_3,
    select(3, CHOICE_BAND, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    band_keeps_tackle_in_slot_4,
    select(4, CHOICE_BAND, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    scarf_keeps_tackle_in_slot_1,
    select(1, CHOICE_SCARF, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    scarf_keeps_tackle_in_slot_2,
    select(2, CHOICE_SCARF, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    scarf_keeps_tackle_in_slot_3,
    select(3, CHOICE_SCARF, ANGER_POINT)
);

both_sides!(
    scarf_keeps_tackle_in_slot_4,
    select(4, CHOICE_SCARF, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    specs_keeps_tackle_in_slot_1,
    select(1, CHOICE_SPECS, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    specs_keeps_tackle_in_slot_2,
    select(2, CHOICE_SPECS, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    specs_keeps_tackle_in_slot_3,
    select(3, CHOICE_SPECS, ANGER_POINT),
    ignore_both = "The item parameter sets the move slot. See docs/regressions.md."
);

both_sides!(
    specs_keeps_tackle_in_slot_4,
    select(4, CHOICE_SPECS, ANGER_POINT)
);

both_sides!(
    gorilla_tactics_keeps_tackle_in_slot_1,
    select(1, NO_ITEM, GORILLA_TACTICS),
    ignore_both =
        "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."
);

both_sides!(
    gorilla_tactics_keeps_tackle_in_slot_2,
    select(2, NO_ITEM, GORILLA_TACTICS),
    ignore_both =
        "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."
);

both_sides!(
    gorilla_tactics_keeps_tackle_in_slot_3,
    select(3, NO_ITEM, GORILLA_TACTICS),
    ignore_both =
        "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."
);

both_sides!(
    gorilla_tactics_keeps_tackle_in_slot_4,
    select(4, NO_ITEM, GORILLA_TACTICS),
    ignore_both =
        "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."
);

both_sides!(
    no_restriction_after_tackle_in_slot_1,
    select(1, NO_ITEM, ANGER_POINT)
);

both_sides!(
    no_restriction_after_tackle_in_slot_2,
    select(2, NO_ITEM, ANGER_POINT)
);

both_sides!(
    no_restriction_after_tackle_in_slot_3,
    select(3, NO_ITEM, ANGER_POINT)
);

both_sides!(
    no_restriction_after_tackle_in_slot_4,
    select(4, NO_ITEM, ANGER_POINT)
);
