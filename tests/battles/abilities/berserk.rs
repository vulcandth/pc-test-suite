use pc_test_suite::prelude::*;

fn hit(hp: u16) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MOLTRES, [SPLASH])
            .form(form::GALARIAN)
            .ability(ability::BERSERK)
            .hp(hp),
        mon(EEVEE, [DRAGON_RAGE]),
    )?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

#[test]
fn crossing_half_hp_raises_special_attack() -> Result<()> {
    let b = hit(122)?;
    assert_eq!(b.player().hp, b.player().max_hp / 2);
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn one_hp_above_half_gives_no_boost() -> Result<()> {
    let b = hit(123)?;
    assert_eq!(b.player().hp, b.player().max_hp / 2 + 1);
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn a_hit_below_half_hp_gives_no_boost() -> Result<()> {
    let b = hit(80)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}
