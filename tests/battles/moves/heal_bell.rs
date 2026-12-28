use pc_test_suite::prelude::*;

#[test]
fn cures_benched_members() -> Result<()> {
    let team = [
        mon(EEVEE, [HEAL_BELL]),
        mon(SQUIRTLE, [SURF]).status(Status::Burn),
    ];
    let mut b = Battle::new(team, mon(MAGIKARP, [SPLASH]))?;
    b.turn(HEAL_BELL, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn the_bench_keeps_its_burn_without_heal_bell() -> Result<()> {
    let team = [
        mon(EEVEE, [SPLASH]),
        mon(SQUIRTLE, [SURF]).status(Status::Burn),
    ];
    let mut b = Battle::new(team, mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.status, Status::Burn);
    Ok(())
}
