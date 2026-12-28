use pc_test_suite::{Item, Move, prelude::*};

/// The target has already acted. Sleep and freeze cannot prevent its action.
pub(crate) fn inflict(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [attack]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]).item(held),
    )?;
    if matches!(attack, ICE_BEAM | POISON_STING) {
        b.roll_in(24, 23).roll_in(100, 0);
    }
    let t = b.turn(attack, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(b)
}

/// Eevee has 130 HP. Use 65 and 66 for half HP or 32 and 33 for a quarter.
pub(crate) fn at_hp(held: Item, hp: u16) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(hp).item(held),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().max_hp, 130);
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}

/// Use the same attack roll for both the item and the control.
pub(crate) fn on_hit(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD).level(32),
        mon(EEVEE, [SPLASH]).item(held),
    )?;
    b.roll_in(24, 23).roll_in(16, 15).turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

pub(crate) fn item_loss(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]).item(held),
    )?;
    b.turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

/// Use a neutral target and an attacker with no type bonus.
pub(crate) fn item_power(held: Item, attack: Move, power: super::attacks::Power) -> Result<()> {
    let user = if attack == THUNDERBOLT {
        MACHOP
    } else {
        RAICHU
    };
    let target = if matches!(attack, MACH_PUNCH | SHADOW_BALL) {
        SQUIRTLE
    } else {
        EEVEE
    };
    let mut b = Battle::new(
        mon(user, [attack])
            .ability(ability::NO_GUARD)
            .item(held)
            .level(40),
        mon(target, [SPLASH]),
    )?;
    super::attacks::check_hit(&mut b, attack, SPLASH, power, 1)
}

pub(crate) fn choice(held: Item) -> Result<Battle> {
    let mut b = Battle::new(
        [
            mon(EEVEE, [TACKLE, WATER_GUN]).item(held),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    Ok(b)
}

/// Use a move that has no extra chance of a critical hit.
pub(crate) fn critical_item(
    species: pc_test_suite::Species,
    held: Item,
    roll: u8,
    expected: bool,
) -> Result<()> {
    let mut b = Battle::new(mon(species, [TACKLE]).item(held), mon(SNORLAX, [SPLASH]))?;
    let t = b.roll_in(24, roll).turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    assert_eq!(t.messages.has("A critical hit!"), expected);
    Ok(())
}

pub(crate) fn flinch_item(held: Item, roll: u8, flinch: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [TACKLE]).ability(ability::NO_GUARD).item(held),
        mon(EEVEE, [SWORDS_DANCE]),
    )?;
    let t = b.roll_in(100, roll).turn(TACKLE, SWORDS_DANCE)?;
    assert_eq!(t.first, Player);
    assert_eq!(b.opponent().stage(Attack), if flinch { 0 } else { 2 });
    assert_eq!(t.messages.contains("flinched!"), flinch);
    Ok(())
}

pub(crate) fn hypnosis(
    user: pc_test_suite::Species,
    held: Item,
    roll: u8,
    asleep: bool,
) -> Result<()> {
    let mut b = Battle::new(mon(user, [HYPNOSIS]).item(held), mon(EEVEE, [SPLASH]))?;
    b.roll_in(100, roll).turn(HYPNOSIS, SPLASH)?;
    assert_eq!(matches!(b.opponent().status, Status::Sleep(_)), asleep);
    Ok(())
}

/// The first weather turn is complete at the next menu.
pub(crate) fn weather_turns(held: Item, action: Move, remaining: u8) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [action]).item(held), mon(EEVEE, [SPLASH]))?;
    b.turn(action, SPLASH)?;
    assert_eq!(b.state().weather_turns, remaining);
    Ok(())
}

pub(crate) fn attracts(held: Item, female: bool) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SNORLAX, [ATTRACT]),
        mon(EEVEE, [SPLASH]).female(female).item(held),
    )?;
    b.turn(ATTRACT, SPLASH)?;
    Ok(b)
}

pub(crate) fn trap_item(held: Item) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::new(
        mon(RAICHU, [WRAP, SPLASH])
            .ability(ability::NO_GUARD)
            .item(held),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(WRAP, SPLASH)?;
    assert!(t.before_residual.opponent.hp < t.before.opponent.hp);
    Ok((b, t))
}

/// A hit against this target triggers the contact effect of Rocky Helmet.
pub(crate) fn helmet(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).item(held).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]).item(item::ROCKY_HELMET),
    )?;
    b.turn(attack, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

pub(crate) fn forced_switch(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        [
            mon(RAICHU, [attack]).ability(ability::NO_GUARD),
            mon(MAGIKARP, [SPLASH]),
        ],
        [mon(EEVEE, [SPLASH]).item(held), mon(SNORLAX, [SPLASH])],
    )?;
    b.turn(attack, SPLASH)?;
    Ok(b)
}

pub(crate) fn recovery(held: Item, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack])
            .ability(ability::NO_GUARD)
            .hp(50)
            .item(held),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(24, 23).roll_in(16, 15).turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

/// Magikarp gives one Speed effort value. The second target keeps the battle open.
pub(crate) fn training(lead: Mon, bench: Mon) -> Result<Battle> {
    let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
    Battle::builder([lead, bench], [target.clone(), target])
        .evolution(Evolution::AfterBattle)
        .start()
}

pub(crate) fn train_with(held: Item) -> Result<Battle> {
    let mut b = training(mon(MEW, [QUICK_ATTACK]).item(held), mon(EEVEE, [TACKLE]))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(b)
}

pub(crate) fn training_speed(held: Item, divisor: u16) -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]).item(held), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed / divisor);
    Ok(())
}

pub(crate) fn check_mail(mail: Item, attack: Move) -> Result<()> {
    let protected = item_loss(mail, attack)?;
    let control = item_loss(item::METAL_COAT, attack)?;
    assert_eq!(control.opponent().item, item::NO_ITEM);
    assert_eq!(protected.opponent().item, mail);
    if attack == THIEF {
        assert_eq!(control.player().item, item::METAL_COAT);
        assert_eq!(protected.player().item, item::NO_ITEM);
    }
    Ok(())
}

pub(crate) fn trick_mail(mail: Item) -> Result<()> {
    for (held, player, opponent) in [
        (mail, item::LEFTOVERS, mail),
        (item::METAL_COAT, item::METAL_COAT, item::LEFTOVERS),
    ] {
        let mut b = Battle::new(
            mon(EEVEE, [TRICK]).item(item::LEFTOVERS),
            mon(SNORLAX, [SPLASH]).item(held),
        )?;
        b.turn(TRICK, SPLASH)?;
        assert_eq!(b.player().item, player);
        assert_eq!(b.opponent().item, opponent);
    }
    Ok(())
}

/// Mew has 120 Speed. Eevee has 75 Speed. A reduction by half reverses their order.
pub(crate) fn training_order(held: Item, expected: Side) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]).item(held), mon(EEVEE, [SPLASH]))?;
    assert!(b.player().speed > b.opponent().speed);
    assert!(b.player().speed / 2 < b.opponent().speed);
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, expected);
    Ok(())
}
