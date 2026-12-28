use crate::support::items::on_hit;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_by_two_after_a_super_effective_hit() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, BRICK_BREAK)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}

#[test]
fn raises_special_attack_by_two_after_a_super_effective_hit() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, BRICK_BREAK)?;
    assert_eq!(b.opponent().stage(SpAttack), 2);
    Ok(())
}

#[test]
fn neutral_damage_does_not_raise_attack() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, TACKLE)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn neutral_damage_does_not_raise_special_attack() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, TACKLE)?;
    assert_eq!(b.opponent().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn a_boost_consumes_the_policy() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, BRICK_BREAK)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_policy_after_a_neutral_hit() -> Result<()> {
    let b = on_hit(item::WEAK_POLICY, TACKLE)?;
    assert_eq!(b.opponent().item, item::WEAK_POLICY);
    Ok(())
}
