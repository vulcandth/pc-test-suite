use pc_test_suite::prelude::*;

#[test]
fn hides_underground_on_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    assert!(b.player().underground());
    Ok(())
}

#[test]
fn strikes_on_second_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    let t = b.turn(Continue, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn does_not_spend_pp_twice() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    let pp = b.player().pp(DIG);
    b.turn(Continue, SPLASH)?;
    assert_eq!(b.player().pp(DIG), pp);
    Ok(())
}

#[test]
fn no_damage_on_the_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_misses_an_underground_target() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [TACKLE]))?;
    b.turn(DIG, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_an_underground_target() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [EARTHQUAKE]))?;
    b.turn(DIG, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
