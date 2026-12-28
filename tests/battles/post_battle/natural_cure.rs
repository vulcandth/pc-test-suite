use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};
use ability::{ILLUMINATE, NATURAL_CURE};

fn reserve(ability: Ability, condition: Status, expected: Status) -> Result<()> {
    let other = mon(STARYU, [SPLASH])
        .ability(ability)
        .hp(50)
        .status(condition);
    let mut b = victory([lead(), other])?;
    b.finish()?;
    let holder = b.party(Player, 2)?;
    assert_eq!(holder.status, expected);
    assert_eq!(holder.hp, 50);
    Ok(())
}

// Toxic becomes regular poison when a battle ends.
macro_rules! cure {
    ($name:ident,$condition:expr,$after:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn natural_cure_clears_the_condition() -> Result<()> {
                reserve(NATURAL_CURE, $condition, Healthy)
            }

            #[test]
            fn illuminate_keeps_the_condition() -> Result<()> {
                reserve(ILLUMINATE, $condition, $after)
            }
        }
    };
}

cure!(burn, Burn, Burn);
cure!(freeze, Freeze, Freeze);
cure!(paralysis, Paralysis, Paralysis);
cure!(poison, Poison, Poison);
cure!(sleep, Sleep(3), Sleep(3));
cure!(toxic, Toxic, Poison);

fn option(enabled: bool, expected: Status) -> Result<()> {
    let user = mon(STARYU, [QUICK_ATTACK])
        .ability(NATURAL_CURE)
        .status(Poison);
    let mut b = Battle::builder(user, target()).abilities(enabled).start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().status, Poison);
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.status, expected);
    Ok(())
}

#[test]
fn the_ability_option_permits_recovery_after_victory() -> Result<()> {
    option(true, Healthy)
}

#[test]
fn the_ability_option_blocks_recovery_after_victory() -> Result<()> {
    option(false, Poison)
}

fn mixed(first: bool) -> Result<()> {
    let healer = mon(STARYU, [SPLASH]).ability(NATURAL_CURE).status(Burn);
    let picker = collector(PICKUP, 10).status(Burn);
    let team = if first {
        [lead(), healer, picker]
    } else {
        [lead(), picker, healer]
    };
    let mut b = victory(team)?;
    b.roll_in(10, 0).pickup_roll(70).finish()?;
    let carrier = if first { 3 } else { 2 };
    assert_eq!(b.party(Player, carrier)?.status, Burn);
    assert_eq!(b.party(Player, carrier)?.item, item::POTION);
    assert_eq!(b.party(Player, 5 - carrier)?.status, Healthy);
    assert_eq!(b.party(Player, 5 - carrier)?.item, NO_ITEM);
    Ok(())
}

#[test]
fn only_staryu_heals_on_the_slot_before_pickup() -> Result<()> {
    mixed(true)
}

#[test]
fn only_staryu_heals_on_the_slot_after_pickup() -> Result<()> {
    mixed(false)
}
