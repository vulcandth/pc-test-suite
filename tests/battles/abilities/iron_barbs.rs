use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SANDSLASH, [SPLASH]).form(form::ALOLAN).ability(ability),
        mon(EEVEE, [TACKLE]),
    )
}

#[test]
fn contact_costs_the_attacker_an_eighth() -> Result<()> {
    let mut b = battle(ability::IRON_BARBS)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 8
    );
    Ok(())
}

#[test]
fn contact_is_safe_without_iron_barbs() -> Result<()> {
    let mut b = battle(ability::SLUSH_RUSH)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
