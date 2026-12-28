use pc_test_suite::prelude::*;

#[test]
fn switches_to_the_selected_member() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(ABRA, [TELEPORT]),
            mon(SQUIRTLE, [SPLASH]),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.send_in(Player, 3).turn(TELEPORT, SPLASH)?;
    assert_eq!(b.player().slot, 3);
    Ok(())
}

#[test]
fn cannot_switch_without_a_reserve() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TELEPORT]), mon(SNORLAX, [SPLASH]))?;
    b.turn(TELEPORT, SPLASH)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn acts_after_a_slower_attack() -> Result<()> {
    let mut b = Battle::new(
        [mon(ABRA, [TELEPORT]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [TACKLE]),
    )?;
    assert_eq!(b.turn(TELEPORT, TACKLE)?.first, Opponent);
    Ok(())
}

#[test]
fn ordinary_move_obeys_speed() -> Result<()> {
    let mut b = Battle::new(
        [mon(ABRA, [SPLASH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [TACKLE]),
    )?;
    assert_eq!(b.turn(SPLASH, TACKLE)?.first, Player);
    Ok(())
}
