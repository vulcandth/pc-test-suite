mod critical;
mod pokedex;
mod rate;
mod shakes;
mod storage;
use pc_test_suite::prelude::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH])
}

#[test]
fn a_master_ball_catches_a_wild_target() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Caught);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 0);
    assert_eq!(b.party(Player, 2)?.species, MAGIKARP);
    Ok(())
}

#[test]
fn a_bad_first_shake_leaves_the_target_free() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    assert_eq!(b.quantity(item::POKE_BALL)?, 0);
    Ok(())
}

#[test]
fn four_good_shakes_complete_the_capture() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls([0; 4])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Caught);
    assert_eq!(b.quantity(item::POKE_BALL)?, 0);
    Ok(())
}

#[test]
fn a_trainer_can_block_a_ball() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [DRAGON_RAGE]))
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.turn(use_item(item::POKE_BALL), DRAGON_RAGE)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    assert_eq!(b.quantity(item::POKE_BALL)?, 0);
    Ok(())
}
