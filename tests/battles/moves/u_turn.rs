use pc_test_suite::prelude::*;

#[test]
fn brings_in_the_selected_member() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(SCYTHER, [U_TURN, TACKLE]),
            mon(EEVEE, [SPLASH]),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.send_in(Player, 3).turn(U_TURN, SPLASH)?;
    assert_eq!(b.player().species, MAGIKARP);
    Ok(())
}

#[test]
fn ordinary_damage_keeps_the_same_member() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(SCYTHER, [U_TURN, TACKLE]),
            mon(EEVEE, [SPLASH]),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().species, SCYTHER);
    Ok(())
}

#[test]
fn damages_before_switching() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [U_TURN, TACKLE]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(U_TURN, SPLASH)?;
    assert!(t.after_first.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn protect_prevents_u_turn_from_switching() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [U_TURN, TACKLE]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [PROTECT]),
    )?;
    b.turn(U_TURN, PROTECT)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn the_last_member_can_use_u_turn() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [U_TURN, TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = b.turn(U_TURN, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn a_slower_attack_hits_the_replacement() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [U_TURN, TACKLE]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [TACKLE]),
    )?;
    b.turn(U_TURN, TACKLE)?;
    assert!(b.party(Player, 2)?.hp < b.party(Player, 2)?.max_hp);
    Ok(())
}

#[test]
fn a_slower_attack_spares_the_departed_member() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [U_TURN, TACKLE]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [TACKLE]),
    )?;
    let t = b.turn(U_TURN, TACKLE)?;
    assert_eq!(b.party(Player, 1)?.hp, t.before.player.hp);
    Ok(())
}

#[test]
fn opponent_u_turn_accepts_a_replacement_choice() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH]),
        [
            mon(SCYTHER, [U_TURN, TACKLE]),
            mon(EEVEE, [SPLASH]),
            mon(MAGIKARP, [SPLASH]),
        ],
    )?;
    b.send_in(Opponent, 3).turn(SPLASH, U_TURN)?;
    assert_eq!(b.opponent().slot, 3);
    Ok(())
}
