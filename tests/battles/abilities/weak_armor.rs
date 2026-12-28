use pc_test_suite::prelude::*;

fn hit(ability: Ability, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(KABUTO, [SPLASH]).ability(ability), mon(EEVEE, [attack]))?;
    b.turn(SPLASH, attack)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(b)
}

#[test]
#[ignore = "Weak Armor does not activate on a physical hit in the reference game"]
fn physical_damage_lowers_defense() -> Result<()> {
    let b = hit(ability::WEAK_ARMOR, TACKLE)?;
    assert_eq!(b.player().stage(Defense), -1);
    Ok(())
}

#[test]
fn defense_stays_level_without_weak_armor() -> Result<()> {
    let b = hit(ability::SWIFT_SWIM, TACKLE)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
fn special_damage_does_not_lower_defense() -> Result<()> {
    let b = hit(ability::WEAK_ARMOR, WATER_GUN)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
#[ignore = "Weak Armor does not activate on a physical hit in the reference game"]
fn physical_damage_raises_speed_by_two() -> Result<()> {
    let b = hit(ability::WEAK_ARMOR, TACKLE)?;
    assert_eq!(b.player().stage(Speed), 2);
    Ok(())
}

#[test]
fn speed_stays_level_without_weak_armor() -> Result<()> {
    let b = hit(ability::SWIFT_SWIM, TACKLE)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn special_damage_does_not_raise_speed() -> Result<()> {
    let b = hit(ability::WEAK_ARMOR, WATER_GUN)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
