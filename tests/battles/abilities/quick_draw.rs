use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(SLOWBRO, [TACKLE])
            .form(form::GALARIAN)
            .ability(ability::QUICK_DRAW),
        mon(MAGIKARP, [SPLASH]),
    )
}

#[test]
fn slower_attacker_moves_first_on_roll_29() -> Result<()> {
    let mut b = battle()?;
    let t = b.roll_in(100, 29).turn(TACKLE, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn usual_order_on_roll_30() -> Result<()> {
    let mut b = battle()?;
    let t = b.roll_in(100, 30).turn(TACKLE, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}
