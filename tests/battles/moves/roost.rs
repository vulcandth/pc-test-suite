use pc_test_suite::prelude::*;

fn ground_hit(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(PIDGEOT, [action, SPLASH]).hp(120),
        mon(SANDSHREW, [EARTHQUAKE]),
    )?;
    let t = b.turn(action, EARTHQUAKE)?;
    assert_eq!(t.first, Player);
    Ok(b)
}

#[test]
fn restores_half_of_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [ROOST]).hp(10), mon(MAGIKARP, [SPLASH]))?;
    b.turn(ROOST, SPLASH)?;
    assert_eq!(b.player().hp, 10 + b.player().max_hp / 2);
    Ok(())
}

#[test]
fn cannot_heal_above_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [ROOST]).hp(140), mon(MAGIKARP, [SPLASH]))?;
    b.turn(ROOST, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn loses_ground_immunity_for_one_turn() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [ROOST]).hp(120), mon(SANDSHREW, [EARTHQUAKE]))?;
    let turn = b.turn(ROOST, EARTHQUAKE)?;
    assert!(b.player().hp < turn.after_first.player.hp);
    Ok(())
}

#[test]
fn flying_type_returns_on_the_next_turn() -> Result<()> {
    let mut b = ground_hit(ROOST)?;
    let t = b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, t.before.player.hp);
    Ok(())
}

#[test]
fn without_roost_the_target_stays_in_the_air() -> Result<()> {
    let b = ground_hit(GROWL)?;
    assert_eq!(b.player().hp, 120);
    Ok(())
}
