use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn ends_a_wild_battle() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MEW, [DRAGON_RAGE]))
        .wild()
        .bag([(item::POKE_DOLL, 1)])
        .start()?;
    b.turn(use_item(item::POKE_DOLL), DRAGON_RAGE)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    assert_eq!(b.quantity(item::POKE_DOLL)?, 0);
    Ok(())
}

#[test]
fn cannot_end_a_trainer_battle() -> Result<()> {
    let b = bag::refused(mon(EEVEE, [SPLASH]), item::POKE_DOLL)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}
