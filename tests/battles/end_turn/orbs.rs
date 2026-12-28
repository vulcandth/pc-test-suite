use Status::{Burn, Healthy, Poison, Toxic};
use item::{FLAME_ORB, TOXIC_ORB};
use pc_test_suite::prelude::*;

fn bearer(item: Item) -> Mon {
    mon(CLEFAIRY, [SPLASH, SAFEGUARD, SUBSTITUTE, PROTECT])
        .ability(ability::CUTE_CHARM)
        .item(item)
}

fn foe() -> Mon {
    mon(EKANS, [SPLASH]).ability(ability::UNNERVE)
}

fn entry(ability: Ability, expected: Status) -> Result<()> {
    let b = Battle::new(
        mon(SNORLAX, [SPLASH]).ability(ability).status(Poison),
        foe(),
    )?;
    assert_eq!(b.player().status, expected);
    Ok(())
}

fn status(user: Mon, action: Move, expected: Status) -> Result<()> {
    let mut b = Battle::new(user, foe())?;
    let t = b.turn(action, SPLASH)?;
    assert_eq!(t.after.player.status, expected);
    Ok(())
}

#[test]
fn toxic_orb_works_with_immunity_absent() -> Result<()> {
    status(
        mon(SNORLAX, [SPLASH])
            .ability(ability::THICK_FAT)
            .item(TOXIC_ORB),
        SPLASH,
        Toxic,
    )
}

#[test]
fn immunity_prevents_toxic_orb() -> Result<()> {
    status(
        mon(SNORLAX, [SPLASH])
            .ability(ability::IMMUNITY)
            .item(TOXIC_ORB),
        SPLASH,
        Healthy,
    )
}

#[test]
fn flame_orb_works_with_water_veil_absent() -> Result<()> {
    status(
        mon(GOLDEEN, [SPLASH])
            .ability(ability::SWIFT_SWIM)
            .item(FLAME_ORB),
        SPLASH,
        Burn,
    )
}

#[test]
fn water_veil_prevents_flame_orb() -> Result<()> {
    status(
        mon(GOLDEEN, [SPLASH])
            .ability(ability::WATER_VEIL)
            .item(FLAME_ORB),
        SPLASH,
        Healthy,
    )
}

#[test]
fn immunity_cures_existing_poison_on_entry() -> Result<()> {
    entry(ability::IMMUNITY, Healthy)
}

#[test]
fn thick_fat_leaves_existing_poison_on_entry() -> Result<()> {
    entry(ability::THICK_FAT, Poison)
}

#[test]
fn unnerve_does_not_stop_toxic_orb() -> Result<()> {
    status(bearer(TOXIC_ORB), SPLASH, Toxic)
}

#[test]
fn safeguard_does_not_stop_toxic_orb() -> Result<()> {
    status(bearer(TOXIC_ORB), SAFEGUARD, Toxic)
}

#[test]
fn substitute_does_not_stop_toxic_orb() -> Result<()> {
    status(bearer(TOXIC_ORB), SUBSTITUTE, Toxic)
}

#[test]
fn protect_does_not_stop_toxic_orb() -> Result<()> {
    status(bearer(TOXIC_ORB), PROTECT, Toxic)
}

#[test]
fn toxic_orb_does_not_replace_poison() -> Result<()> {
    status(bearer(TOXIC_ORB).status(Poison), SPLASH, Poison)
}

#[test]
fn toxic_orb_can_affect_a_member_with_magic_guard() -> Result<()> {
    status(
        bearer(TOXIC_ORB).ability(ability::MAGIC_GUARD),
        SPLASH,
        Toxic,
    )
}

#[test]
fn unnerve_does_not_stop_flame_orb() -> Result<()> {
    status(bearer(FLAME_ORB), SPLASH, Burn)
}

#[test]
fn safeguard_does_not_stop_flame_orb() -> Result<()> {
    status(bearer(FLAME_ORB), SAFEGUARD, Burn)
}

#[test]
fn substitute_does_not_stop_flame_orb() -> Result<()> {
    status(bearer(FLAME_ORB), SUBSTITUTE, Burn)
}

#[test]
fn protect_does_not_stop_flame_orb() -> Result<()> {
    status(bearer(FLAME_ORB), PROTECT, Burn)
}

#[test]
fn flame_orb_does_not_replace_poison() -> Result<()> {
    status(bearer(FLAME_ORB).status(Poison), SPLASH, Poison)
}

#[test]
fn flame_orb_can_affect_a_member_with_magic_guard() -> Result<()> {
    status(
        bearer(FLAME_ORB).ability(ability::MAGIC_GUARD),
        SPLASH,
        Burn,
    )
}

#[test]
fn splash_without_an_orb_keeps_the_holder_healthy() -> Result<()> {
    status(bearer(item::NO_ITEM), SPLASH, Healthy)
}

#[test]
fn safeguard_without_an_orb_keeps_the_holder_healthy() -> Result<()> {
    status(bearer(item::NO_ITEM), SAFEGUARD, Healthy)
}

#[test]
fn substitute_without_an_orb_keeps_the_holder_healthy() -> Result<()> {
    status(bearer(item::NO_ITEM), SUBSTITUTE, Healthy)
}

#[test]
fn protect_without_an_orb_keeps_the_holder_healthy() -> Result<()> {
    status(bearer(item::NO_ITEM), PROTECT, Healthy)
}

fn loss(item: Item, ability: Ability, turn: u8, damage: u16) -> Result<()> {
    let mut b = Battle::new(foe(), bearer(item).ability(ability))?;
    for _ in 1..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.before_residual.opponent.hp - t.after.opponent.hp, damage);
    Ok(())
}

#[test]
fn toxic_orb_causes_no_damage_on_the_first_turn() -> Result<()> {
    loss(TOXIC_ORB, ability::CUTE_CHARM, 1, 0)
}

#[test]
fn toxic_orb_damage_starts_on_turn_two() -> Result<()> {
    loss(TOXIC_ORB, ability::CUTE_CHARM, 2, 9)
}

#[test]
fn magic_guard_stops_toxic_orb_damage_on_turn_two() -> Result<()> {
    loss(TOXIC_ORB, ability::MAGIC_GUARD, 2, 0)
}

#[test]
fn toxic_orb_damage_doubles_on_turn_three() -> Result<()> {
    loss(TOXIC_ORB, ability::CUTE_CHARM, 3, 18)
}

#[test]
fn flame_orb_causes_no_damage_on_the_first_turn() -> Result<()> {
    loss(FLAME_ORB, ability::CUTE_CHARM, 1, 0)
}

#[test]
fn flame_orb_damage_starts_on_turn_two() -> Result<()> {
    loss(FLAME_ORB, ability::CUTE_CHARM, 2, 9)
}

#[test]
fn magic_guard_stops_flame_orb_damage_on_turn_two() -> Result<()> {
    loss(FLAME_ORB, ability::MAGIC_GUARD, 2, 0)
}

#[test]
fn flame_orb_damage_stays_constant_on_turn_three() -> Result<()> {
    loss(FLAME_ORB, ability::CUTE_CHARM, 3, 9)
}

#[test]
fn toxic_orb_stays_in_the_item_slot() -> Result<()> {
    let mut b = Battle::new(bearer(TOXIC_ORB), foe())?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_ne!(t.after.player.status, Healthy);
    assert_eq!(t.after.player.item, TOXIC_ORB);
    Ok(())
}

#[test]
fn flame_orb_stays_in_the_item_slot() -> Result<()> {
    let mut b = Battle::new(bearer(FLAME_ORB), foe())?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_ne!(t.after.player.status, Healthy);
    assert_eq!(t.after.player.item, FLAME_ORB);
    Ok(())
}
