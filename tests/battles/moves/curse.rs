use pc_test_suite::prelude::*;

fn curse(user: pc_test_suite::Species) -> Result<Battle> {
    let mut b = Battle::new(mon(user, [CURSE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(CURSE, SPLASH)?;
    Ok(b)
}

#[test]
fn raises_attack_for_a_normal_user() -> Result<()> {
    let b = curse(SNORLAX)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn raises_defense_for_a_normal_user() -> Result<()> {
    let b = curse(SNORLAX)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}

#[test]
fn lowers_speed_for_a_normal_user() -> Result<()> {
    let b = curse(SNORLAX)?;
    assert_eq!(b.player().stage(Speed), -1);
    Ok(())
}

#[test]
fn no_attack_boost_for_a_ghost() -> Result<()> {
    let b = curse(GASTLY)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn no_defense_boost_for_a_ghost() -> Result<()> {
    let b = curse(GASTLY)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
fn no_speed_drop_for_a_ghost() -> Result<()> {
    let b = curse(GASTLY)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn a_ghost_pays_half_max_hp() -> Result<()> {
    let b = curse(GASTLY)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 2);
    Ok(())
}

#[test]
fn a_normal_user_pays_no_hp() -> Result<()> {
    let b = curse(SNORLAX)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn a_ghost_takes_a_quarter_from_the_target() -> Result<()> {
    let b = curse(GASTLY)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 4
    );
    Ok(())
}

#[test]
fn a_normal_user_does_not_damage_the_target() -> Result<()> {
    let b = curse(SNORLAX)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
