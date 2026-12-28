use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(VAPOREON, [SPLASH]).ability(ability).hp(40),
        mon(SQUIRTLE, [WATER_GUN]),
    )
}

#[test]
fn heals_from_water() -> Result<()> {
    let mut b = battle(ability::WATER_ABSORB)?;
    b.turn(SPLASH, WATER_GUN)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn water_gun_damages_vaporeon_without_water_absorb() -> Result<()> {
    let mut b = battle(ability::HYDRATION)?;
    b.turn(SPLASH, WATER_GUN)?;
    assert!(b.player().hp < 40);
    Ok(())
}

#[test]
fn shows_the_name_of_the_target() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [WATER_GUN]),
        mon(VAPOREON, [SPLASH])
            .ability(ability::WATER_ABSORB)
            .hp(70),
    )?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_has("Vaporeon's Water Absorb");
    Ok(())
}

#[test]
fn no_announcement_when_the_target_takes_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [WATER_GUN]),
        mon(VAPOREON, [SPLASH]).ability(ability::HYDRATION).hp(70),
    )?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_absent("Water Absorb");
    Ok(())
}
