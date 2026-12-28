use pc_test_suite::prelude::*;

#[test]
fn equalizes_current_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [PAIN_SPLIT]).hp(40),
        mon(SQUIRTLE, [SPLASH]).hp(100),
    )?;
    b.turn(PAIN_SPLIT, SPLASH)?;
    assert_eq!((b.player().hp, b.opponent().hp), (70, 70));
    Ok(())
}

#[test]
fn equal_hp_stays_equal() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [PAIN_SPLIT]).hp(70),
        mon(SQUIRTLE, [SPLASH]).hp(70),
    )?;
    b.turn(PAIN_SPLIT, SPLASH)?;
    assert_eq!((b.player().hp, b.opponent().hp), (70, 70));
    Ok(())
}

#[test]
#[ignore = "Pain Split changes both HP values through protection in the reference game"]
fn protect_prevents_the_hp_transfer() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [PAIN_SPLIT]).hp(40),
        mon(SQUIRTLE, [PROTECT]).hp(100),
    )?;
    b.turn(PAIN_SPLIT, PROTECT)?;
    assert_eq!((b.player().hp, b.opponent().hp), (40, 100));
    Ok(())
}

#[test]
#[ignore = "Pain Split changes both HP values through protection in the reference game"]
fn protect_prevents_the_transfer_to_the_opponent() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [PROTECT]).hp(100),
        mon(GASTLY, [PAIN_SPLIT]).hp(40),
    )?;
    b.turn(PROTECT, PAIN_SPLIT)?;
    assert_eq!((b.player().hp, b.opponent().hp), (100, 40));
    Ok(())
}

#[test]
fn the_opponent_can_share_hp_without_protect() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SPLASH]).hp(100),
        mon(GASTLY, [PAIN_SPLIT]).hp(40),
    )?;
    b.turn(SPLASH, PAIN_SPLIT)?;
    assert_eq!((b.player().hp, b.opponent().hp), (70, 70));
    Ok(())
}

#[test]
#[ignore = "Pain Split changes both HP values through protection in the reference game"]
fn a_substitute_prevents_the_hp_transfer() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [SPLASH, PAIN_SPLIT]).hp(40),
        mon(SQUIRTLE, [SUBSTITUTE, SPLASH]),
    )?;
    b.turn(SPLASH, SUBSTITUTE)?;
    assert!(b.opponent().behind_substitute());
    let hp = b.opponent().hp;
    b.turn(PAIN_SPLIT, SPLASH)?;
    assert_eq!((b.player().hp, b.opponent().hp), (40, hp));
    Ok(())
}

#[test]
fn an_underground_target_keeps_its_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [PAIN_SPLIT]).hp(40),
        mon(GASTLY, [DIG]).hp(100),
    )?;
    let turn = b.turn(PAIN_SPLIT, DIG)?;
    assert!(turn.after_first.opponent.underground());
    assert_eq!((b.player().hp, b.opponent().hp), (40, 100));
    Ok(())
}

#[test]
fn odd_total_rounds_down_for_both_sides() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [PAIN_SPLIT]).hp(41),
        mon(SQUIRTLE, [SPLASH]).hp(100),
    )?;
    b.turn(PAIN_SPLIT, SPLASH)?;
    assert_eq!((b.player().hp, b.opponent().hp), (70, 70));
    Ok(())
}
