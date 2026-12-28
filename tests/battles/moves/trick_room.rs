use pc_test_suite::prelude::*;

#[test]
fn reverses_speed_order() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [TRICK_ROOM, SPLASH]), mon(PIKACHU, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn using_trick_room_twice_cancels_it() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TRICK_ROOM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.state().trick_room, 0);
    Ok(())
}

#[test]
fn starts_on_first_use() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TRICK_ROOM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.state().trick_room, 4);
    Ok(())
}
