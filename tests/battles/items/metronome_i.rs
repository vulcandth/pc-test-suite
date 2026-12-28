use pc_test_suite::prelude::*;

fn attack(setup: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [TACKLE, WATER_GUN])
            .item(item::METRONOME_I)
            .ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(24, 23).roll_in(16, 15).turn(setup, SPLASH)?;
    Ok(b)
}

#[test]
fn the_same_move_does_more_damage_on_the_second_hit() -> Result<()> {
    let mut b = attack(TACKLE)?;
    let first = b.opponent().max_hp - b.opponent().hp;
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(TACKLE, SPLASH)?;
    assert!(first > 0);
    assert!(t.before.opponent.hp - t.after.opponent.hp > first);
    Ok(())
}

#[test]
fn a_different_move_does_not_boost_tackle() -> Result<()> {
    let mut b = attack(WATER_GUN)?;
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(TACKLE, SPLASH)?;
    let control = attack(TACKLE)?;
    assert_eq!(
        t.before.opponent.hp - t.after.opponent.hp,
        control.opponent().max_hp - control.opponent().hp
    );
    Ok(())
}
