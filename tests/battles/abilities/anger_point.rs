use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [TACKLE]),
        mon(MANKEY, [SPLASH]).ability(ability::ANGER_POINT),
    )
}

#[test]
fn maximum_attack_after_a_critical_hit() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(24, 0).turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 6);
    Ok(())
}

#[test]
fn ordinary_hit_keeps_attack_level() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(24, 1).turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
