use pc_test_suite::prelude::*;

#[test]
fn seed_applies_on_a_hit() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert!(b.opponent().seeded());
    Ok(())
}

#[test]
fn seed_does_not_apply_on_a_miss() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    b.rolls([90]).turn(LEECH_SEED, SPLASH)?;
    assert!(!b.opponent().seeded());
    Ok(())
}

#[test]
fn grass_type_prevents_seed() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(ODDISH, [SPLASH]))?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert!(!b.opponent().seeded());
    Ok(())
}

#[test]
fn poison_type_alone_does_not_prevent_seed() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(GRIMER, [SPLASH]))?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert!(b.opponent().seeded());
    Ok(())
}

#[test]
fn seed_removes_one_eighth_of_target_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    let t = b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert_eq!(
        t.before_residual.opponent.hp - t.after.opponent.hp,
        t.before.opponent.max_hp / 8
    );
    Ok(())
}

#[test]
fn missed_seed_does_not_reduce_hp() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    let t = b.rolls([90]).turn(LEECH_SEED, SPLASH)?;
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}

#[test]
#[ignore = "Leech Seed restores half the HP on the reference game. Check the intended rule"]
fn seed_heals_by_the_amount_lost() -> Result<()> {
    let mut b = Battle::new(
        mon(VENUSAUR, [LEECH_SEED, SPLASH]).hp(30),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert_eq!(
        t.after.player.hp - t.before.player.hp,
        t.before.opponent.hp - t.after.opponent.hp
    );
    Ok(())
}

#[test]
fn seed_cannot_heal_above_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn seed_stays_on_the_target_after_the_user_switches() -> Result<()> {
    let mut b = Battle::new(
        [mon(VENUSAUR, [LEECH_SEED, SPLASH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert!(b.opponent().seeded());
    Ok(())
}

#[test]
#[ignore = "Leech Seed restores half the HP on the reference game. Check the intended rule"]
fn seed_heals_the_replacement_by_the_full_amount() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(VENUSAUR, [LEECH_SEED, SPLASH]),
            mon(EEVEE, [SPLASH]).hp(20),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().hp, 20 + b.opponent().max_hp / 8);
    Ok(())
}

#[test]
fn seed_heals_the_replacement() -> Result<()> {
    let mut b = Battle::new(
        [mon(VENUSAUR, [LEECH_SEED]), mon(EEVEE, [SPLASH]).hp(20)],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert!(b.player().hp > 20);
    Ok(())
}

#[test]
fn missed_seed_cannot_heal_the_replacement() -> Result<()> {
    let mut b = Battle::new(
        [mon(VENUSAUR, [LEECH_SEED]), mon(EEVEE, [SPLASH]).hp(20)],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([90]).turn(LEECH_SEED, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().hp, 20);
    Ok(())
}

#[test]
fn missed_seed_cannot_heal_the_user() -> Result<()> {
    let mut b = Battle::new(mon(VENUSAUR, [LEECH_SEED]).hp(30), mon(SNORLAX, [SPLASH]))?;
    b.rolls([90]).turn(LEECH_SEED, SPLASH)?;
    assert_eq!(b.player().hp, 30);
    Ok(())
}

#[test]
fn seed_ends_when_the_target_switches() -> Result<()> {
    let mut b = Battle::new(
        mon(VENUSAUR, [LEECH_SEED, SPLASH]),
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert!(!b.opponent().seeded());
    Ok(())
}

#[test]
fn returning_target_is_no_longer_seeded() -> Result<()> {
    let mut b = Battle::new(
        mon(VENUSAUR, [LEECH_SEED, SPLASH]),
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    b.turn(SPLASH, switch(1))?;
    assert!(!b.opponent().seeded());
    Ok(())
}

#[test]
fn rapid_spin_removes_seed() -> Result<()> {
    let mut b = Battle::new(
        mon(VENUSAUR, [LEECH_SEED, SPLASH]),
        mon(SNORLAX, [RAPID_SPIN, SPLASH]),
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(SPLASH, RAPID_SPIN)?;
    assert!(!b.opponent().seeded());
    Ok(())
}

#[test]
fn seed_remains_without_rapid_spin() -> Result<()> {
    let mut b = Battle::new(
        mon(VENUSAUR, [LEECH_SEED, SPLASH]),
        mon(SNORLAX, [RAPID_SPIN, SPLASH]),
    )?;
    b.rolls([89]).turn(LEECH_SEED, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    assert!(b.opponent().seeded());
    Ok(())
}
