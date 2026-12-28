use pc_test_suite::prelude::*;

#[test]
fn poison_removes_an_eighth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 8
    );
    Ok(())
}

#[test]
fn burn_removes_a_sixteenth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 16
    );
    Ok(())
}

#[test]
fn toxic_applies_bad_poison() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [TOXIC]), mon(EEVEE, [SPLASH]))?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Toxic);
    Ok(())
}

#[test]
fn toxic_second_tick_doubles_the_first() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Toxic),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let first = b.turn(SPLASH, SPLASH)?;
    let second = b.turn(SPLASH, SPLASH)?;
    let initial_loss = first.before.player.hp - first.after.player.hp;
    assert_eq!(
        second.before.player.hp - second.after.player.hp,
        initial_loss * 2
    );
    Ok(())
}

#[test]
fn will_o_wisp_applies_burn() -> Result<()> {
    let user = mon(MACHOP, [WILL_O_WISP]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(EEVEE, [SPLASH]))?;
    b.turn(WILL_O_WISP, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn poison_cannot_replace_burn() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [TOXIC]),
        mon(EEVEE, [SPLASH]).status(Status::Burn),
    )?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn sleeping_user_does_not_spend_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).status(Status::Sleep(3)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(TACKLE);
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().pp(TACKLE), before);
    Ok(())
}

#[test]
fn sleep_counter_expires_on_last_tick() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Sleep(1)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn rest_fully_heals_the_user() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [REST]).hp(10), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REST, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn rest_replaces_poison_with_sleep() -> Result<()> {
    let user = mon(EEVEE, [REST]).hp(10).status(Status::Poison);
    let mut b = Battle::new(user, mon(MAGIKARP, [SPLASH]))?;
    b.turn(REST, SPLASH)?;
    assert_eq!(b.player().status, Status::Sleep(3));
    Ok(())
}

#[test]
fn heal_bell_cures_benched_members() -> Result<()> {
    let team = [
        mon(EEVEE, [HEAL_BELL]),
        mon(SQUIRTLE, [SURF]).status(Status::Burn),
    ];
    let mut b = Battle::new(team, mon(MAGIKARP, [SPLASH]))?;
    b.turn(HEAL_BELL, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.status, Status::Healthy);
    Ok(())
}
