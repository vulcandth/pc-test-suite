use pc_test_suite::prelude::*;

fn order(hp: u16, response: Move) -> Result<(Battle, Side)> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(hp).item(item::CUSTAP_BERRY),
        mon(JOLTEON, [response]),
    )?;
    assert!(b.player().speed < b.opponent().speed);
    let t = b.turn(SPLASH, response)?;
    Ok((b, t.first))
}

#[test]
fn acts_first_at_quarter_hp() -> Result<()> {
    let (_b, first) = order(32, SPLASH)?;
    assert_eq!(first, Player);
    Ok(())
}

#[test]
fn acts_second_above_quarter_hp() -> Result<()> {
    let (_b, first) = order(33, SPLASH)?;
    assert_eq!(first, Opponent);
    Ok(())
}

#[test]
fn cannot_overtake_a_priority_move() -> Result<()> {
    let (_b, first) = order(32, QUICK_ATTACK)?;
    assert_eq!(first, Opponent);
    Ok(())
}

#[test]
fn the_priority_change_consumes_the_berry() -> Result<()> {
    let (b, _) = order(32, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let (b, _) = order(33, SPLASH)?;
    assert_eq!(b.player().item, item::CUSTAP_BERRY);
    Ok(())
}
