use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD, OVERCOAT, STURDY};

fn exposure(side: Side, user: Mon, movement: Move, action: Move, takes_damage: bool) -> Result<()> {
    let other = mon(MAMOSWINE, [movement]).ability(ability::OBLIVIOUS);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, action, movement)?;
    let before = t.before.active(side);
    let after = t.after.active(side);
    assert_eq!(t.after.weather, weather(movement));
    assert_eq!(after.underground(), action == DIG);
    assert_eq!(after.airborne(), action == FLY);
    let amount = if takes_damage {
        (before.max_hp / 16).max(1)
    } else {
        0
    };
    assert_eq!(before.hp - after.hp, amount);
    let text = if movement == HAIL {
        "buffeted by the hail!"
    } else {
        "buffeted by the sandstorm!"
    };
    assert_eq!(t.messages.contains(text), takes_damage);
    Ok(())
}

fn exposed(side: Side, user: Mon, movement: Move, takes_damage: bool) -> Result<()> {
    exposure(side, user, movement, SPLASH, takes_damage)
}

fn type_check(side: Side, species: Species, movement: Move, takes_damage: bool) -> Result<()> {
    exposed(side, mon(species, [SPLASH]), movement, takes_damage)
}

fn move_check(side: Side, movement: Move, action: Move, takes_damage: bool) -> Result<()> {
    exposure(side, mon(EEVEE, [action]), movement, action, takes_damage)
}

fn exchange(side: Side, movement: Move, donor: Mon, ability: Ability, take: bool) -> Result<()> {
    // Use Skill Swap to give an ability to a Normal type.
    let user = mon(EEVEE, [SKILL_SWAP, SPLASH]).ability(ability::ADAPTABILITY);
    let mut b = battle(side, user, donor.ability(ability))?;
    let t = play(
        &mut b,
        side,
        if take { SKILL_SWAP } else { SPLASH },
        movement,
    )?;
    let target = t.after.active(side);
    assert_eq!(
        target.ability,
        if take { ability } else { ability::ADAPTABILITY }
    );
    assert_eq!(t.after.weather, weather(movement));
    let loss = if take { 0 } else { target.max_hp / 16 };
    assert_eq!(target.max_hp - target.hp, loss);
    Ok(())
}

#[test]
fn player_sand_spares_ground() -> Result<()> {
    type_check(Player, DONPHAN, SANDSTORM, false)
}

#[test]
fn player_sand_spares_rock() -> Result<()> {
    type_check(Player, SUDOWOODO, SANDSTORM, false)
}

#[test]
fn player_sand_spares_steel_as_a_second_type() -> Result<()> {
    type_check(Player, SCIZOR, SANDSTORM, false)
}

#[test]
fn player_sand_damages_ice_as_a_second_type() -> Result<()> {
    type_check(Player, SNEASEL, SANDSTORM, true)
}

#[test]
fn player_sand_damages_normal() -> Result<()> {
    type_check(Player, EEVEE, SANDSTORM, true)
}

#[test]
fn player_minimum_sand_damage_is_one() -> Result<()> {
    exposed(Player, mon(EEVEE, [SPLASH]).level(1), SANDSTORM, true)
}

#[test]
fn player_safety_goggles_stop_sand_damage() -> Result<()> {
    exposed(
        Player,
        mon(EEVEE, [SPLASH]).item(item::SAFE_GOGGLES),
        SANDSTORM,
        false,
    )
}

#[test]
fn player_magic_guard_stops_sand_damage() -> Result<()> {
    exposed(
        Player,
        mon(CLEFAIRY, [SPLASH]).ability(MAGIC_GUARD),
        SANDSTORM,
        false,
    )
}

#[test]
fn player_cute_charm_permits_sand_damage() -> Result<()> {
    exposed(
        Player,
        mon(CLEFAIRY, [SPLASH]).ability(CUTE_CHARM),
        SANDSTORM,
        true,
    )
}

#[test]
fn player_overcoat_stops_sand_damage() -> Result<()> {
    exposed(
        Player,
        mon(PINECO, [SPLASH]).ability(OVERCOAT),
        SANDSTORM,
        false,
    )
}

#[test]
fn player_sturdy_permits_sand_damage() -> Result<()> {
    exposed(
        Player,
        mon(PINECO, [SPLASH]).ability(STURDY),
        SANDSTORM,
        true,
    )
}

#[test]
fn player_dig_avoids_sand_damage() -> Result<()> {
    move_check(Player, SANDSTORM, DIG, false)
}

#[test]
fn player_fly_allows_sand_damage() -> Result<()> {
    move_check(Player, SANDSTORM, FLY, true)
}

#[test]
fn player_protect_allows_sand_damage() -> Result<()> {
    move_check(Player, SANDSTORM, PROTECT, true)
}

#[test]
fn player_skill_swap_gives_immunity_with_sand_rush() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_RUSH,
        true,
    )
}

#[test]
fn player_no_immunity_without_transfer_of_sand_rush() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_RUSH,
        false,
    )
}

#[test]
fn player_skill_swap_gives_immunity_with_sand_veil() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_VEIL,
        true,
    )
}

#[test]
fn player_no_immunity_without_transfer_of_sand_veil() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_VEIL,
        false,
    )
}

#[test]
fn player_skill_swap_gives_immunity_with_sand_force() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(DIGLETT, [SANDSTORM]),
        ability::SAND_FORCE,
        true,
    )
}

#[test]
fn player_no_immunity_without_transfer_of_sand_force() -> Result<()> {
    exchange(
        Player,
        SANDSTORM,
        mon(DIGLETT, [SANDSTORM]),
        ability::SAND_FORCE,
        false,
    )
}

#[test]
fn player_hail_damages_ground() -> Result<()> {
    type_check(Player, DONPHAN, HAIL, true)
}

#[test]
fn player_hail_damages_rock() -> Result<()> {
    type_check(Player, SUDOWOODO, HAIL, true)
}

#[test]
fn player_hail_damages_steel_as_a_second_type() -> Result<()> {
    type_check(Player, SCIZOR, HAIL, true)
}

#[test]
fn player_hail_spares_ice_as_a_second_type() -> Result<()> {
    type_check(Player, SNEASEL, HAIL, false)
}

#[test]
fn player_hail_damages_normal() -> Result<()> {
    type_check(Player, EEVEE, HAIL, true)
}

#[test]
fn player_minimum_hail_damage_is_one() -> Result<()> {
    exposed(Player, mon(EEVEE, [SPLASH]).level(1), HAIL, true)
}

#[test]
fn player_safety_goggles_stop_hail_damage() -> Result<()> {
    exposed(
        Player,
        mon(EEVEE, [SPLASH]).item(item::SAFE_GOGGLES),
        HAIL,
        false,
    )
}

#[test]
fn player_magic_guard_stops_hail_damage() -> Result<()> {
    exposed(
        Player,
        mon(CLEFAIRY, [SPLASH]).ability(MAGIC_GUARD),
        HAIL,
        false,
    )
}

#[test]
fn player_cute_charm_permits_hail_damage() -> Result<()> {
    exposed(
        Player,
        mon(CLEFAIRY, [SPLASH]).ability(CUTE_CHARM),
        HAIL,
        true,
    )
}

#[test]
fn player_overcoat_stops_hail_damage() -> Result<()> {
    exposed(Player, mon(PINECO, [SPLASH]).ability(OVERCOAT), HAIL, false)
}

#[test]
fn player_sturdy_permits_hail_damage() -> Result<()> {
    exposed(Player, mon(PINECO, [SPLASH]).ability(STURDY), HAIL, true)
}

#[test]
fn player_dig_avoids_hail_damage() -> Result<()> {
    move_check(Player, HAIL, DIG, false)
}

#[test]
fn player_fly_allows_hail_damage() -> Result<()> {
    move_check(Player, HAIL, FLY, true)
}

#[test]
fn player_protect_allows_hail_damage() -> Result<()> {
    move_check(Player, HAIL, PROTECT, true)
}

#[test]
fn player_skill_swap_gives_immunity_with_slush_rush() -> Result<()> {
    exchange(
        Player,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SLUSH_RUSH,
        true,
    )
}

#[test]
fn player_no_immunity_without_transfer_of_slush_rush() -> Result<()> {
    exchange(
        Player,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SLUSH_RUSH,
        false,
    )
}

#[test]
fn player_skill_swap_gives_immunity_with_snow_cloak() -> Result<()> {
    exchange(
        Player,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SNOW_CLOAK,
        true,
    )
}

#[test]
fn player_no_immunity_without_transfer_of_snow_cloak() -> Result<()> {
    exchange(
        Player,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SNOW_CLOAK,
        false,
    )
}

#[test]
fn player_skill_swap_gives_immunity_with_ice_body() -> Result<()> {
    exchange(Player, HAIL, mon(SEEL, [HAIL]), ability::ICE_BODY, true)
}

#[test]
fn player_no_immunity_without_transfer_of_ice_body() -> Result<()> {
    exchange(Player, HAIL, mon(SEEL, [HAIL]), ability::ICE_BODY, false)
}

#[test]
fn opponent_sand_spares_ground() -> Result<()> {
    type_check(Opponent, DONPHAN, SANDSTORM, false)
}

#[test]
fn opponent_sand_spares_rock() -> Result<()> {
    type_check(Opponent, SUDOWOODO, SANDSTORM, false)
}

#[test]
fn opponent_sand_spares_steel_as_a_second_type() -> Result<()> {
    type_check(Opponent, SCIZOR, SANDSTORM, false)
}

#[test]
fn opponent_sand_damages_ice_as_a_second_type() -> Result<()> {
    type_check(Opponent, SNEASEL, SANDSTORM, true)
}

#[test]
fn opponent_sand_damages_normal() -> Result<()> {
    type_check(Opponent, EEVEE, SANDSTORM, true)
}

#[test]
fn opponent_minimum_sand_damage_is_one() -> Result<()> {
    exposed(Opponent, mon(EEVEE, [SPLASH]).level(1), SANDSTORM, true)
}

#[test]
fn opponent_safety_goggles_stop_sand_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(EEVEE, [SPLASH]).item(item::SAFE_GOGGLES),
        SANDSTORM,
        false,
    )
}

#[test]
fn opponent_magic_guard_stops_sand_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(CLEFAIRY, [SPLASH]).ability(MAGIC_GUARD),
        SANDSTORM,
        false,
    )
}

#[test]
fn opponent_cute_charm_permits_sand_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(CLEFAIRY, [SPLASH]).ability(CUTE_CHARM),
        SANDSTORM,
        true,
    )
}

#[test]
fn opponent_overcoat_stops_sand_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(PINECO, [SPLASH]).ability(OVERCOAT),
        SANDSTORM,
        false,
    )
}

#[test]
fn opponent_sturdy_permits_sand_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(PINECO, [SPLASH]).ability(STURDY),
        SANDSTORM,
        true,
    )
}

#[test]
fn opponent_dig_avoids_sand_damage() -> Result<()> {
    move_check(Opponent, SANDSTORM, DIG, false)
}

#[test]
fn opponent_fly_allows_sand_damage() -> Result<()> {
    move_check(Opponent, SANDSTORM, FLY, true)
}

#[test]
fn opponent_protect_allows_sand_damage() -> Result<()> {
    move_check(Opponent, SANDSTORM, PROTECT, true)
}

#[test]
fn opponent_skill_swap_gives_immunity_with_sand_rush() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_RUSH,
        true,
    )
}

#[test]
fn opponent_no_immunity_without_transfer_of_sand_rush() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_RUSH,
        false,
    )
}

#[test]
fn opponent_skill_swap_gives_immunity_with_sand_veil() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_VEIL,
        true,
    )
}

#[test]
fn opponent_no_immunity_without_transfer_of_sand_veil() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(SANDSHREW, [SANDSTORM]),
        ability::SAND_VEIL,
        false,
    )
}

#[test]
fn opponent_skill_swap_gives_immunity_with_sand_force() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(DIGLETT, [SANDSTORM]),
        ability::SAND_FORCE,
        true,
    )
}

#[test]
fn opponent_no_immunity_without_transfer_of_sand_force() -> Result<()> {
    exchange(
        Opponent,
        SANDSTORM,
        mon(DIGLETT, [SANDSTORM]),
        ability::SAND_FORCE,
        false,
    )
}

#[test]
fn opponent_hail_damages_ground() -> Result<()> {
    type_check(Opponent, DONPHAN, HAIL, true)
}

#[test]
fn opponent_hail_damages_rock() -> Result<()> {
    type_check(Opponent, SUDOWOODO, HAIL, true)
}

#[test]
fn opponent_hail_damages_steel_as_a_second_type() -> Result<()> {
    type_check(Opponent, SCIZOR, HAIL, true)
}

#[test]
fn opponent_hail_spares_ice_as_a_second_type() -> Result<()> {
    type_check(Opponent, SNEASEL, HAIL, false)
}

#[test]
fn opponent_hail_damages_normal() -> Result<()> {
    type_check(Opponent, EEVEE, HAIL, true)
}

#[test]
fn opponent_minimum_hail_damage_is_one() -> Result<()> {
    exposed(Opponent, mon(EEVEE, [SPLASH]).level(1), HAIL, true)
}

#[test]
fn opponent_safety_goggles_stop_hail_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(EEVEE, [SPLASH]).item(item::SAFE_GOGGLES),
        HAIL,
        false,
    )
}

#[test]
fn opponent_magic_guard_stops_hail_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(CLEFAIRY, [SPLASH]).ability(MAGIC_GUARD),
        HAIL,
        false,
    )
}

#[test]
fn opponent_cute_charm_permits_hail_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(CLEFAIRY, [SPLASH]).ability(CUTE_CHARM),
        HAIL,
        true,
    )
}

#[test]
fn opponent_overcoat_stops_hail_damage() -> Result<()> {
    exposed(
        Opponent,
        mon(PINECO, [SPLASH]).ability(OVERCOAT),
        HAIL,
        false,
    )
}

#[test]
fn opponent_sturdy_permits_hail_damage() -> Result<()> {
    exposed(Opponent, mon(PINECO, [SPLASH]).ability(STURDY), HAIL, true)
}

#[test]
fn opponent_dig_avoids_hail_damage() -> Result<()> {
    move_check(Opponent, HAIL, DIG, false)
}

#[test]
fn opponent_fly_allows_hail_damage() -> Result<()> {
    move_check(Opponent, HAIL, FLY, true)
}

#[test]
fn opponent_protect_allows_hail_damage() -> Result<()> {
    move_check(Opponent, HAIL, PROTECT, true)
}

#[test]
fn opponent_skill_swap_gives_immunity_with_slush_rush() -> Result<()> {
    exchange(
        Opponent,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SLUSH_RUSH,
        true,
    )
}

#[test]
fn opponent_no_immunity_without_transfer_of_slush_rush() -> Result<()> {
    exchange(
        Opponent,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SLUSH_RUSH,
        false,
    )
}

#[test]
fn opponent_skill_swap_gives_immunity_with_snow_cloak() -> Result<()> {
    exchange(
        Opponent,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SNOW_CLOAK,
        true,
    )
}

#[test]
fn opponent_no_immunity_without_transfer_of_snow_cloak() -> Result<()> {
    exchange(
        Opponent,
        HAIL,
        mon(SANDSHREW, [HAIL]).form(form::ALOLAN),
        ability::SNOW_CLOAK,
        false,
    )
}

#[test]
fn opponent_skill_swap_gives_immunity_with_ice_body() -> Result<()> {
    exchange(Opponent, HAIL, mon(SEEL, [HAIL]), ability::ICE_BODY, true)
}

#[test]
fn opponent_no_immunity_without_transfer_of_ice_body() -> Result<()> {
    exchange(Opponent, HAIL, mon(SEEL, [HAIL]), ability::ICE_BODY, false)
}
