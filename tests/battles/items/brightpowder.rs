use pc_test_suite::prelude::*;

fn hit(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [TACKLE]).ability(ability::STATIC),
        mon(EEVEE, [SPLASH]).item(item::BRIGHTPOWDER),
    )?;
    b.roll_in(100, roll).turn(TACKLE, SPLASH)?;
    Ok(b)
}

#[test]
fn tackle_hits_on_roll_eighty_nine() -> Result<()> {
    let b = hit(89)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_misses_on_roll_ninety() -> Result<()> {
    let b = hit(90)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
