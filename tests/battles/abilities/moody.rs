use pc_test_suite::prelude::*;

fn check(ability: Ability, stage: i8, expected: usize) -> Result<()> {
    let mut b = Battle::new(
        mon(OCTILLERY, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    let count = [
        Attack, Defense, Speed, SpAttack, SpDefense, Accuracy, Evasion,
    ]
    .into_iter()
    .filter(|&s| b.player().stage(s) == stage)
    .count();
    assert_eq!(count, expected);
    Ok(())
}

#[test]
fn raises_one_stat_by_two() -> Result<()> {
    check(ability::MOODY, 2, 1)
}

#[test]
fn no_stat_rises_without_moody() -> Result<()> {
    check(ability::SUCTION_CUPS, 2, 0)
}

#[test]
fn lowers_one_stat_by_one() -> Result<()> {
    check(ability::MOODY, -1, 1)
}

#[test]
fn no_stat_falls_without_moody() -> Result<()> {
    check(ability::SUCTION_CUPS, -1, 0)
}
