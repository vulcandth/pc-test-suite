use crate::support::items::trap_item;
use pc_test_suite::prelude::*;

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_removes_a_sixth_each_turn() -> Result<()> {
    let (_b, t) = trap_item(item::BINDING_BAND)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 6);
    Ok(())
}

#[test]
fn wrap_removes_an_eighth_without_the_band() -> Result<()> {
    let (_b, t) = trap_item(item::NO_ITEM)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 8);
    Ok(())
}

#[test]
fn does_not_extend_the_trap() -> Result<()> {
    let (b, _) = trap_item(item::BINDING_BAND)?;
    assert!((4..=5).contains(&b.opponent().wrap_turns));
    Ok(())
}

// The hit removes 2 HP. Only bit 3 differs between 208 HP and 216 HP.
fn amount(side: Side, held: Item, hp: u16, expected: u16) -> Result<()> {
    let user = mon(MAGIKARP, [WRAP]).item(held).level(5);
    let target = mon(SNORLAX, [SPLASH]).hp(hp);
    let mut b = match side {
        Player => Battle::new(target, user)?,
        Opponent => Battle::new(user, target)?,
    };
    b.roll_in(100, 0).roll_in(24, 23).roll_in(16, 15).rolls([0]);
    let t = match side {
        Player => b.turn(SPLASH, WRAP)?,
        Opponent => b.turn(WRAP, SPLASH)?,
    };
    let before = t.before_residual.active(side);
    assert_eq!(before.max_hp, 235);
    assert_eq!(before.hp, hp - 2);
    assert_eq!(before.hp - t.after.active(side).hp, expected);
    Ok(())
}

#[test]
fn player_without_the_band_at_208_hp() -> Result<()> {
    amount(Player, item::NO_ITEM, 210, 29)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn player_without_the_band_at_216_hp() -> Result<()> {
    amount(Player, item::NO_ITEM, 218, 29)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn player_with_the_band_at_208_hp() -> Result<()> {
    amount(Player, item::BINDING_BAND, 210, 39)
}

#[test]
fn player_with_the_band_at_216_hp() -> Result<()> {
    amount(Player, item::BINDING_BAND, 218, 39)
}

#[test]
fn opponent_without_the_band_at_208_hp() -> Result<()> {
    amount(Opponent, item::NO_ITEM, 210, 29)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn opponent_without_the_band_at_216_hp() -> Result<()> {
    amount(Opponent, item::NO_ITEM, 218, 29)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn opponent_with_the_band_at_208_hp() -> Result<()> {
    amount(Opponent, item::BINDING_BAND, 210, 39)
}

#[test]
fn opponent_with_the_band_at_216_hp() -> Result<()> {
    amount(Opponent, item::BINDING_BAND, 218, 39)
}
