use pc_test_suite::prelude::*;

#[test]
fn zero_in_five_thaws_the_user() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([0]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn one_in_five_leaves_the_user_frozen() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([1]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}

#[test]
fn freeze_stops_pp_use() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let pp = b.player().pp(SPLASH);
    b.rolls([1]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), pp);
    Ok(())
}

#[test]
fn thaw_allows_pp_use_on_the_same_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let pp = b.player().pp(SPLASH);
    b.rolls([0]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), pp - 1);
    Ok(())
}

#[test]
fn frozen_user_has_a_status_message() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([1]).turn(SPLASH, SPLASH)?;
    b.messages().assert_has("Eevee is frozen solid!");
    Ok(())
}

#[test]
fn thawed_user_has_no_frozen_message() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([0]).turn(SPLASH, SPLASH)?;
    b.messages().assert_absent("frozen solid");
    Ok(())
}

#[test]
fn scald_thaws_its_user() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SCALD, WATER_GUN]).status(Status::Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([1]).turn(SCALD, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn water_gun_cannot_thaw_its_user() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SCALD, WATER_GUN]).status(Status::Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([1]).turn(WATER_GUN, SPLASH)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}

#[test]
fn fire_damage_thaws_the_target_before_it_acts() -> Result<()> {
    let mut b = Battle::new(
        mon(PIKACHU, [EMBER, WATER_GUN]),
        mon(SNORLAX, [SPLASH]).status(Status::Freeze),
    )?;
    let turn = b.turn(EMBER, SPLASH)?;
    assert_eq!(turn.after_first.opponent.status, Status::Healthy);
    Ok(())
}

#[test]
fn ordinary_water_damage_does_not_thaw_the_target() -> Result<()> {
    let mut b = Battle::new(
        mon(PIKACHU, [EMBER, WATER_GUN]),
        mon(SNORLAX, [SPLASH]).status(Status::Freeze),
    )?;
    let turn = b.turn(WATER_GUN, SPLASH)?;
    assert_eq!(turn.after_first.opponent.status, Status::Freeze);
    Ok(())
}

#[test]
fn range_roll_rejects_255_then_uses_the_next_byte() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([255, 1]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}

#[test]
fn last_accepted_range_roll_stays_frozen() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Freeze),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([254]).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}
