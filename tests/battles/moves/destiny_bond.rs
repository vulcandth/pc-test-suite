use pc_test_suite::prelude::*;

fn knockout(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        [mon(JOLTEON, [action]).hp(1), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [TACKLE]),
    )?;
    b.turn(action, TACKLE)?;
    Ok(b)
}

#[test]
fn direct_knockout_also_faints_the_attacker() -> Result<()> {
    let b = knockout(DESTINY_BOND)?;
    assert_eq!(b.opponent().hp, 0);
    Ok(())
}

#[test]
fn ordinary_knockout_spares_the_attacker() -> Result<()> {
    let b = knockout(SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
