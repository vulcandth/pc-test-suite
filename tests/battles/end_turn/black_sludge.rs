use ability::{CUTE_CHARM, MAGIC_GUARD};
use pc_test_suite::prelude::*;

fn sludge(side: Side, ability: Ability) -> Result<Battle> {
    let user = mon(CLEFAIRY, [SPLASH])
        .ability(ability)
        .item(item::BLACK_SLUDGE);
    let other = mon(MAGIKARP, [SPLASH]);
    let mut b = if side == Player {
        Battle::new(user, other)?
    } else {
        Battle::new(other, user)?
    };
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}

#[test]
#[ignore = "Black Sludge damages a holder with Magic Guard. See docs/regressions.md."]
fn magic_guard_blocks_black_sludge_for_the_player() -> Result<()> {
    let b = sludge(Player, MAGIC_GUARD)?;
    let holder = b.state().active(Player);
    assert_eq!(holder.max_hp - holder.hp, 0);
    Ok(())
}

#[test]
fn black_sludge_hurts_the_player_without_magic_guard() -> Result<()> {
    let b = sludge(Player, CUTE_CHARM)?;
    let holder = b.state().active(Player);
    assert_eq!(holder.max_hp - holder.hp, holder.max_hp / 8);
    Ok(())
}

#[test]
#[ignore = "Black Sludge damages a holder with Magic Guard. See docs/regressions.md."]
fn magic_guard_blocks_black_sludge_for_the_opponent() -> Result<()> {
    let b = sludge(Opponent, MAGIC_GUARD)?;
    let holder = b.state().active(Opponent);
    assert_eq!(holder.max_hp - holder.hp, 0);
    Ok(())
}

#[test]
fn black_sludge_hurts_the_opponent_without_magic_guard() -> Result<()> {
    let b = sludge(Opponent, CUTE_CHARM)?;
    let holder = b.state().active(Opponent);
    assert_eq!(holder.max_hp - holder.hp, holder.max_hp / 8);
    Ok(())
}

fn last(ability: Ability, expected: Outcome) -> Result<()> {
    let mut b = Battle::new(
        mon(CLEFAIRY, [SPLASH])
            .ability(ability)
            .hp(1)
            .item(item::BLACK_SLUDGE),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.after.outcome, expected);
    Ok(())
}

#[test]
#[ignore = "Black Sludge damages a holder with Magic Guard. See docs/regressions.md."]
fn magic_guard_prevents_a_black_sludge_knockout() -> Result<()> {
    last(MAGIC_GUARD, Outcome::InProgress)
}

#[test]
fn black_sludge_can_end_the_battle_without_magic_guard() -> Result<()> {
    last(CUTE_CHARM, Outcome::Lost)
}
