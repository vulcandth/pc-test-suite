use super::*;
use crate::support::pockets::pocket_cases;
use ability::{KEEN_EYE, PICKPOCKET};
use item::{
    ANTIDOTE, GREAT_BALL, LEFTOVERS, METAL_COAT, ORAN_BERRY, PECHA_BERRY, POKE_BALL, POTION,
    SILK_SCARF,
};

#[derive(Clone, Copy)]
enum Method {
    Thief,
    Pickpocket,
}
use Method::*;

fn attempt(
    method: Method,
    wild: bool,
    accessory: Item,
    item: Item,
    bag: Vec<(Item, u8)>,
) -> Result<Battle> {
    let user = mon(SNEASEL, [THIEF, SPLASH])
        .ability(PICKPOCKET)
        .item(accessory);
    let target = mon(SNORLAX, [TACKLE, SPLASH]).item(item);
    let setup = Battle::builder(user, target).bag(bag);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    b.roll_in(24, 23).roll_in(16, 15);
    let turn = match method {
        Thief => b.turn(THIEF, SPLASH)?,
        Pickpocket => b.turn(SPLASH, TACKLE)?,
    };
    assert!(turn.hits[0].damage() > 0);
    assert!(turn.after.opponent.hp > 117);
    Ok(b)
}

fn pocket(
    method: Method,
    item: Item,
    filler: Item,
    slots: usize,
    last: u8,
    success: bool,
) -> Result<()> {
    let mut bag = vec![(filler, 99); slots];
    if last != 0 {
        bag.push((item, last));
    }
    let b = attempt(method, true, SILK_SCARF, item, bag)?;
    held(&b, Player, SILK_SCARF)?;
    assert_eq!(b.opponent().item, if success { NO_ITEM } else { item });
    assert_eq!(b.quantity(item)?, u16::from(last) + u16::from(success));
    assert_eq!(usize::from(b.quantity(filler)?), 99 * slots);
    Ok(())
}

fn destination(method: Method, wild: bool, own: Item, expected: (Item, Item, u16)) -> Result<()> {
    let b = attempt(method, wild, own, METAL_COAT, vec![])?;
    held(&b, Player, expected.0)?;
    assert_eq!(b.opponent().item, expected.1);
    assert_eq!(b.quantity(METAL_COAT)?, expected.2);
    Ok(())
}

fn reverse(method: Method, wild: bool) -> Result<()> {
    let player = mon(SNORLAX, [TACKLE, SPLASH]).item(METAL_COAT);
    let foe = mon(SNEASEL, [THIEF, SPLASH]).ability(PICKPOCKET);
    let setup = Battle::builder(player, foe);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    let t = match method {
        Thief => b.turn(SPLASH, THIEF)?,
        Pickpocket => b.turn(TACKLE, SPLASH)?,
    };
    assert!(t.hits[0].damage() > 0);
    held(&b, Player, if wild { METAL_COAT } else { NO_ITEM })?;
    assert_eq!(b.opponent().item, if wild { NO_ITEM } else { METAL_COAT });
    assert_eq!(b.quantity(METAL_COAT)?, 0);
    Ok(())
}

fn other_pocket(method: Method) -> Result<()> {
    let b = attempt(
        method,
        true,
        SILK_SCARF,
        ORAN_BERRY,
        vec![(LEFTOVERS, 99); 75],
    )?;
    held(&b, Player, SILK_SCARF)?;
    assert_eq!(b.opponent().item, NO_ITEM);
    assert_eq!(b.quantity(ORAN_BERRY)?, 1);
    assert_eq!(b.quantity(LEFTOVERS)?, 75 * 99);
    Ok(())
}

fn no_ability(ability: Ability, expected: u16) -> Result<()> {
    let user = mon(SNEASEL, [SPLASH]).ability(ability).item(SILK_SCARF);
    let foe = mon(SNORLAX, [TACKLE]).item(ORAN_BERRY);
    let mut b = Battle::wild(user, foe)?;
    b.turn(SPLASH, TACKLE)?;
    held(&b, Player, SILK_SCARF)?;
    assert_eq!(b.quantity(ORAN_BERRY)?, expected);
    assert_eq!(
        b.opponent().item,
        if expected == 1 { NO_ITEM } else { ORAN_BERRY }
    );
    Ok(())
}

macro_rules! method_cases {
    ($name:ident, $method:ident) => {
        mod $name {
            use super::*;

            pocket_cases!(general, pocket($method), METAL_COAT, LEFTOVERS, 75);
            pocket_cases!(medicine, pocket($method), POTION, ANTIDOTE, 37);
            pocket_cases!(balls, pocket($method), POKE_BALL, GREAT_BALL, 25);
            pocket_cases!(berry_pocket, pocket($method), ORAN_BERRY, PECHA_BERRY, 31);

            #[test]
            fn uses_the_empty_slot_in_a_wild_battle() -> Result<()> {
                destination($method, true, NO_ITEM, (METAL_COAT, NO_ITEM, 0))
            }

            #[test]
            fn uses_the_empty_slot_in_a_trainer_battle() -> Result<()> {
                destination($method, false, NO_ITEM, (METAL_COAT, NO_ITEM, 0))
            }

            #[test]
            fn uses_the_bag_for_a_wild_item() -> Result<()> {
                destination($method, true, SILK_SCARF, (SILK_SCARF, NO_ITEM, 1))
            }

            #[test]
            fn cannot_send_a_trainer_item_to_the_bag() -> Result<()> {
                destination($method, false, SILK_SCARF, (SILK_SCARF, METAL_COAT, 0))
            }

            #[test]
            fn a_wild_opponent_cannot_steal() -> Result<()> {
                reverse($method, true)
            }

            #[test]
            fn a_trainer_opponent_can_steal() -> Result<()> {
                reverse($method, false)
            }

            #[test]
            fn a_full_items_pocket_leaves_room_for_a_berry() -> Result<()> {
                other_pocket($method)
            }
        }
    };
}

method_cases!(thief, Thief);
method_cases!(pickpocket, Pickpocket);

#[test]
fn pickpocket_collects_the_wild_berry() -> Result<()> {
    no_ability(PICKPOCKET, 1)
}

#[test]
fn keen_eye_cannot_collect_the_wild_berry() -> Result<()> {
    no_ability(KEEN_EYE, 0)
}
