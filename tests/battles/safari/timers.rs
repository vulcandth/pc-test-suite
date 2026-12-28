use super::*;

fn apply(b: &mut SafariBattle, action: SafariAction, roll: u8) -> Result<SafariTurn> {
    b.rolls([roll, 255]).turn(action)
}

#[test]
fn bait_starts_the_eating_timer() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Bait, 4)?;
    assert_eq!(t.after.eating, 4);
    Ok(())
}

#[test]
fn a_rock_starts_the_anger_timer() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Rock, 4)?;
    assert_eq!(t.after.anger, 4);
    Ok(())
}

#[test]
fn one_turn_of_bait_expires_before_the_escape_check() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Bait, 0)?;
    assert_eq!(t.after.eating, 0);
    Ok(())
}

#[test]
fn one_turn_of_anger_expires_before_the_escape_check() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Rock, 0)?;
    assert_eq!(t.after.anger, 0);
    Ok(())
}

#[test]
fn bait_keeps_the_lower_rate_after_the_timer_expires() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Bait, 0)?;
    assert_eq!(t.after.base_rate, 22);
    Ok(())
}

#[test]
fn anger_restores_the_original_rate_when_the_timer_expires() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Rock, 0)?;
    assert_eq!(t.after.base_rate, t.before.base_rate);
    Ok(())
}

#[test]
fn bait_cancels_anger() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 4)?;
    let t = apply(&mut b, Bait, 3)?;
    assert_eq!(t.after.anger, 0);
    Ok(())
}

#[test]
fn a_rock_cancels_the_eating_timer() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Bait, 4)?;
    let t = apply(&mut b, Rock, 3)?;
    assert_eq!(t.after.eating, 0);
    Ok(())
}

#[test]
fn two_bait_durations_add() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Bait, 4)?;
    let t = apply(&mut b, Bait, 3)?;
    assert_eq!(t.after.eating, 7);
    Ok(())
}

#[test]
fn two_rock_durations_add() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 4)?;
    let t = apply(&mut b, Rock, 3)?;
    assert_eq!(t.after.anger, 7);
    Ok(())
}

#[test]
fn a_throw_shortens_the_eating_timer() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Bait, 3)?;
    let t = b.shake_rolls([255]).rolls([255]).turn(Ball)?;
    assert_eq!(t.after.eating, 2);
    Ok(())
}

#[test]
fn a_throw_can_end_anger_and_restore_the_rate() -> Result<()> {
    let mut b = safari(30)?;
    let first = apply(&mut b, Rock, 1)?;
    let t = b.shake_rolls([255]).rolls([255]).turn(Ball)?;
    assert_eq!(t.after.base_rate, first.before.base_rate);
    Ok(())
}

#[test]
fn the_final_angry_turn_still_gives_the_bonus_to_the_throw() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 1)?;
    let t = b.shake_rolls([255]).rolls([255]).turn(Ball)?;
    assert_eq!(t.catch_rate, Some(60));
    Ok(())
}

#[test]
fn the_first_throw_after_anger_uses_the_original_rate() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 0)?;
    let t = b.shake_rolls([255]).rolls([255]).turn(Ball)?;
    assert_eq!(t.catch_rate, Some(30));
    Ok(())
}

#[test]
fn a_rock_can_raise_the_base_rate_below_the_limit() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 3)?;
    let t = apply(&mut b, Rock, 3)?;
    assert_eq!(t.after.base_rate, 180);
    Ok(())
}

#[test]
fn the_base_rate_stops_at_255() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 3)?;
    apply(&mut b, Rock, 3)?;
    let t = apply(&mut b, Rock, 3)?;
    assert_eq!(t.after.base_rate, 255);
    Ok(())
}

#[test]
fn an_invalid_duration_roll_requires_another_roll() -> Result<()> {
    let mut b = safari(30)?;
    let t = b.rolls([5, 6, 7, 3, 255]).turn(Bait)?;
    assert_eq!(t.after.eating, 3);
    Ok(())
}

#[test]
fn the_first_valid_roll_sets_the_duration() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Bait, 2)?;
    assert_eq!(t.after.eating, 2);
    Ok(())
}

#[test]
fn bait_displays_the_eating_text() -> Result<()> {
    let mut b = safari(30)?;
    let t = apply(&mut b, Bait, 1)?;
    t.messages.assert_has("Wild Scyther is eating!");
    Ok(())
}

#[test]
fn a_rock_replaces_the_eating_text_with_the_anger_text() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Bait, 4)?;
    let t = apply(&mut b, Rock, 2)?;
    t.messages.assert_has("Wild Scyther is angry!");
    Ok(())
}

#[test]
fn a_rock_prevents_the_eating_text() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Bait, 4)?;
    let t = apply(&mut b, Rock, 2)?;
    t.messages.assert_absent("is eating");
    Ok(())
}

#[test]
fn bait_prevents_the_anger_text() -> Result<()> {
    let mut b = safari(30)?;
    apply(&mut b, Rock, 4)?;
    let t = apply(&mut b, Bait, 2)?;
    t.messages.assert_absent("is angry");
    Ok(())
}
