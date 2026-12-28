use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GYARADOS, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn lowers_attack_on_entry() -> Result<()> {
    let b = battle(ability::INTIMIDATE)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn entry_without_intimidate_preserves_attack() -> Result<()> {
    let b = battle(ability::MOXIE)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn shows_the_ability_name() -> Result<()> {
    let b = battle(ability::INTIMIDATE)?;
    b.messages().assert_has("Gyarados's Intimidate");
    Ok(())
}

#[test]
fn no_announcement_without_the_ability() -> Result<()> {
    let b = battle(ability::MOXIE)?;
    b.messages().assert_absent("Intimidate");
    Ok(())
}
