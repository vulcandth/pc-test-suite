use item::{CUSTAP_BERRY, NO_ITEM};
use pc_test_suite::prelude::*;

fn berry(hp: u16) -> Mon {
    mon(EEVEE, [SPLASH, QUICK_ATTACK]).item(CUSTAP_BERRY).hp(hp)
}

fn foe() -> Mon {
    mon(JOLTEON, [SPLASH, QUICK_ATTACK]).level(30)
}
fn reserve() -> Mon {
    mon(MAGIKARP, [SPLASH])
}
fn snake(ability: Ability) -> Mon {
    mon(EKANS, [SPLASH]).ability(ability)
}

fn check(hp: u16, ours: Move, theirs: Move, first: Side, held: Item) -> Result<()> {
    let mut b = Battle::new(berry(hp), foe())?;
    let t = b.turn(ours, theirs)?;
    assert_eq!(t.first, first);
    assert_eq!(t.after.player.item, held);
    Ok(())
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn eats_before_a_higher_priority_attack() -> Result<()> {
    check(32, SPLASH, QUICK_ATTACK, Opponent, NO_ITEM)
}

#[test]
fn keeps_above_the_limit_against_a_higher_priority_attack() -> Result<()> {
    check(33, SPLASH, QUICK_ATTACK, Opponent, CUSTAP_BERRY)
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn eats_before_a_lower_priority_move() -> Result<()> {
    check(32, QUICK_ATTACK, SPLASH, Player, NO_ITEM)
}

#[test]
fn keeps_above_the_limit_against_a_lower_priority_move() -> Result<()> {
    check(33, QUICK_ATTACK, SPLASH, Player, CUSTAP_BERRY)
}

#[test]
fn eats_before_an_equal_priority_attack() -> Result<()> {
    check(32, QUICK_ATTACK, QUICK_ATTACK, Player, NO_ITEM)
}

#[test]
fn keeps_above_the_limit_against_an_equal_priority_attack() -> Result<()> {
    check(33, QUICK_ATTACK, QUICK_ATTACK, Opponent, CUSTAP_BERRY)
}

fn change(first: Mon, second: Mon, expected: Item) -> Result<()> {
    let mut b = Battle::new(berry(32), [first, second])?;
    let t = b.turn(SPLASH, switch(2))?;
    assert_eq!(t.first, Opponent);
    assert_eq!(t.after.player.item, expected);
    Ok(())
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn eats_when_the_other_team_switches() -> Result<()> {
    change(foe(), reserve(), NO_ITEM)
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn eats_before_an_opponent_with_unnerve_enters() -> Result<()> {
    change(foe(), snake(ability::UNNERVE), NO_ITEM)
}

#[test]
fn unnerve_prevents_use_even_when_its_user_leaves() -> Result<()> {
    change(snake(ability::UNNERVE), foe(), CUSTAP_BERRY)
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn shed_skin_permits_use_when_its_user_leaves() -> Result<()> {
    change(snake(ability::SHED_SKIN), foe(), NO_ITEM)
}

#[test]
fn the_holder_keeps_the_berry_on_a_switch() -> Result<()> {
    let mut b = Battle::new([berry(32), reserve()], foe())?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.item, CUSTAP_BERRY);
    Ok(())
}

#[test]
#[ignore = "Move order items change two switches. See docs/regressions.md."]
fn the_holder_keeps_the_berry_when_both_teams_switch() -> Result<()> {
    let mut b = Battle::new([berry(32), reserve()], [foe(), reserve()])?;
    b.turn(switch(2), switch(2))?;
    assert_eq!(b.party(Player, 1)?.item, CUSTAP_BERRY);
    Ok(())
}

#[test]
#[ignore = "Custap Berry stays in the item slot for unequal priorities. See docs/regressions.md."]
fn the_opponent_eats_before_a_player_switch() -> Result<()> {
    let mut b = Battle::new([foe(), reserve()], berry(32))?;
    let t = b.turn(switch(2), SPLASH)?;
    assert_eq!(t.after.opponent.item, NO_ITEM);
    Ok(())
}

#[test]
fn the_opponent_keeps_the_berry_above_the_limit() -> Result<()> {
    let mut b = Battle::new([foe(), reserve()], berry(33))?;
    let t = b.turn(switch(2), SPLASH)?;
    assert_eq!(t.after.opponent.item, CUSTAP_BERRY);
    Ok(())
}
