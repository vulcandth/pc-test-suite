//! Use the map under the trainer. An entrance can belong to a different location.
use super::*;

fn place(timing: Evolution, species: Species, location: Map, expected: Species) -> Result<()> {
    let b = level_gain(trainer(candidate(species), timing).map(location), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(
    eevee_at_ilex_forest,
    place(EEVEE, map::ILEX_FOREST, LEAFEON)
);
both_timings!(
    eevee_at_ilex_forest_azalea_gate,
    place(EEVEE, map::ILEX_FOREST_AZALEA_GATE, EEVEE)
);
both_timings!(
    eevee_at_ice_path_1f,
    place(EEVEE, map::ICE_PATH_1F, GLACEON)
);
both_timings!(
    eevee_at_ice_path_b3f,
    place(EEVEE, map::ICE_PATH_B3F, GLACEON)
);
both_timings!(eevee_at_route_29, place(EEVEE, map::ROUTE_29, EEVEE));
both_timings!(
    magneton_at_magnet_tunnel_inside,
    place(MAGNETON, map::MAGNET_TUNNEL_INSIDE, MAGNEZONE)
);
both_timings!(
    magneton_at_magnet_tunnel_east,
    place(MAGNETON, map::MAGNET_TUNNEL_EAST, MAGNETON)
);
both_timings!(
    magneton_at_magnet_tunnel_west,
    place(MAGNETON, map::MAGNET_TUNNEL_WEST, MAGNETON)
);
both_timings!(
    magneton_at_dim_cave_1f,
    place(MAGNETON, map::DIM_CAVE_1F, MAGNEZONE)
);
both_timings!(
    magneton_at_dim_cave_5f,
    place(MAGNETON, map::DIM_CAVE_5F, MAGNEZONE)
);
both_timings!(
    magneton_at_rock_tunnel_1f,
    place(MAGNETON, map::ROCK_TUNNEL_1F, MAGNETON)
);
both_timings!(
    ursaring_at_sinjoh_ruins,
    place(URSARING, map::SINJOH_RUINS, URSALUNA)
);
both_timings!(
    ursaring_at_mystri_stage,
    place(URSARING, map::MYSTRI_STAGE, URSALUNA)
);
both_timings!(
    ursaring_at_murky_swamp,
    place(URSARING, map::MURKY_SWAMP, URSARING)
);
both_timings!(
    stantler_at_rugged_road_north,
    place(STANTLER, map::RUGGED_ROAD_NORTH, WYRDEER)
);
both_timings!(
    stantler_at_rugged_road_south,
    place(STANTLER, map::RUGGED_ROAD_SOUTH, WYRDEER)
);
both_timings!(
    stantler_at_snowtop_mountain_inside,
    place(STANTLER, map::SNOWTOP_MOUNTAIN_INSIDE, WYRDEER)
);
both_timings!(
    stantler_at_snowtop_mountain_outside,
    place(STANTLER, map::SNOWTOP_MOUNTAIN_OUTSIDE, WYRDEER)
);
both_timings!(
    stantler_at_sinjoh_ruins,
    place(STANTLER, map::SINJOH_RUINS, WYRDEER)
);
both_timings!(
    stantler_at_mystri_stage,
    place(STANTLER, map::MYSTRI_STAGE, WYRDEER)
);
both_timings!(
    stantler_at_route_39_rugged_road_gate,
    place(STANTLER, map::ROUTE_39_RUGGED_ROAD_GATE, STANTLER)
);

fn mime(timing: Evolution, level: u8, place: Map, expected: Species, form: u8) -> Result<()> {
    let user = candidate(MIME_JR_).level(level - 1);
    let b = level_gain(trainer(user, timing).map(place), timing)?;
    check_species(&b, timing, expected)?;
    assert_eq!(b.party(Player, 1)?.form, form);
    Ok(())
}

both_timings!(
    ice_path_selects_the_galarian_form_below_level_30,
    mime(29, map::ICE_PATH_1F, MR__MIME, form::GALARIAN)
);
both_timings!(
    route_29_does_not_allow_mime_jr_to_evolve_below_level_30,
    mime(29, map::ROUTE_29, MIME_JR_, form::PLAIN)
);
both_timings!(
    ice_path_has_priority_at_level_30,
    mime(30, map::ICE_PATH_1F, MR__MIME, form::GALARIAN)
);
both_timings!(
    route_29_selects_the_plain_form_at_level_30,
    mime(30, map::ROUTE_29, MR__MIME, form::PLAIN)
);

fn friendship(timing: Evolution, location: Map, time: TimeOfDay, expected: Species) -> Result<()> {
    let user = candidate(EEVEE).happiness(200);
    let b = level_gain(
        trainer(user, timing).map(location).time_of_day(time),
        timing,
    )?;
    check_species(&b, timing, expected)
}

both_timings!(
    ilex_forest_has_priority_over_espeon,
    friendship(map::ILEX_FOREST, TimeOfDay::Day, LEAFEON)
);
both_timings!(
    the_gate_allows_espeon,
    friendship(map::ILEX_FOREST_AZALEA_GATE, TimeOfDay::Day, ESPEON)
);
both_timings!(
    ice_path_has_priority_over_umbreon,
    friendship(map::ICE_PATH_1F, TimeOfDay::Night, GLACEON)
);
both_timings!(
    another_cave_allows_umbreon,
    friendship(map::ROCK_TUNNEL_1F, TimeOfDay::Night, UMBREON)
);
