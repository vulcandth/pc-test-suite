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

fn sleep(turns: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Sleep(turns)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    Ok(b)
}

#[test]
fn sleep_blocks_the_selected_move() -> Result<()> {
    let b = sleep(2)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_user_can_move_on_the_turn_it_wakes_up() -> Result<()> {
    let b = sleep(1)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn sleep_decreases_by_one_turn() -> Result<()> {
    let b = sleep(2)?;
    assert_eq!(b.player().status, Status::Sleep(1));
    Ok(())
}

#[test]
fn the_user_spends_pp_on_the_turn_it_wakes_up() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).status(Status::Sleep(1)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(TACKLE);
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().pp(TACKLE), before - 1);
    Ok(())
}

fn confusion(roll: u8) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, SWORDS_DANCE]),
        mon(SNORLAX, [CONFUSE_RAY, SPLASH]),
    )?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    let t = b.roll_in(3, roll).turn(SWORDS_DANCE, SPLASH)?;
    Ok((b, t))
}

#[test]
fn a_confused_user_can_hit_itself() -> Result<()> {
    let (_b, t) = confusion(0)?;
    assert!(t.after.player.hp < t.before.player.hp);
    Ok(())
}

#[test]
fn other_confusion_rolls_cause_no_damage() -> Result<()> {
    for roll in [1, 2] {
        let (_b, t) = confusion(roll)?;
        assert_eq!(t.after.player.hp, t.before.player.hp);
    }
    Ok(())
}

#[test]
fn a_hit_from_confusion_costs_no_pp() -> Result<()> {
    let (_b, t) = confusion(0)?;
    assert_eq!(
        t.after.player.pp(SWORDS_DANCE),
        t.before.player.pp(SWORDS_DANCE)
    );
    Ok(())
}

#[test]
fn a_successful_move_costs_pp_despite_confusion() -> Result<()> {
    let (_b, t) = confusion(1)?;
    assert_eq!(
        t.after.player.pp(SWORDS_DANCE),
        t.before.player.pp(SWORDS_DANCE) - 1
    );
    Ok(())
}

#[test]
fn a_hit_from_confusion_prevents_the_selected_move() -> Result<()> {
    let (b, _) = confusion(0)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_selected_move_can_succeed_despite_confusion() -> Result<()> {
    let (b, _) = confusion(2)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

fn burn(attack: Move, expected: std::cmp::Ordering) -> Result<()> {
    crate::support::Damage::new(mon(MEW, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        Status::Burn,
        Status::Healthy,
        expected,
    )
}

#[test]
fn burn_reduces_physical_damage() -> Result<()> {
    burn(TACKLE, std::cmp::Ordering::Less)
}

#[test]
fn burn_leaves_special_damage_unchanged() -> Result<()> {
    burn(WATER_GUN, std::cmp::Ordering::Equal)
}
