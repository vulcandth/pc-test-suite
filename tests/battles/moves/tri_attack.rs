use pc_test_suite::prelude::*;

fn attack(target: pc_test_suite::Species, roll: u8, condition: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [TRI_ATTACK]).ability(ability::NO_GUARD),
        mon(target, [SPLASH]),
    )?;
    b.roll_in(100, roll)
        .roll_in(3, condition)
        .turn(TRI_ATTACK, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

#[test]
fn can_paralyze() -> Result<()> {
    let b = attack(MEW, 19, 0)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn electric_types_resist_paralysis() -> Result<()> {
    let b = attack(JOLTEON, 19, 0)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn can_freeze() -> Result<()> {
    let b = attack(MEW, 19, 1)?;
    assert_eq!(b.opponent().status, Status::Freeze);
    Ok(())
}

#[test]
fn ice_types_resist_freeze() -> Result<()> {
    let b = attack(GLACEON, 19, 1)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn can_burn() -> Result<()> {
    let b = attack(MEW, 19, 2)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn fire_types_resist_burn() -> Result<()> {
    let b = attack(FLAREON, 19, 2)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn no_status_on_roll_twenty() -> Result<()> {
    let b = attack(MEW, 20, 2)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
