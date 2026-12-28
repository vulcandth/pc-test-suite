use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(CLEFAIRY, [SPLASH])
            .ability(ability)
            .status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )
}

#[test]
fn blocks_poison_damage() -> Result<()> {
    let mut b = battle(ability::MAGIC_GUARD)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn poison_hurts_clefairy_without_magic_guard() -> Result<()> {
    let mut b = battle(ability::CUTE_CHARM)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}
