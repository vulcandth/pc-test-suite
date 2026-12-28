use pc_test_suite::prelude::*;

#[test]
fn heals_after_both_actions() -> Result<()> {
    let target = mon(SNORLAX, [SPLASH]).item(item::LEFTOVERS);
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), target)?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(
        t.after.opponent.hp - t.before_residual.opponent.hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn heals_one_sixteenth() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(50).item(item::LEFTOVERS),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn stops_at_max_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::LEFTOVERS),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn injured_holder_stays_hurt_without_leftovers() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]).hp(50), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50);
    Ok(())
}
