use pc_test_suite::prelude::*;

fn levitate(held: pc_test_suite::Item) -> Result<Battle> {
    let mut b = Battle::new(
        mon(KOFFING, [SPLASH]).ability(ability::LEVITATE).item(held),
        mon(ONIX, [EARTHQUAKE]),
    )?;
    b.turn(SPLASH, EARTHQUAKE)?;
    Ok(b)
}
#[test]
fn halves_speed() -> Result<()> {
    let b = levitate(item::IRON_BALL)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed / 2);
    Ok(())
}

#[test]
fn speed_is_unchanged_without_the_ball() -> Result<()> {
    let b = levitate(item::NO_ITEM)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}

#[test]
fn earthquake_hits_a_levitating_holder() -> Result<()> {
    let b = levitate(item::IRON_BALL)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn levitate_blocks_earthquake_without_the_ball() -> Result<()> {
    let b = levitate(item::NO_ITEM)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn the_holder_moves_after_eevee() -> Result<()> {
    crate::support::items::training_order(item::IRON_BALL, Opponent)
}
