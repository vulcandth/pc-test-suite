use pc_test_suite::prelude::*;

fn first_turn(held: pc_test_suite::Item, ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SLOWPOKE, [SPLASH]).item(held).ability(ability),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}

#[test]
fn raises_attack_by_two() -> Result<()> {
    let b = first_turn(item::BERSERK_GENE, ability::OBLIVIOUS)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn no_boost_without_the_item() -> Result<()> {
    let b = first_turn(item::NO_ITEM, ability::OBLIVIOUS)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn also_confuses_the_holder() -> Result<()> {
    let b = first_turn(item::BERSERK_GENE, ability::OBLIVIOUS)?;
    assert!(b.player().confused());
    Ok(())
}

#[test]
fn own_tempo_blocks_confusion() -> Result<()> {
    let b = first_turn(item::BERSERK_GENE, ability::OWN_TEMPO)?;
    assert!(!b.player().confused());
    Ok(())
}

#[test]
fn activation_consumes_the_gene() -> Result<()> {
    let b = first_turn(item::BERSERK_GENE, ability::OBLIVIOUS)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
