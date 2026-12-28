use super::*;

fn release(b: &mut SafariBattle) -> Result<SafariTurn> {
    b.shake_rolls([255]).rolls([255]).turn(Ball)
}

#[test]
fn a_throw_costs_one_ball() -> Result<()> {
    let mut b = safari(30)?;
    let t = release(&mut b)?;
    assert_eq!(t.after.balls, 29);
    Ok(())
}

#[test]
fn bait_costs_no_balls() -> Result<()> {
    let mut b = safari(30)?;
    let t = b.rolls([1, 255]).turn(Bait)?;
    assert_eq!(t.after.balls, 30);
    Ok(())
}

#[test]
fn a_rock_costs_no_balls() -> Result<()> {
    let mut b = safari(30)?;
    let t = b.rolls([1, 255]).turn(Rock)?;
    assert_eq!(t.after.balls, 30);
    Ok(())
}

#[test]
fn a_throw_displays_the_safari_ball_name() -> Result<()> {
    let mut b = safari(30)?;
    let t = release(&mut b)?;
    t.messages.assert_has("PC used the Safari Ball.");
    Ok(())
}

#[test]
fn bait_has_no_capture_check() -> Result<()> {
    let mut b = safari(30)?;
    let t = b.rolls([1, 255]).turn(Bait)?;
    assert_eq!(t.capture, None);
    Ok(())
}

#[test]
fn a_ball_at_full_hp_uses_twice_the_base_rate_before_the_hp_adjustment() -> Result<()> {
    let mut b = safari(30)?;
    let t = release(&mut b)?;
    assert_eq!(t.catch_rate, Some(30));
    Ok(())
}

#[test]
fn bait_halves_the_odd_base_rate_before_the_ball_bonus() -> Result<()> {
    let mut b = safari(30)?;
    b.rolls([3, 255]).turn(Bait)?;
    let t = release(&mut b)?;
    assert_eq!(t.catch_rate, Some(14));
    Ok(())
}

#[test]
fn a_rock_doubles_the_rate_for_the_next_ball() -> Result<()> {
    let mut b = safari(30)?;
    b.rolls([3, 255]).turn(Rock)?;
    let t = release(&mut b)?;
    assert_eq!(t.catch_rate, Some(60));
    Ok(())
}

#[test]
fn a_failed_final_throw_makes_the_target_flee() -> Result<()> {
    let mut b = safari(1)?;
    let t = b.shake_rolls([255]).turn(Ball)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    b.finish()?;
    Ok(())
}

#[test]
fn a_failed_throw_with_a_spare_ball_allows_an_escape_roll() -> Result<()> {
    let mut b = safari(2)?;
    let t = release(&mut b)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn the_last_ball_can_catch_the_target() -> Result<()> {
    let mut b = safari(1)?;
    let t = b.shake_rolls([0; 4]).turn(Ball)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_miss_on_the_last_ball_displays_the_escape_text() -> Result<()> {
    let mut b = safari(1)?;
    let t = b.shake_rolls([255]).turn(Ball)?;
    t.messages.assert_has("Wild Scyther fled!");
    Ok(())
}

#[test]
fn a_catch_on_the_last_ball_skips_the_escape_text() -> Result<()> {
    let mut b = safari(1)?;
    let t = b.shake_rolls([0; 4]).turn(Ball)?;
    t.messages.assert_absent("fled");
    Ok(())
}

#[test]
fn a_catch_updates_the_pokedex() -> Result<()> {
    let mut b = safari(30)?;
    b.shake_rolls([0; 4]).turn(Ball)?;
    assert!(b.pokedex(SCYTHER)?.caught);
    Ok(())
}

#[test]
fn a_failed_throw_leaves_no_caught_record() -> Result<()> {
    let mut b = safari(30)?;
    release(&mut b)?;
    assert!(!b.pokedex(SCYTHER)?.caught);
    Ok(())
}

#[test]
fn a_free_slot_accepts_the_catch() -> Result<()> {
    let mut b = safari(30)?;
    b.shake_rolls([0; 4]).turn(Ball)?;
    b.finish()?;
    assert_eq!(b.party(Player, 2)?.species, SCYTHER);
    Ok(())
}

#[test]
fn a_free_slot_leaves_the_box_empty() -> Result<()> {
    let mut b = safari(30)?;
    b.shake_rolls([0; 4]).turn(Ball)?;
    b.finish()?;
    assert_eq!(b.boxed(1, 1)?, None);
    Ok(())
}

#[test]
fn a_full_party_sends_the_catch_to_the_box() -> Result<()> {
    let mut b = Battle::builder(vec![lead(); 6], target()).safari(30)?;
    b.shake_rolls([0; 4]).turn(Ball)?;
    b.finish()?;
    assert_eq!(b.boxed(1, 1)?.unwrap().species, SCYTHER);
    Ok(())
}

#[test]
fn a_failed_throw_keeps_the_opponent_pp() -> Result<()> {
    let mut b = safari(30)?;
    let t = release(&mut b)?;
    assert_eq!(
        t.after.opponent.remaining_pp,
        t.before.opponent.remaining_pp
    );
    Ok(())
}
