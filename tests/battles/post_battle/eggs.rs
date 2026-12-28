use super::*;
use item::{MAX_REVIVE, POTION, REVIVE};

fn reserve(ability: Ability, as_egg: bool) -> Mon {
    if as_egg {
        egg(TEDDIURSA, [SCRATCH]).ability(ability)
    } else {
        mon(TEDDIURSA, [SCRATCH]).level(1).ability(ability).hp(0)
    }
}

fn checked(ability: Ability, as_egg: bool) -> Result<()> {
    let mut b = victory([lead(), reserve(ability, as_egg)])?;
    if !as_egg {
        if ability == PICKUP {
            b.roll_in(10, 0).pickup_roll(70);
        } else {
            b.roll_in(20, 19);
        }
    }
    b.finish()?;
    let member = b.party(Player, 2)?;
    assert_eq!(member.species, TEDDIURSA);
    assert_eq!(member.level, 1);
    assert_eq!(member.is_egg, as_egg);
    assert_eq!(member.fainted(), !as_egg);
    assert_eq!(member.hp, 0);
    assert_eq!(b.reward_checks().is_empty(), as_egg);
    if !as_egg {
        assert_eq!(b.reward_checks()[0].ability, ability);
    }
    let expected = if !as_egg && ability == PICKUP {
        POTION
    } else {
        NO_ITEM
    };
    assert_eq!(member.item, expected);
    Ok(())
}

fn bench(second: Mon) -> Result<Battle> {
    Battle::builder(
        [lead().hp(1), second, mon(EEVEE, [SPLASH])],
        mon(MEW, [QUICK_ATTACK, SPLASH]),
    )
    .bag([(REVIVE, 1), (MAX_REVIVE, 1)])
    .start()
}

fn revive(item: Item, as_egg: bool) -> Result<()> {
    let mut b = bench(reserve(QUICK_FEET, as_egg))?;
    let choice = use_item(item).on(2);
    if as_egg {
        b.expect_refusal(choice).turn(SPLASH, SPLASH)?;
    } else {
        b.turn(choice, SPLASH)?;
    }
    assert_eq!(b.quantity(item)?, u16::from(as_egg));
    assert_eq!(b.party(Player, 2)?.can_battle(), !as_egg);
    Ok(())
}

fn available(as_egg: bool) -> Mon {
    if as_egg {
        egg(TEDDIURSA, [SCRATCH])
    } else {
        mon(TEDDIURSA, [SCRATCH]).level(1)
    }
}

fn replace(as_egg: bool, expected: u8) -> Result<()> {
    let mut b = bench(available(as_egg))?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().slot, expected);
    Ok(())
}

fn lose(as_egg: bool, expected: Outcome) -> Result<()> {
    let mut b = Battle::new([lead().hp(1), available(as_egg)], mon(MEW, [QUICK_ATTACK]))?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.state().outcome, expected);
    Ok(())
}

#[test]
fn an_egg_cannot_switch_in() -> Result<()> {
    let b = bench(available(true))?;
    let e = b.check_action(Player, switch(2)).unwrap_err();
    assert!(e.to_string().contains("an Egg"), "{e:#}");
    Ok(())
}

#[test]
fn a_hatched_member_can_switch_in() -> Result<()> {
    let b = bench(available(false))?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

#[test]
fn pickup_skips_the_egg() -> Result<()> {
    checked(PICKUP, true)
}

#[test]
fn pickup_checks_the_fainted_member() -> Result<()> {
    checked(PICKUP, false)
}

#[test]
fn honey_gather_skips_the_egg() -> Result<()> {
    checked(HONEY_GATHER, true)
}

#[test]
fn honey_gather_checks_the_fainted_member() -> Result<()> {
    checked(HONEY_GATHER, false)
}

#[test]
fn revive_cannot_heal_an_egg() -> Result<()> {
    revive(REVIVE, true)
}

#[test]
fn revive_can_heal_a_fainted_member() -> Result<()> {
    revive(REVIVE, false)
}

#[test]
fn max_revive_cannot_heal_an_egg() -> Result<()> {
    revive(MAX_REVIVE, true)
}

#[test]
fn max_revive_can_heal_a_fainted_member() -> Result<()> {
    revive(MAX_REVIVE, false)
}

#[test]
fn replacement_skips_the_egg() -> Result<()> {
    replace(true, 3)
}

#[test]
fn replacement_uses_the_hatched_member() -> Result<()> {
    replace(false, 2)
}

#[test]
fn an_egg_cannot_prevent_defeat() -> Result<()> {
    lose(true, Outcome::Lost)
}

#[test]
fn a_hatched_member_prevents_defeat() -> Result<()> {
    lose(false, Outcome::InProgress)
}
