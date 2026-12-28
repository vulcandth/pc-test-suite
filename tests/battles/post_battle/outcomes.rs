use super::*;
use Outcome::{Caught, Escaped, Fled, Lost, Won};
use item::{MASTER_BALL, REPEL};

fn run(ability: Ability, wild: bool, outcome: Outcome) -> Result<()> {
    let user = mon(TEDDIURSA, [QUICK_ATTACK, SPLASH, ROAR])
        .ability(ability)
        .hp(1);
    let other = mon(MAGIKARP, [SPLASH, DRAGON_RAGE]).level(5).hp(1);
    let setup = Battle::builder(user, other).bag([(MASTER_BALL, 1)]);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    match outcome {
        Won => b.turn(QUICK_ATTACK, SPLASH)?,
        Caught => b.turn(use_item(MASTER_BALL), SPLASH)?,
        Fled => b.turn(ROAR, SPLASH)?,
        Escaped => b.turn(Run, SPLASH)?,
        Lost if wild => b.turn(SPLASH, DRAGON_RAGE)?,
        Lost => b.turn(Forfeit, SPLASH)?,
        _ => unreachable!(),
    };
    assert_eq!(b.state().outcome, outcome);
    let applies = matches!(outcome, Won | Caught) && ability != QUICK_FEET;
    if applies {
        if ability == PICKUP {
            b.roll_in(10, 0).pickup_roll(70);
        } else {
            b.roll_in(20, 4);
        }
    }
    b.finish()?;
    let holder = b.party(Player, 1)?;
    if applies {
        let [check] = b.reward_checks() else {
            panic!("expected one reward check")
        };
        assert_eq!(check.slot, 1);
        assert_eq!(check.ability, ability);
        let expected = if ability == PICKUP {
            REPEL
        } else {
            SWEET_HONEY
        };
        assert_eq!(holder.item, expected);
        assert_eq!(check.offered, Some(expected));
    } else {
        assert!(b.reward_checks().is_empty());
        assert_eq!(holder.item, NO_ITEM);
        b.messages().assert_absent("picked up ");
    }
    Ok(())
}

fn chance(ability: Ability, limit: u8, roll: u8, expected: Item) -> Result<()> {
    let mut b = victory(collector(ability, 50))?;
    b.roll_in(limit, roll);
    if expected == REPEL {
        b.pickup_roll(70);
    }
    b.finish()?;
    let [check] = b.reward_checks() else {
        panic!("expected one reward check")
    };
    assert_eq!((check.limit, check.roll), (limit, roll));
    assert_eq!(b.party(Player, 1)?.item, expected);
    if expected == NO_ITEM {
        assert_eq!(check.offered, None);
        assert_eq!(check.pickup_roll, None);
        b.messages().assert_absent("picked up ");
    } else if expected == REPEL {
        b.messages().assert_has("Teddiursa picked up Repel.");
    } else {
        b.messages().assert_has("Teddiursa picked up Sweet Honey.");
    }
    Ok(())
}

#[test]
fn pickup_applies_after_trainer_victory() -> Result<()> {
    run(PICKUP, false, Won)
}

#[test]
fn pickup_applies_after_wild_victory() -> Result<()> {
    run(PICKUP, true, Won)
}

#[test]
fn pickup_applies_after_capture() -> Result<()> {
    run(PICKUP, true, Caught)
}

#[test]
fn pickup_does_not_apply_after_escape() -> Result<()> {
    run(PICKUP, true, Escaped)
}

#[test]
fn pickup_does_not_apply_after_a_wild_opponent_flees() -> Result<()> {
    run(PICKUP, true, Fled)
}

#[test]
fn pickup_does_not_apply_after_wild_defeat() -> Result<()> {
    run(PICKUP, true, Lost)
}

#[test]
fn pickup_does_not_apply_after_forfeit() -> Result<()> {
    run(PICKUP, false, Lost)
}

#[test]
fn honey_gather_applies_after_trainer_victory() -> Result<()> {
    run(HONEY_GATHER, false, Won)
}

#[test]
fn honey_gather_applies_after_wild_victory() -> Result<()> {
    run(HONEY_GATHER, true, Won)
}

#[test]
fn honey_gather_applies_after_capture() -> Result<()> {
    run(HONEY_GATHER, true, Caught)
}

#[test]
fn honey_gather_does_not_apply_after_escape() -> Result<()> {
    run(HONEY_GATHER, true, Escaped)
}

#[test]
fn honey_gather_does_not_apply_after_a_wild_opponent_flees() -> Result<()> {
    run(HONEY_GATHER, true, Fled)
}

#[test]
fn honey_gather_does_not_apply_after_wild_defeat() -> Result<()> {
    run(HONEY_GATHER, true, Lost)
}

#[test]
fn honey_gather_does_not_apply_after_forfeit() -> Result<()> {
    run(HONEY_GATHER, false, Lost)
}

#[test]
fn quick_feet_does_not_apply_after_trainer_victory() -> Result<()> {
    run(QUICK_FEET, false, Won)
}

#[test]
fn quick_feet_does_not_apply_after_wild_victory() -> Result<()> {
    run(QUICK_FEET, true, Won)
}

#[test]
fn quick_feet_does_not_apply_after_capture() -> Result<()> {
    run(QUICK_FEET, true, Caught)
}

#[test]
fn pickup_reports_the_item_on_roll_zero() -> Result<()> {
    chance(PICKUP, 10, 0, REPEL)
}

#[test]
fn pickup_does_not_offer_an_item_on_roll_one() -> Result<()> {
    chance(PICKUP, 10, 1, NO_ITEM)
}

#[test]
fn pickup_does_not_offer_an_item_on_roll_nine() -> Result<()> {
    chance(PICKUP, 10, 9, NO_ITEM)
}

#[test]
fn honey_gather_reports_the_item_on_roll_four() -> Result<()> {
    chance(HONEY_GATHER, 20, 4, SWEET_HONEY)
}

#[test]
fn honey_gather_does_not_offer_an_item_on_roll_five() -> Result<()> {
    chance(HONEY_GATHER, 20, 5, NO_ITEM)
}
