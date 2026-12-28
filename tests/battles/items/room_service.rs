use pc_test_suite::prelude::*;

fn field(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::ROOM_SERVICE),
        mon(SNORLAX, [action]),
    )?;
    b.turn(SPLASH, action)?;
    Ok(b)
}
#[test]
fn lowers_speed_under_trick_room() -> Result<()> {
    let b = field(TRICK_ROOM)?;
    assert_eq!(b.player().stage(Speed), -1);
    Ok(())
}

#[test]
fn no_speed_drop_under_reflect() -> Result<()> {
    let b = field(REFLECT)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}

#[test]
fn trick_room_consumes_the_item() -> Result<()> {
    let b = field(TRICK_ROOM)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn reflect_does_not_consume_the_item() -> Result<()> {
    let b = field(REFLECT)?;
    assert_eq!(b.player().item, item::ROOM_SERVICE);
    Ok(())
}
