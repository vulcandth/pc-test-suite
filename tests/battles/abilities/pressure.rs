use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(MEWTWO, [SPLASH]).ability(ability), mon(EEVEE, [TACKLE]))
}

#[test]
fn costs_the_attacker_two_pp() -> Result<()> {
    let mut b = battle(ability::PRESSURE)?;
    let pp = b.opponent().pp(TACKLE);
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().pp(TACKLE), pp - 2);
    Ok(())
}

#[test]
fn same_attack_costs_one_pp_without_pressure() -> Result<()> {
    let mut b = battle(ability::INSOMNIA)?;
    let pp = b.opponent().pp(TACKLE);
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().pp(TACKLE), pp - 1);
    Ok(())
}
