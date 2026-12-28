use item::{CUSTAP_BERRY, LAGGING_TAIL, NO_ITEM};
use pc_test_suite::prelude::*;

fn switches(side: Side, slow_item: Item, fast_item: Item) -> Result<()> {
    let reserve = mon(MAGIKARP, [SPLASH]);
    let slow = [mon(EEVEE, [SPLASH]).hp(32).item(slow_item), reserve.clone()];
    let fast = [mon(JOLTEON, [SPLASH]).item(fast_item), reserve];
    let mut b = match side {
        Player => Battle::new(slow, fast)?,
        Opponent => Battle::new(fast, slow)?,
    };
    let t = b.turn(switch(2), switch(2))?;
    let faster = if side == Player { Opponent } else { Player };
    assert_eq!(t.after_first.active(faster).slot, 2);
    Ok(())
}

#[test]
fn opponent_switches_first_without_items() -> Result<()> {
    switches(Player, NO_ITEM, NO_ITEM)
}

#[test]
#[ignore = "Move order items change two switches. See docs/regressions.md."]
fn player_custap_cannot_speed_up_a_switch() -> Result<()> {
    switches(Player, CUSTAP_BERRY, NO_ITEM)
}

#[test]
#[ignore = "Move order items change two switches. See docs/regressions.md."]
fn opponent_lagging_tail_cannot_delay_a_switch() -> Result<()> {
    switches(Player, NO_ITEM, LAGGING_TAIL)
}

#[test]
fn player_lagging_tail_keeps_the_slower_switch_second() -> Result<()> {
    switches(Player, LAGGING_TAIL, NO_ITEM)
}

#[test]
fn player_switches_first_without_items() -> Result<()> {
    switches(Opponent, NO_ITEM, NO_ITEM)
}

#[test]
#[ignore = "Move order items change two switches. See docs/regressions.md."]
fn opponent_custap_cannot_speed_up_a_switch() -> Result<()> {
    switches(Opponent, CUSTAP_BERRY, NO_ITEM)
}

#[test]
#[ignore = "Move order items change two switches. See docs/regressions.md."]
fn player_lagging_tail_cannot_delay_a_switch() -> Result<()> {
    switches(Opponent, NO_ITEM, LAGGING_TAIL)
}

#[test]
fn opponent_lagging_tail_keeps_the_slower_switch_second() -> Result<()> {
    switches(Opponent, LAGGING_TAIL, NO_ITEM)
}
