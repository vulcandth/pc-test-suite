use pc_test_suite::prelude::*;

fn trap(action: Move) -> Result<Battle> {
    let mut b = Battle::new(
        [
            mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(GASTLY, [action]),
    )?;
    b.turn(SPLASH, action)?;
    Ok(b)
}

#[test]
fn blocks_a_switch() -> Result<()> {
    let b = trap(MEAN_LOOK)?;
    let e = b.check_action(Player, switch(2)).unwrap_err();
    assert!(e.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn switch_is_legal_without_the_trap() -> Result<()> {
    let b = trap(SPLASH)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}
