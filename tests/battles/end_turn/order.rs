use pc_test_suite::prelude::*;

fn weather(place: Map, hp: u16) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(EEVEE, [SPLASH]).item(item::LEFTOVERS).hp(hp),
        mon(MEW, [SPLASH]),
    )
    .map(place)
    .start()?;
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}

#[test]
fn sand_precedes_leftovers() -> Result<()> {
    let b = weather(map::RUGGED_ROAD_SOUTH, 9)?;
    b.messages()
        .assert_order(&["Eevee is buffeted", "Eevee recovered with Leftovers"]);
    assert_eq!(b.player().hp, 9);
    Ok(())
}

#[test]
fn sand_can_faint_the_holder_before_recovery() -> Result<()> {
    let b = weather(map::RUGGED_ROAD_SOUTH, 8)?;
    assert_eq!(b.state().outcome, Outcome::Lost);
    b.messages().assert_absent("recovered with Leftovers");
    Ok(())
}

#[test]
fn hail_precedes_leftovers() -> Result<()> {
    let b = weather(map::SNOWTOP_MOUNTAIN_INSIDE, 9)?;
    b.messages()
        .assert_order(&["Eevee is buffeted", "Eevee recovered with Leftovers"]);
    assert_eq!(b.player().hp, 9);
    Ok(())
}

#[test]
fn hail_can_faint_the_holder_before_recovery() -> Result<()> {
    let b = weather(map::SNOWTOP_MOUNTAIN_INSIDE, 8)?;
    assert_eq!(b.state().outcome, Outcome::Lost);
    b.messages().assert_absent("recovered with Leftovers");
    Ok(())
}

#[test]
fn leftovers_can_heal_eight_hp_in_clear_weather() -> Result<()> {
    let b = weather(map::RUGGED_ROAD_NORTH, 8)?;
    assert_eq!(b.player().hp, 16);
    b.messages().assert_absent("buffeted");
    Ok(())
}

fn seed(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH])
            .hp(25)
            .item(item::LEFTOVERS)
            .status(Status::Poison),
        mon(VENUSAUR, [LEECH_SEED]),
    )?;
    b.roll_in(100, roll).turn(SPLASH, LEECH_SEED)?;
    Ok(b)
}

#[test]
fn leftovers_precedes_leech_seed() -> Result<()> {
    let b = seed(89)?;
    b.messages()
        .assert_order(&["recovered with Leftovers", "Leech Seed saps"]);
    Ok(())
}

#[test]
fn leftovers_heals_even_if_leech_seed_misses() -> Result<()> {
    let b = seed(90)?;
    b.messages().assert_contains("recovered with Leftovers");
    b.messages().assert_absent("Leech Seed saps");
    Ok(())
}

#[test]
fn leech_seed_precedes_poison() -> Result<()> {
    let b = seed(89)?;
    b.messages()
        .assert_order(&["Leech Seed saps", "hurt by poison"]);
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn poison_still_applies_after_a_missed_seed() -> Result<()> {
    let b = seed(90)?;
    b.messages().assert_contains("hurt by poison");
    assert_eq!(b.player().hp, 17);
    Ok(())
}

fn burn(hp: u16) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn).hp(hp),
        mon(GASTLY, [CURSE]),
    )?;
    b.turn(SPLASH, CURSE)?;
    Ok(b)
}

#[test]
fn burn_precedes_curse() -> Result<()> {
    let b = burn(9)?;
    b.messages()
        .assert_order(&["hurt by its burn", "hurt by the curse"]);
    Ok(())
}

#[test]
fn a_knockout_from_burn_prevents_curse_damage() -> Result<()> {
    let b = burn(8)?;
    b.messages().assert_contains("hurt by its burn");
    b.messages().assert_absent("hurt by the curse");
    Ok(())
}

fn trap(roll: u8) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]), mon(GASTLY, [CURSE, WRAP]).level(5))?;
    b.turn(SPLASH, CURSE)?;
    b.roll_in(100, roll).turn(SPLASH, WRAP)?;
    Ok(b)
}

#[test]
fn curse_precedes_wrap() -> Result<()> {
    let b = trap(89)?;
    b.messages()
        .assert_order(&["hurt by the curse", "hurt by Wrap"]);
    Ok(())
}

#[test]
fn curse_continues_after_wrap_misses() -> Result<()> {
    let b = trap(90)?;
    b.messages().assert_contains("hurt by the curse");
    b.messages().assert_absent("hurt by Wrap");
    Ok(())
}

fn delayed(first: Move) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(MEW, [FUTURE_SIGHT, SPLASH]).level(10),
        mon(SNORLAX, [SPLASH]).item(item::LEFTOVERS),
    )
    .map(map::RUGGED_ROAD_SOUTH)
    .start()?;
    b.turn(first, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    Ok(b)
}

#[test]
fn sand_precedes_future_sight() -> Result<()> {
    let b = delayed(FUTURE_SIGHT)?;
    b.messages()
        .assert_order(&["Snorlax is buffeted", "took the Future Sight"]);
    Ok(())
}

#[test]
fn sand_continues_without_future_sight() -> Result<()> {
    let b = delayed(SPLASH)?;
    b.messages().assert_contains("Snorlax is buffeted");
    b.messages().assert_absent("took the Future Sight");
    Ok(())
}

#[test]
fn future_sight_precedes_leftovers() -> Result<()> {
    let b = delayed(FUTURE_SIGHT)?;
    b.messages()
        .assert_order(&["took the Future Sight", "recovered with Leftovers"]);
    Ok(())
}

#[test]
fn leftovers_heals_sand_damage_without_future_sight() -> Result<()> {
    let b = delayed(SPLASH)?;
    b.messages()
        .assert_order(&["Snorlax is buffeted", "recovered with Leftovers"]);
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

fn poison_order(movement: Move, first: &str, second: &str) -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [SPLASH]).status(Status::Poison),
        mon(SNORLAX, [movement])
            .ability(ability::THICK_FAT)
            .status(Status::Poison),
    )?;
    let t = b.turn(SPLASH, movement)?;
    t.messages.assert_order(&[first, second]);
    Ok(())
}

#[test]
fn the_faster_member_takes_poison_first() -> Result<()> {
    poison_order(
        SPLASH,
        "Jolteon is hurt by poison",
        "Snorlax is hurt by poison",
    )
}

#[test]
fn trick_room_reverses_poison_order() -> Result<()> {
    poison_order(
        TRICK_ROOM,
        "Snorlax is hurt by poison",
        "Jolteon is hurt by poison",
    )
}
