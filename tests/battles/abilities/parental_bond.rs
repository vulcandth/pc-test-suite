use pc_test_suite::prelude::*;

fn hit(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(KANGASKHAN, [SEISMIC_TOSS]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SEISMIC_TOSS, SPLASH)?;
    Ok(b)
}

#[test]
fn seismic_toss_hits_twice() -> Result<()> {
    let b = hit(ability::PARENTAL_BOND)?;
    assert_eq!(b.opponent().max_hp - b.opponent().hp, 100);
    Ok(())
}

#[test]
fn seismic_toss_hits_once_without_the_ability() -> Result<()> {
    let b = hit(ability::EARLY_BIRD)?;
    assert_eq!(b.opponent().max_hp - b.opponent().hp, 50);
    Ok(())
}
