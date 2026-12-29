use super::*;
use crate::support::sides::both_sides;
use ability::IMPOSTER;
use item::{CHOICE_BAND, CHOICE_SCARF, CHOICE_SPECS, NO_ITEM};

// Imposter copies the moves before Ditto spends any PP.
fn copied(side: Side, item: Item) -> Result<()> {
    let ditto = mon(DITTO, [TRANSFORM]).ability(IMPOSTER).item(item);
    let target = mon(EEVEE, [SPLASH, TACKLE]);
    let mut b = battle(side, ditto, target)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert!(t.before.active(side).transformed());
    assert_eq!(t.after.active(side).pp(TACKLE), 4);
    assert_eq!(t.after.active(side).item, item);
    let menu = b.fight_menu(side)?;
    if item == NO_ITEM {
        assert_eq!(menu.actions, [Action::Move(SPLASH), Action::Move(TACKLE)]);
    } else {
        assert_eq!(menu.actions, [Action::Move(TACKLE)]);
        assert_eq!(menu.blocked, [(SPLASH, MoveRestriction::ChoiceItem)]);
    }
    Ok(())
}

both_sides!(
    band_keeps_the_copied_tackle,
    copied(CHOICE_BAND),
    ignore_both = "A Choice item does not lock the first copied move. See docs/regressions.md."
);
both_sides!(
    scarf_keeps_the_copied_tackle,
    copied(CHOICE_SCARF),
    ignore_both = "A Choice item does not lock the first copied move. See docs/regressions.md."
);
both_sides!(
    specs_keep_the_copied_tackle,
    copied(CHOICE_SPECS),
    ignore_both = "A Choice item does not lock the first copied move. See docs/regressions.md."
);
both_sides!(
    both_copied_slots_stay_available_without_an_item,
    copied(NO_ITEM)
);
