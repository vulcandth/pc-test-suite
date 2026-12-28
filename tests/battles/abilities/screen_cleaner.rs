use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [REFLECT]),
            mon(MR__MIME, [SPLASH])
                .form(form::GALARIAN)
                .ability(ability),
        ],
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn entry_removes_reflect() -> Result<()> {
    let mut b = battle(ability::SCREEN_CLEANER)?;
    b.turn(REFLECT, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().reflect, 0);
    Ok(())
}

#[test]
fn reflect_stays_without_screen_cleaner() -> Result<()> {
    let mut b = battle(ability::VITAL_SPIRIT)?;
    b.turn(REFLECT, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().reflect, 3);
    Ok(())
}
