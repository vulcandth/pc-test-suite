use pc_test_suite::prelude::*;

fn innards_out() -> Ability {
    Ability::from_name("INNARDS_OUT").expect("This revision must have Innards Out")
}

fn knockout(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SNORLAX, [QUICK_ATTACK]),
        mon(VICTREEBEL, [SPLASH]).ability(ability).hp(10),
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.opponent().hp, 0);
    Ok(b)
}

#[test]
#[ignore = "The reference game stops at Crash when the target faints"]
fn attacker_loses_the_targets_remaining_hp() -> Result<()> {
    let b = knockout(innards_out())?;
    assert_eq!(b.player().max_hp - b.player().hp, 10);
    Ok(())
}

#[test]
fn no_recoil_when_the_target_survives() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [QUICK_ATTACK]),
        mon(VICTREEBEL, [SPLASH]).ability(innards_out()),
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn no_recoil_without_innards_out() -> Result<()> {
    let b = knockout(ability::CHLOROPHYLL)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
