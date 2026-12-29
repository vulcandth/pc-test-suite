use crate::support::sides::{battle, both_sides, held, play};
use ability::{MAGIC_GUARD, NO_GUARD, SYNCHRONIZE};
use item::{CHERI_BERRY, LUM_BERRY, NO_ITEM};
use pc_test_suite::prelude::*;

fn reflect(side: Side, ability: Ability, item: Item) -> Result<()> {
    let target = mon(ABRA, [SPLASH]).ability(ability).item(LUM_BERRY);
    let user = mon(MACHOP, [GLARE]).ability(NO_GUARD).item(item);
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, SPLASH, GLARE)?;
    held(&b, side, NO_ITEM)?;
    if ability == MAGIC_GUARD {
        t.messages.assert_absent("Synchronize");
        t.messages.assert_absent("Cheri Berry");
        t.messages.assert_contains("Lum Berry");
        held(&b, side.other(), item)?;
    } else {
        held(&b, side.other(), NO_ITEM)?;
        let mut order = vec![
            "Abra is paralyzed",
            "Abra's Synchronize",
            "Machop is paralyzed",
        ];
        if item == CHERI_BERRY {
            order.push("Cheri Berry");
        }
        order.push("Lum Berry");
        t.messages.assert_order(&order);
    }
    Ok(())
}

both_sides!(
    synchronize_returns_paralysis_before_the_lum_message,
    reflect(SYNCHRONIZE, NO_ITEM),
    ignore_player =
        "The status does not return before the Lum Berry activates. See docs/regressions.md."
);

both_sides!(
    the_attacker_uses_cheri_before_the_target_uses_lum,
    reflect(SYNCHRONIZE, CHERI_BERRY),
    ignore_player =
        "The status does not return before the Lum Berry activates. See docs/regressions.md."
);

both_sides!(
    only_lum_activates_without_synchronize,
    reflect(MAGIC_GUARD, CHERI_BERRY)
);
