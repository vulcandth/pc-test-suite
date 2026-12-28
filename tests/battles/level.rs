mod effort;
mod experience;
mod moves;

use pc_test_suite::prelude::*;

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}

fn trainer(team: impl Into<pc_test_suite::Team>) -> Result<Battle> {
    Battle::builder(team, [target(), mon(MAGIKARP, [SPLASH])])
        .evolution(Evolution::AfterBattle)
        .start()
}

fn squirtle(level: u8) -> Mon {
    mon(SQUIRTLE, [QUICK_ATTACK]).level(level).xp_to_next(1)
}

fn level_up(player: Mon) -> Result<Battle> {
    let mut b = trainer(player)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    Ok(b)
}

#[test]
fn the_last_point_raises_the_active_level() -> Result<()> {
    let b = level_up(squirtle(6))?;
    assert_eq!(b.player().level, 7);
    Ok(())
}

#[test]
fn one_point_short_leaves_the_level_unchanged() -> Result<()> {
    let b = level_up(squirtle(6).xp_to_next(22))?;
    assert_eq!(b.player().level, 6);
    Ok(())
}

#[test]
fn the_level_changes_in_the_party() -> Result<()> {
    let b = level_up(squirtle(6))?;
    assert_eq!(b.party(Player, 1)?.level, 7);
    Ok(())
}

#[test]
fn no_change_in_the_party_one_point_short() -> Result<()> {
    let b = level_up(squirtle(6).xp_to_next(22))?;
    assert_eq!(b.party(Player, 1)?.level, 6);
    Ok(())
}

#[test]
fn a_level_adds_maximum_hp() -> Result<()> {
    let mut b = trainer(squirtle(6))?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert!(t.after.player.max_hp > t.before.player.max_hp);
    Ok(())
}

#[test]
fn no_level_keeps_maximum_hp() -> Result<()> {
    let mut b = trainer(squirtle(6).xp_to_next(22))?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.after.player.max_hp, t.before.player.max_hp);
    Ok(())
}

#[test]
fn a_level_keeps_the_same_hp_deficit() -> Result<()> {
    let mut b = trainer(squirtle(6).hp(5))?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        t.after.player.max_hp - t.after.player.hp,
        t.before.player.max_hp - 5
    );
    Ok(())
}

#[test]
fn a_level_does_not_refill_the_attacking_move() -> Result<()> {
    let b = level_up(squirtle(6).pp(QUICK_ATTACK, 2))?;
    assert_eq!(b.player().pp(QUICK_ATTACK), 1);
    Ok(())
}

#[test]
fn level_up_raises_friendship() -> Result<()> {
    let b = level_up(squirtle(6).happiness(70))?;
    assert!(b.happiness(Player, 1)? > 70);
    Ok(())
}

#[test]
fn no_level_preserves_friendship() -> Result<()> {
    let b = level_up(squirtle(6).happiness(70).xp_to_next(22))?;
    assert_eq!(b.happiness(Player, 1)?, 70);
    Ok(())
}
