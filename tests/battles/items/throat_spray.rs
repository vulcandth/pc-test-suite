use pc_test_suite::prelude::*;

fn use_move(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [action]).item(item::THROAT_SPRAY),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(action, SPLASH)?;
    Ok(b)
}
#[test]
fn a_sound_attack_raises_special_attack() -> Result<()> {
    let b = use_move(HYPER_VOICE)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn a_sound_status_move_also_works() -> Result<()> {
    let b = use_move(GROWL)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn tackle_does_not_raise_special_attack() -> Result<()> {
    let b = use_move(TACKLE)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn a_sound_move_consumes_the_spray() -> Result<()> {
    let b = use_move(HYPER_VOICE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn a_silent_move_preserves_the_spray() -> Result<()> {
    let b = use_move(TACKLE)?;
    assert_eq!(b.player().item, item::THROAT_SPRAY);
    Ok(())
}
