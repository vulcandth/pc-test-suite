use pc_test_suite::prelude::*;

fn start() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [ROLLOUT, SPLASH, DEFENSE_CURL]).level(27),
        mon(SNORLAX, [SPLASH]),
    )
}

fn hit(b: &mut Battle, action: impl Into<Action>) -> Result<u16> {
    let t = b
        .roll_in(100, 89)
        .roll_in(24, 23)
        .roll_in(16, 15)
        .turn(action, SPLASH)?;
    let damage = t.before.opponent.hp - t.after.opponent.hp;
    assert!(damage > 0);
    Ok(damage)
}

#[test]
fn the_second_hit_doubles_damage() -> Result<()> {
    let mut b = start()?;
    let first = hit(&mut b, ROLLOUT)?;
    assert_eq!(hit(&mut b, Continue)?, 2 * first);
    Ok(())
}

#[test]
fn a_hit_locks_the_next_move() -> Result<()> {
    let mut b = start()?;
    hit(&mut b, ROLLOUT)?;
    b.check_action(Player, Continue)?;
    Ok(())
}

#[test]
fn a_first_miss_leaves_other_moves_available() -> Result<()> {
    let mut b = start()?;
    b.roll_in(100, 90).turn(ROLLOUT, SPLASH)?;
    b.check_action(Player, SPLASH)?;
    Ok(())
}

#[test]
fn a_later_miss_ends_the_lock() -> Result<()> {
    let mut b = start()?;
    hit(&mut b, ROLLOUT)?;
    b.roll_in(100, 90).turn(Continue, SPLASH)?;
    b.check_action(Player, SPLASH)?;
    Ok(())
}

#[test]
fn five_hits_end_the_lock() -> Result<()> {
    let mut b = start()?;
    hit(&mut b, ROLLOUT)?;
    for _ in 1..5 {
        hit(&mut b, Continue)?;
    }
    b.check_action(Player, SPLASH)?;
    Ok(())
}

#[test]
fn defense_curl_doubles_the_first_hit() -> Result<()> {
    let mut normal = start()?;
    normal.turn(SPLASH, SPLASH)?;
    let mut curled = start()?;
    curled.turn(DEFENSE_CURL, SPLASH)?;
    assert_eq!(hit(&mut curled, ROLLOUT)?, 2 * hit(&mut normal, ROLLOUT)?);
    Ok(())
}
