use super::*;
use Outcome::{Fled, InProgress};

// The target has 38 Speed. The limits are 76, 19, and 152.
fn escape(action: SafariAction, duration: u8, roll: u8, expected: Outcome) -> Result<()> {
    let mut b = safari(30)?;
    assert_eq!(b.state().opponent.speed, 38);
    if action == Ball {
        b.shake_rolls([255]);
    } else {
        b.rolls([duration]);
    }
    let t = b.rolls([roll]).turn(action)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn the_target_flees_below_twice_its_speed() -> Result<()> {
    escape(Ball, 0, 75, Fled)
}

#[test]
fn the_target_stays_at_twice_its_speed() -> Result<()> {
    escape(Ball, 0, 76, InProgress)
}

#[test]
fn a_target_with_bait_flees_below_half_speed() -> Result<()> {
    escape(Bait, 1, 18, Fled)
}

#[test]
fn a_target_with_bait_stays_at_half_speed() -> Result<()> {
    escape(Bait, 1, 19, InProgress)
}

#[test]
fn an_angry_target_flees_below_four_times_its_speed() -> Result<()> {
    escape(Rock, 1, 151, Fled)
}

#[test]
fn an_angry_target_stays_at_four_times_its_speed() -> Result<()> {
    escape(Rock, 1, 152, InProgress)
}

#[test]
fn the_target_flees_at_19_if_the_bait_expires() -> Result<()> {
    escape(Bait, 0, 19, Fled)
}

#[test]
fn the_target_stays_at_76_if_anger_expires() -> Result<()> {
    escape(Rock, 0, 76, InProgress)
}

#[test]
fn the_target_flees_at_76_if_anger_continues() -> Result<()> {
    escape(Rock, 1, 76, Fled)
}

fn fast(evs: u8) -> Result<SafariBattle> {
    Battle::builder(lead(), target().level(51).evs([0, 0, 0, evs, 0, 0])).safari(30)
}

#[test]
fn bait_can_keep_a_target_with_127_speed() -> Result<()> {
    let mut b = fast(0)?;
    assert_eq!(b.state().opponent.speed, 127);
    let t = b.rolls([4, 255]).turn(Bait)?;
    assert_eq!(t.after.outcome, InProgress);
    Ok(())
}

#[test]
fn a_target_with_128_speed_flees_even_with_bait() -> Result<()> {
    let mut b = fast(4)?;
    assert_eq!(b.state().opponent.speed, 128);
    let t = b.rolls([4]).turn(Bait)?;
    assert_eq!(t.after.outcome, Fled);
    Ok(())
}

#[test]
fn an_angry_target_at_the_limit_flees_on_254() -> Result<()> {
    let mut b = fast(0)?;
    let t = b.rolls([4, 254]).turn(Rock)?;
    assert_eq!(t.after.outcome, Fled);
    Ok(())
}

#[test]
fn an_angry_target_at_the_limit_stays_on_255() -> Result<()> {
    let mut b = fast(0)?;
    let t = b.rolls([4, 255]).turn(Rock)?;
    assert_eq!(t.after.outcome, InProgress);
    Ok(())
}
