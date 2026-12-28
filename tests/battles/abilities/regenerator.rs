use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(TANGELA, [SPLASH]).ability(ability).hp(20),
            mon(EEVEE, [GROWL]),
        ],
        mon(MAGIKARP, [SPLASH]),
    )
}

#[test]
fn heals_a_third_on_switch() -> Result<()> {
    let mut b = battle(ability::REGENERATOR)?;
    let max = b.player().max_hp;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.hp, 20 + max / 3);
    Ok(())
}

#[test]
fn switching_preserves_hp_without_regenerator() -> Result<()> {
    let mut b = battle(ability::CHLOROPHYLL)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.hp, 20);
    Ok(())
}
