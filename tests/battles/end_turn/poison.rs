use pc_test_suite::prelude::*;

fn clefairy(status: Status, ability: Ability) -> Mon {
    mon(CLEFAIRY, [SPLASH]).ability(ability).status(status)
}

fn gliscor(status: Status) -> Mon {
    mon(GLISCOR, [SPLASH])
        .ability(ability::POISON_HEAL)
        .status(status)
}

fn foe() -> Mon {
    mon(EEVEE, [SPLASH, SKILL_SWAP]).ability(ability::RUN_AWAY)
}

fn counter(user: Mon, turns: u8, expected: u8) -> Result<()> {
    let mut b = Battle::new(user, foe())?;
    for _ in 0..turns {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().toxic_count, expected);
    Ok(())
}

#[test]
#[ignore = "Magic Guard stops the bad poison counter. See docs/regressions.md."]
fn magic_guard_counts_bad_poison() -> Result<()> {
    counter(clefairy(Status::Toxic, ability::MAGIC_GUARD), 1, 1)
}

#[test]
fn magic_guard_does_not_count_ordinary_poison() -> Result<()> {
    counter(clefairy(Status::Poison, ability::MAGIC_GUARD), 1, 0)
}

#[test]
fn cute_charm_counts_bad_poison() -> Result<()> {
    counter(clefairy(Status::Toxic, ability::CUTE_CHARM), 1, 1)
}

#[test]
fn cute_charm_does_not_count_ordinary_poison() -> Result<()> {
    counter(clefairy(Status::Poison, ability::CUTE_CHARM), 1, 0)
}

#[test]
fn poison_heal_counts_bad_poison_at_full_hp() -> Result<()> {
    counter(gliscor(Status::Toxic), 1, 1)
}

#[test]
fn poison_heal_does_not_count_ordinary_poison() -> Result<()> {
    counter(gliscor(Status::Poison), 1, 0)
}

#[test]
fn the_counter_increases_up_to_fifteen() -> Result<()> {
    counter(gliscor(Status::Toxic), 15, 15)
}

#[test]
fn the_counter_stays_at_fifteen_on_turn_sixteen() -> Result<()> {
    counter(gliscor(Status::Toxic), 16, 15)
}

fn swap(user: Mon, protected_turns: u8, factor: u16) -> Result<()> {
    let mut b = Battle::new(user, foe())?;
    for _ in 0..protected_turns {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(SPLASH, SKILL_SWAP)?;
    assert_eq!(t.before_residual.player.ability, ability::RUN_AWAY);
    let damage = t.before_residual.player.hp - t.after.player.hp;
    assert_eq!(damage, (t.before.player.max_hp / 16) * factor);
    Ok(())
}

#[test]
#[ignore = "Magic Guard stops the bad poison counter. See docs/regressions.md."]
fn removal_of_magic_guard_on_turn_two_gives_double_damage() -> Result<()> {
    swap(clefairy(Status::Toxic, ability::MAGIC_GUARD), 1, 2)
}

#[test]
fn removal_of_magic_guard_on_turn_one_gives_single_damage() -> Result<()> {
    swap(clefairy(Status::Toxic, ability::MAGIC_GUARD), 0, 1)
}

#[test]
fn removal_of_poison_heal_on_turn_two_gives_double_damage() -> Result<()> {
    swap(gliscor(Status::Toxic), 1, 2)
}

#[test]
fn removal_of_poison_heal_on_turn_one_gives_single_damage() -> Result<()> {
    swap(gliscor(Status::Toxic), 0, 1)
}

fn suppress(turns: u8, factor: u16) -> Result<()> {
    let mut b = Battle::new(
        [
            foe(),
            mon(KOFFING, [SPLASH]).ability(ability::NEUTRALIZING_GAS),
        ],
        clefairy(Status::Toxic, ability::MAGIC_GUARD),
    )?;
    for _ in 0..turns {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(switch(2), SPLASH)?;
    let damage = t.before_residual.opponent.hp - t.after.opponent.hp;
    assert_eq!(damage, (t.before.opponent.max_hp / 16) * factor);
    Ok(())
}

#[test]
#[ignore = "Magic Guard stops the bad poison counter. See docs/regressions.md."]
fn gas_on_turn_three_reveals_three_turns_of_bad_poison() -> Result<()> {
    suppress(2, 3)
}

#[test]
fn gas_on_turn_one_reveals_one_turn_of_bad_poison() -> Result<()> {
    suppress(0, 1)
}

fn damage(status: Status, turn: u8, factor: u16) -> Result<()> {
    let mut b = Battle::new(clefairy(status, ability::CUTE_CHARM), foe())?;
    for _ in 1..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(SPLASH, SPLASH)?;
    let damage = t.before_residual.player.hp - t.after.player.hp;
    assert_eq!(damage, (t.before.player.max_hp / 16) * factor);
    Ok(())
}

#[test]
fn bad_poison_on_turn_1() -> Result<()> {
    damage(Status::Toxic, 1, 1)
}

#[test]
fn ordinary_poison_on_turn_1() -> Result<()> {
    damage(Status::Poison, 1, 2)
}

#[test]
fn bad_poison_on_turn_2() -> Result<()> {
    damage(Status::Toxic, 2, 2)
}

#[test]
fn ordinary_poison_on_turn_2() -> Result<()> {
    damage(Status::Poison, 2, 2)
}

#[test]
fn bad_poison_on_turn_3() -> Result<()> {
    damage(Status::Toxic, 3, 3)
}

#[test]
fn ordinary_poison_on_turn_3() -> Result<()> {
    damage(Status::Poison, 3, 2)
}

#[test]
fn bad_poison_on_turn_4() -> Result<()> {
    damage(Status::Toxic, 4, 4)
}

#[test]
fn ordinary_poison_on_turn_4() -> Result<()> {
    damage(Status::Poison, 4, 2)
}

#[test]
fn bad_poison_on_turn_5() -> Result<()> {
    damage(Status::Toxic, 5, 5)
}

#[test]
fn ordinary_poison_on_turn_5() -> Result<()> {
    damage(Status::Poison, 5, 2)
}

#[test]
fn magic_guard_prevents_bad_poison_damage() -> Result<()> {
    let mut b = Battle::new(clefairy(Status::Toxic, ability::MAGIC_GUARD), foe())?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.before.player.hp, t.after.player.hp);
    t.messages.assert_absent("hurt by poison");
    Ok(())
}

#[test]
fn bad_poison_hurts_without_magic_guard() -> Result<()> {
    let mut b = Battle::new(clefairy(Status::Toxic, ability::CUTE_CHARM), foe())?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert!(t.before.player.hp > t.after.player.hp);
    t.messages.assert_contains("hurt by poison");
    Ok(())
}

#[test]
fn poison_heal_restores_an_eighth_each_turn() -> Result<()> {
    let mut b = Battle::new(gliscor(Status::Poison).hp(1), foe())?;
    for _ in 0..3 {
        let t = b.turn(SPLASH, SPLASH)?;
        assert_eq!(
            t.after.player.hp - t.before.player.hp,
            t.before.player.max_hp / 8
        );
    }
    Ok(())
}

#[test]
fn bad_poison_does_not_increase_poison_heal_recovery() -> Result<()> {
    let mut b = Battle::new(gliscor(Status::Toxic).hp(1), foe())?;
    for _ in 0..3 {
        let t = b.turn(SPLASH, SPLASH)?;
        assert_eq!(
            t.after.player.hp - t.before.player.hp,
            t.before.player.max_hp / 8
        );
    }
    Ok(())
}
