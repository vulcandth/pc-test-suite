use pc_test_suite::prelude::*;

fn response(attack: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [MIRROR_COAT]), mon(EEVEE, [attack]))?;
    if attack != SPLASH {
        b.roll_in(24, 23);
    }
    b.turn(MIRROR_COAT, attack)?;
    Ok(b)
}

#[test]
fn returns_twice_the_special_damage() -> Result<()> {
    let b = response(WATER_GUN)?;
    let incoming = b.player().max_hp - b.player().hp;
    assert!(incoming > 0);
    assert_eq!(b.opponent().max_hp - b.opponent().hp, 2 * incoming);
    Ok(())
}

#[test]
fn does_not_return_physical_damage() -> Result<()> {
    let b = response(TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn no_damage_without_an_attack() -> Result<()> {
    let b = response(SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
