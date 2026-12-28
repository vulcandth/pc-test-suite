use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(KOFFING, [SPLASH]).ability(ability),
        mon(ONIX, [EARTHQUAKE]),
    )
}

#[test]
fn avoids_earthquake() -> Result<()> {
    let mut b = battle(ability::LEVITATE)?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_koffing_without_levitate() -> Result<()> {
    let mut b = battle(ability::STENCH)?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
