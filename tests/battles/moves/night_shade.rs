use pc_test_suite::prelude::*;

#[test]
fn uses_opponent_level_when_opponent_attacks() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SPLASH]),
        mon(GASTLY, [NIGHT_SHADE]).level(29),
    )?;
    let t = b.turn(SPLASH, NIGHT_SHADE)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 29);
    Ok(())
}

#[test]
fn normal_type_takes_no_level_damage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(GASTLY, [NIGHT_SHADE]).level(29))?;
    b.turn(SPLASH, NIGHT_SHADE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
