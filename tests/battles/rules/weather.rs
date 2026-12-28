use Weather::*;
use Weekday::*;
use pc_test_suite::prelude::*;

fn team() -> Mon {
    mon(EEVEE, [SPLASH, SUNNY_DAY, RAIN_DANCE])
}
fn foe() -> Mon {
    mon(MAGIKARP, [SPLASH])
}

fn entry(place: Map, day: Weekday, expected: Weather) -> Result<()> {
    let b = Battle::builder(team(), foe())
        .map(place)
        .weekday(day)
        .start()?;
    assert_eq!(b.state().weather, expected);
    Ok(())
}

#[test]
fn rugged_road_south_starts_sand() -> Result<()> {
    entry(map::RUGGED_ROAD_SOUTH, Sunday, Sandstorm)
}

#[test]
fn rugged_road_north_stays_clear() -> Result<()> {
    entry(map::RUGGED_ROAD_NORTH, Sunday, Clear)
}

#[test]
fn snowtop_inside_starts_hail() -> Result<()> {
    entry(map::SNOWTOP_MOUNTAIN_INSIDE, Sunday, Hail)
}

#[test]
fn snowtop_outside_stays_clear() -> Result<()> {
    entry(map::SNOWTOP_MOUNTAIN_OUTSIDE, Sunday, Clear)
}

#[test]
fn mt_silver_peak_starts_hail() -> Result<()> {
    entry(map::SILVER_CAVE_ROOM_3, Sunday, Hail)
}

#[test]
fn mt_silver_lower_room_stays_clear() -> Result<()> {
    entry(map::SILVER_CAVE_ROOM_2, Sunday, Clear)
}

#[test]
fn stormy_beach_starts_rain() -> Result<()> {
    entry(map::STORMY_BEACH, Sunday, Rain)
}

#[test]
fn new_bark_town_stays_clear() -> Result<()> {
    entry(map::NEW_BARK_TOWN, Sunday, Clear)
}

#[test]
fn route_33_rain_on_sunday() -> Result<()> {
    entry(map::ROUTE_33, Sunday, Rain)
}

#[test]
fn lake_of_rage_clear_on_sunday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Sunday, Clear)
}

#[test]
fn route_33_clear_on_monday() -> Result<()> {
    entry(map::ROUTE_33, Monday, Clear)
}

#[test]
fn lake_of_rage_rain_on_monday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Monday, Rain)
}

#[test]
fn route_33_rain_on_tuesday() -> Result<()> {
    entry(map::ROUTE_33, Tuesday, Rain)
}

#[test]
fn lake_of_rage_clear_on_tuesday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Tuesday, Clear)
}

#[test]
fn route_33_clear_on_wednesday() -> Result<()> {
    entry(map::ROUTE_33, Wednesday, Clear)
}

#[test]
fn lake_of_rage_rain_on_wednesday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Wednesday, Rain)
}

#[test]
fn route_33_rain_on_thursday() -> Result<()> {
    entry(map::ROUTE_33, Thursday, Rain)
}

#[test]
fn lake_of_rage_clear_on_thursday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Thursday, Clear)
}

#[test]
fn route_33_clear_on_friday() -> Result<()> {
    entry(map::ROUTE_33, Friday, Clear)
}

#[test]
fn lake_of_rage_rain_on_friday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Friday, Rain)
}

#[test]
fn route_33_rain_on_saturday() -> Result<()> {
    entry(map::ROUTE_33, Saturday, Rain)
}

#[test]
fn lake_of_rage_clear_on_saturday() -> Result<()> {
    entry(map::LAKE_OF_RAGE, Saturday, Clear)
}

fn report(place: Map, forecast: Forecast, expected: Weather) -> Result<()> {
    let b = Battle::builder(team(), foe())
        .map(place)
        .forecast(forecast)
        .start()?;
    assert_eq!(b.state().weather, expected);
    Ok(())
}

#[test]
fn overcast_without_rain_stays_clear() -> Result<()> {
    report(map::ROUTE_29, Forecast::Overcast, Clear)
}

#[test]
fn rain_in_the_report_starts_rain() -> Result<()> {
    report(map::ROUTE_29, Forecast::Rain, Rain)
}

#[test]
fn a_thunderstorm_in_the_report_starts_rain() -> Result<()> {
    report(map::ROUTE_29, Forecast::Thunderstorm, Rain)
}

#[test]
fn local_hail_has_priority_over_a_rain_report() -> Result<()> {
    report(map::SNOWTOP_MOUNTAIN_INSIDE, Forecast::Rain, Hail)
}

#[test]
fn local_sand_has_priority_over_a_rain_report() -> Result<()> {
    report(map::RUGGED_ROAD_SOUTH, Forecast::Rain, Sandstorm)
}

#[test]
fn a_rain_report_can_change_the_north_side() -> Result<()> {
    report(map::RUGGED_ROAD_NORTH, Forecast::Rain, Rain)
}

fn message(place: Map, expected: &str, present: bool) -> Result<()> {
    let b = Battle::builder(team(), foe()).map(place).start()?;
    if present {
        b.messages().assert_contains(expected);
    } else {
        b.messages().assert_absent(expected);
    }
    Ok(())
}

#[test]
fn sandstorm_message_at_entry() -> Result<()> {
    message(map::RUGGED_ROAD_SOUTH, "A sandstorm brewed!", true)
}

#[test]
fn no_sandstorm_message_in_clear_weather() -> Result<()> {
    message(map::RUGGED_ROAD_NORTH, "A sandstorm brewed!", false)
}

#[test]
fn hail_message_at_entry() -> Result<()> {
    message(map::SNOWTOP_MOUNTAIN_INSIDE, "It started to hail!", true)
}

#[test]
fn no_hail_message_in_clear_weather() -> Result<()> {
    message(map::SNOWTOP_MOUNTAIN_OUTSIDE, "It started to hail!", false)
}

#[test]
fn rain_message_at_entry() -> Result<()> {
    message(map::ROUTE_33, "It started to rain!", true)
}

#[test]
fn no_rain_message_in_clear_weather() -> Result<()> {
    message(map::ROUTE_29, "It started to rain!", false)
}

fn damage(place: Map, mon: Mon, hurt: bool) -> Result<()> {
    let mut b = Battle::builder(mon, foe()).map(place).start()?;
    b.turn(SPLASH, SPLASH)?;
    let hp = b.player().max_hp;
    assert_eq!(hp - b.player().hp, if hurt { hp / 16 } else { 0 });
    Ok(())
}

#[test]
fn hail_costs_one_sixteenth() -> Result<()> {
    damage(map::SNOWTOP_MOUNTAIN_INSIDE, team(), true)
}

#[test]
fn ice_avoids_hail_damage() -> Result<()> {
    damage(map::SNOWTOP_MOUNTAIN_INSIDE, mon(GLACEON, [SPLASH]), false)
}

#[test]
fn sand_costs_one_sixteenth() -> Result<()> {
    damage(map::RUGGED_ROAD_SOUTH, team(), true)
}

#[test]
fn rock_avoids_sand_damage() -> Result<()> {
    damage(map::RUGGED_ROAD_SOUTH, mon(SUDOWOODO, [SPLASH]), false)
}

#[test]
fn rain_costs_no_hp() -> Result<()> {
    damage(map::ROUTE_33, team(), false)
}

#[test]
fn no_damage_without_weather() -> Result<()> {
    damage(map::ROUTE_29, team(), false)
}

#[test]
fn cloud_nine_suppresses_hail() -> Result<()> {
    damage(
        map::SNOWTOP_MOUNTAIN_INSIDE,
        mon(GOLDUCK, [SPLASH]).ability(ability::CLOUD_NINE),
        false,
    )
}

#[test]
fn damp_does_not_suppress_hail() -> Result<()> {
    damage(
        map::SNOWTOP_MOUNTAIN_INSIDE,
        mon(GOLDUCK, [SPLASH]).ability(ability::DAMP),
        true,
    )
}

#[test]
fn goggles_prevent_map_sand_damage() -> Result<()> {
    damage(
        map::RUGGED_ROAD_SOUTH,
        team().item(item::SAFE_GOGGLES),
        false,
    )
}

#[test]
fn goggles_prevent_map_hail_damage() -> Result<()> {
    damage(
        map::SNOWTOP_MOUNTAIN_INSIDE,
        team().item(item::SAFE_GOGGLES),
        false,
    )
}

fn order(day: Weekday, first: Side) -> Result<()> {
    let mut b = Battle::builder(foe().ability(ability::SWIFT_SWIM), mon(JOLTEON, [SPLASH]))
        .map(map::ROUTE_33)
        .weekday(day)
        .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, first);
    Ok(())
}

#[test]
fn swift_swim_acts_first_in_map_rain() -> Result<()> {
    order(Sunday, Player)
}

#[test]
fn swift_swim_acts_last_on_a_clear_day() -> Result<()> {
    order(Monday, Opponent)
}

#[test]
fn map_rain_outlasts_five_turns() -> Result<()> {
    let mut b = Battle::builder(team(), foe()).map(map::ROUTE_33).start()?;
    for _ in 0..5 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Rain);
    Ok(())
}

#[test]
fn rain_dance_expires_after_five_turns() -> Result<()> {
    let mut b = Battle::builder(team(), foe()).map(map::ROUTE_29).start()?;
    b.turn(RAIN_DANCE, SPLASH)?;
    for _ in 1..5 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Clear);
    Ok(())
}

#[test]
fn sunny_day_can_replace_map_rain() -> Result<()> {
    let mut b = Battle::builder(team(), foe()).map(map::ROUTE_33).start()?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather, Sun);
    Ok(())
}

#[test]
fn rain_dance_does_not_shorten_map_rain() -> Result<()> {
    let mut b = Battle::builder(team(), foe()).map(map::ROUTE_33).start()?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather_turns, 255);
    Ok(())
}

#[test]
fn a_wild_battle_uses_map_weather() -> Result<()> {
    let b = Battle::builder(team(), foe())
        .wild()
        .map(map::ROUTE_33)
        .start()?;
    assert_eq!(b.state().weather, Rain);
    Ok(())
}

#[test]
fn a_wild_cave_blocks_a_rain_report() -> Result<()> {
    let b = Battle::builder(team(), foe())
        .wild()
        .map(map::SILVER_CAVE_ROOM_2)
        .forecast(Forecast::Rain)
        .start()?;
    assert_eq!(b.state().weather, Clear);
    Ok(())
}

#[test]
fn a_wild_route_allows_a_rain_report() -> Result<()> {
    let b = Battle::builder(team(), foe())
        .wild()
        .map(map::ROUTE_29)
        .forecast(Forecast::Rain)
        .start()?;
    assert_eq!(b.state().weather, Rain);
    Ok(())
}

#[test]
fn a_trainer_in_a_cave_has_no_rain_from_a_report() -> Result<()> {
    report(map::SILVER_CAVE_ROOM_2, Forecast::Rain, Clear)
}
