use super::*;
use ability::{MEGA_SOL, OVERGROW};

fn growth(side: Side, setup: Move, ability: Ability, stat: Stat, count: i8) -> Result<()> {
    let user = mon(MEGANIUM, [GROWTH, SPLASH]).ability(ability);
    let mut b = battle(side, user, observer(MEW, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, GROWTH, SPLASH)?;
    assert_eq!(t.after.weather, weather(setup));
    assert_eq!(t.after.active(side).stage(stat), count);
    Ok(())
}

fn heal(side: Side, setup: Move, ability: Ability, restored: u16) -> Result<()> {
    let user = mon(MEGANIUM, [HEALINGLIGHT, SPLASH])
        .ability(ability)
        .dvs([4; 6])
        .hp(30);
    let mut b = battle(side, user, observer(MEW, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, HEALINGLIGHT, SPLASH)?;
    let subject = t.before.active(side);
    assert_eq!(subject.max_hp, 144);
    assert_eq!(t.before_residual.active(side).hp - subject.hp, restored);
    Ok(())
}

fn attack(
    side: Side,
    setup: Move,
    ability: Ability,
    target: Species,
    movement: Move,
    expected: u16,
) -> Result<()> {
    let user = mon(MEGANIUM, [movement, SPLASH]).ability(ability);
    let mut other = observer(target, setup);
    if target == GLACEON {
        other = other.ability(ability::ICE_BODY);
    }
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, setup)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.weather, weather(setup));
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

fn beam(side: Side, setup: Move, ability: Ability, immediate: bool) -> Result<()> {
    let user = mon(MEGANIUM, [SOLAR_BEAM, SPLASH]).ability(ability);
    let mut b = battle(side, user, observer(MEW, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    if immediate {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = play(&mut b, side, SOLAR_BEAM, SPLASH)?;
    assert_eq!(t.after.weather, weather(setup));
    assert_eq!(t.after.active(side).charging(), !immediate);
    if immediate {
        assert_eq!(t.hits[0].damage(), 76);
    } else {
        assert!(t.hits.is_empty());
    }
    Ok(())
}

fn evasion(side: Side, setup: Move, ability: Ability, expected: Status) -> Result<()> {
    let target = if setup == HAIL {
        observer(SANDSHREW, setup)
            .form(form::ALOLAN)
            .ability(ability::SNOW_CLOAK)
    } else {
        observer(SANDSHREW, setup).ability(ability::SAND_VEIL)
    };
    let user = mon(MEGANIUM, [GLARE, SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, SPLASH, setup)?;
    b.accuracy_roll(side, 85);
    let t = play(&mut b, side, GLARE, SPLASH)?;
    assert_eq!(t.after.active(side.other()).status, expected);
    Ok(())
}

fn opposing_move(side: Side, ability: Ability, field: Move, expected: i8) -> Result<()> {
    let user = observer(MEGANIUM, field).ability(ability);
    let mut b = battle(side, user, mon(BULBASAUR, [SPLASH, GROWTH]))?;
    play(&mut b, side, field, SPLASH)?;
    let t = play(&mut b, side, SPLASH, GROWTH)?;
    assert_eq!(t.after.active(side.other()).stage(Attack), expected);
    Ok(())
}

#[test]
fn player_mega_sol_growth_attack_in_rain() -> Result<()> {
    growth(Player, RAIN_DANCE, MEGA_SOL, Attack, 2)
}

#[test]
fn player_mega_sol_growth_attack_in_clear_weather() -> Result<()> {
    growth(Player, SPLASH, MEGA_SOL, Attack, 2)
}

#[test]
fn player_mega_sol_growth_attack_in_sun() -> Result<()> {
    growth(Player, SUNNY_DAY, MEGA_SOL, Attack, 2)
}

#[test]
fn player_mega_sol_growth_special_attack_in_rain() -> Result<()> {
    growth(Player, RAIN_DANCE, MEGA_SOL, SpAttack, 2)
}

#[test]
fn player_mega_sol_growth_special_attack_in_clear_weather() -> Result<()> {
    growth(Player, SPLASH, MEGA_SOL, SpAttack, 2)
}

#[test]
fn player_mega_sol_growth_special_attack_in_sun() -> Result<()> {
    growth(Player, SUNNY_DAY, MEGA_SOL, SpAttack, 2)
}

#[test]
fn player_mega_sol_healinglight_in_rain() -> Result<()> {
    heal(Player, RAIN_DANCE, MEGA_SOL, 96)
}

#[test]
fn player_mega_sol_healinglight_in_clear_weather() -> Result<()> {
    heal(Player, SPLASH, MEGA_SOL, 96)
}

#[test]
fn player_mega_sol_healinglight_in_sun() -> Result<()> {
    heal(Player, SUNNY_DAY, MEGA_SOL, 96)
}

#[test]
fn player_mega_sol_healinglight_in_sand() -> Result<()> {
    heal(Player, SANDSTORM, MEGA_SOL, 96)
}

#[test]
fn player_mega_sol_healinglight_in_hail() -> Result<()> {
    heal(Player, HAIL, MEGA_SOL, 96)
}

#[test]
fn player_mega_sol_solar_beam_in_sun() -> Result<()> {
    beam(Player, SUNNY_DAY, MEGA_SOL, true)
}

#[test]
fn player_mega_sol_solar_beam_in_rain() -> Result<()> {
    beam(Player, RAIN_DANCE, MEGA_SOL, true)
}

#[test]
fn player_mega_sol_solar_beam_in_sand() -> Result<()> {
    beam(Player, SANDSTORM, MEGA_SOL, true)
}

#[test]
fn player_mega_sol_solar_beam_in_hail() -> Result<()> {
    beam(Player, HAIL, MEGA_SOL, true)
}

#[test]
fn player_mega_sol_ember_in_rain() -> Result<()> {
    attack(Player, RAIN_DANCE, MEGA_SOL, MEW, EMBER, 27)
}

#[test]
fn player_mega_sol_water_gun_in_rain() -> Result<()> {
    attack(Player, RAIN_DANCE, MEGA_SOL, MEW, WATER_GUN, 9)
}

#[test]
fn player_mega_sol_dragon_pulse_against_rock_in_sand() -> Result<()> {
    attack(Player, SANDSTORM, MEGA_SOL, SUDOWOODO, DRAGON_PULSE, 44)
}

#[test]
fn player_mega_sol_dragon_claw_against_ice_in_hail() -> Result<()> {
    attack(Player, HAIL, MEGA_SOL, GLACEON, DRAGON_CLAW, 29)
}

#[test]
fn player_mega_sol_glare_against_sand_veil() -> Result<()> {
    evasion(Player, SANDSTORM, MEGA_SOL, Status::Paralysis)
}

#[test]
fn player_mega_sol_glare_against_snow_cloak() -> Result<()> {
    evasion(Player, HAIL, MEGA_SOL, Status::Paralysis)
}

#[test]
fn player_mega_sol_opposing_growth_in_rain() -> Result<()> {
    opposing_move(Player, MEGA_SOL, RAIN_DANCE, 1)
}

#[test]
fn player_mega_sol_opposing_growth_in_sun() -> Result<()> {
    opposing_move(Player, MEGA_SOL, SUNNY_DAY, 2)
}

#[test]
fn player_overgrow_growth_attack_in_rain() -> Result<()> {
    growth(Player, RAIN_DANCE, OVERGROW, Attack, 1)
}

#[test]
fn player_overgrow_growth_attack_in_clear_weather() -> Result<()> {
    growth(Player, SPLASH, OVERGROW, Attack, 1)
}

#[test]
fn player_overgrow_growth_attack_in_sun() -> Result<()> {
    growth(Player, SUNNY_DAY, OVERGROW, Attack, 2)
}

#[test]
fn player_overgrow_growth_special_attack_in_rain() -> Result<()> {
    growth(Player, RAIN_DANCE, OVERGROW, SpAttack, 1)
}

#[test]
fn player_overgrow_growth_special_attack_in_clear_weather() -> Result<()> {
    growth(Player, SPLASH, OVERGROW, SpAttack, 1)
}

#[test]
fn player_overgrow_growth_special_attack_in_sun() -> Result<()> {
    growth(Player, SUNNY_DAY, OVERGROW, SpAttack, 2)
}

#[test]
fn player_overgrow_healinglight_in_rain() -> Result<()> {
    heal(Player, RAIN_DANCE, OVERGROW, 36)
}

#[test]
fn player_overgrow_healinglight_in_clear_weather() -> Result<()> {
    heal(Player, SPLASH, OVERGROW, 72)
}

#[test]
fn player_overgrow_healinglight_in_sun() -> Result<()> {
    heal(Player, SUNNY_DAY, OVERGROW, 96)
}

#[test]
fn player_overgrow_healinglight_in_sand() -> Result<()> {
    heal(Player, SANDSTORM, OVERGROW, 36)
}

#[test]
fn player_overgrow_healinglight_in_hail() -> Result<()> {
    heal(Player, HAIL, OVERGROW, 36)
}

#[test]
fn player_overgrow_solar_beam_in_sun() -> Result<()> {
    beam(Player, SUNNY_DAY, OVERGROW, true)
}

#[test]
fn player_overgrow_solar_beam_in_rain() -> Result<()> {
    beam(Player, RAIN_DANCE, OVERGROW, false)
}

#[test]
fn player_overgrow_solar_beam_in_sand() -> Result<()> {
    beam(Player, SANDSTORM, OVERGROW, false)
}

#[test]
fn player_overgrow_solar_beam_in_hail() -> Result<()> {
    beam(Player, HAIL, OVERGROW, false)
}

#[test]
fn player_overgrow_ember_in_rain() -> Result<()> {
    attack(Player, RAIN_DANCE, OVERGROW, MEW, EMBER, 9)
}

#[test]
fn player_overgrow_water_gun_in_rain() -> Result<()> {
    attack(Player, RAIN_DANCE, OVERGROW, MEW, WATER_GUN, 27)
}

#[test]
fn player_overgrow_dragon_pulse_against_rock_in_sand() -> Result<()> {
    attack(Player, SANDSTORM, OVERGROW, SUDOWOODO, DRAGON_PULSE, 30)
}

#[test]
fn player_overgrow_dragon_claw_against_ice_in_hail() -> Result<()> {
    attack(Player, HAIL, OVERGROW, GLACEON, DRAGON_CLAW, 20)
}

#[test]
fn player_overgrow_glare_against_sand_veil() -> Result<()> {
    evasion(Player, SANDSTORM, OVERGROW, Status::Healthy)
}

#[test]
fn player_overgrow_glare_against_snow_cloak() -> Result<()> {
    evasion(Player, HAIL, OVERGROW, Status::Healthy)
}

#[test]
fn player_overgrow_opposing_growth_in_rain() -> Result<()> {
    opposing_move(Player, OVERGROW, RAIN_DANCE, 1)
}

#[test]
fn player_overgrow_opposing_growth_in_sun() -> Result<()> {
    opposing_move(Player, OVERGROW, SUNNY_DAY, 2)
}

#[test]
fn opponent_mega_sol_growth_attack_in_rain() -> Result<()> {
    growth(Opponent, RAIN_DANCE, MEGA_SOL, Attack, 2)
}

#[test]
fn opponent_mega_sol_growth_attack_in_clear_weather() -> Result<()> {
    growth(Opponent, SPLASH, MEGA_SOL, Attack, 2)
}

#[test]
fn opponent_mega_sol_growth_attack_in_sun() -> Result<()> {
    growth(Opponent, SUNNY_DAY, MEGA_SOL, Attack, 2)
}

#[test]
fn opponent_mega_sol_growth_special_attack_in_rain() -> Result<()> {
    growth(Opponent, RAIN_DANCE, MEGA_SOL, SpAttack, 2)
}

#[test]
fn opponent_mega_sol_growth_special_attack_in_clear_weather() -> Result<()> {
    growth(Opponent, SPLASH, MEGA_SOL, SpAttack, 2)
}

#[test]
fn opponent_mega_sol_growth_special_attack_in_sun() -> Result<()> {
    growth(Opponent, SUNNY_DAY, MEGA_SOL, SpAttack, 2)
}

#[test]
fn opponent_mega_sol_healinglight_in_rain() -> Result<()> {
    heal(Opponent, RAIN_DANCE, MEGA_SOL, 96)
}

#[test]
fn opponent_mega_sol_healinglight_in_clear_weather() -> Result<()> {
    heal(Opponent, SPLASH, MEGA_SOL, 96)
}

#[test]
fn opponent_mega_sol_healinglight_in_sun() -> Result<()> {
    heal(Opponent, SUNNY_DAY, MEGA_SOL, 96)
}

#[test]
fn opponent_mega_sol_healinglight_in_sand() -> Result<()> {
    heal(Opponent, SANDSTORM, MEGA_SOL, 96)
}

#[test]
fn opponent_mega_sol_healinglight_in_hail() -> Result<()> {
    heal(Opponent, HAIL, MEGA_SOL, 96)
}

#[test]
fn opponent_mega_sol_solar_beam_in_sun() -> Result<()> {
    beam(Opponent, SUNNY_DAY, MEGA_SOL, true)
}

#[test]
fn opponent_mega_sol_solar_beam_in_rain() -> Result<()> {
    beam(Opponent, RAIN_DANCE, MEGA_SOL, true)
}

#[test]
fn opponent_mega_sol_solar_beam_in_sand() -> Result<()> {
    beam(Opponent, SANDSTORM, MEGA_SOL, true)
}

#[test]
fn opponent_mega_sol_solar_beam_in_hail() -> Result<()> {
    beam(Opponent, HAIL, MEGA_SOL, true)
}

#[test]
fn opponent_mega_sol_ember_in_rain() -> Result<()> {
    attack(Opponent, RAIN_DANCE, MEGA_SOL, MEW, EMBER, 27)
}

#[test]
fn opponent_mega_sol_water_gun_in_rain() -> Result<()> {
    attack(Opponent, RAIN_DANCE, MEGA_SOL, MEW, WATER_GUN, 9)
}

#[test]
fn opponent_mega_sol_dragon_pulse_against_rock_in_sand() -> Result<()> {
    attack(Opponent, SANDSTORM, MEGA_SOL, SUDOWOODO, DRAGON_PULSE, 44)
}

#[test]
fn opponent_mega_sol_dragon_claw_against_ice_in_hail() -> Result<()> {
    attack(Opponent, HAIL, MEGA_SOL, GLACEON, DRAGON_CLAW, 29)
}

#[test]
fn opponent_mega_sol_glare_against_sand_veil() -> Result<()> {
    evasion(Opponent, SANDSTORM, MEGA_SOL, Status::Paralysis)
}

#[test]
fn opponent_mega_sol_glare_against_snow_cloak() -> Result<()> {
    evasion(Opponent, HAIL, MEGA_SOL, Status::Paralysis)
}

#[test]
fn opponent_mega_sol_opposing_growth_in_rain() -> Result<()> {
    opposing_move(Opponent, MEGA_SOL, RAIN_DANCE, 1)
}

#[test]
fn opponent_mega_sol_opposing_growth_in_sun() -> Result<()> {
    opposing_move(Opponent, MEGA_SOL, SUNNY_DAY, 2)
}

#[test]
fn opponent_overgrow_growth_attack_in_rain() -> Result<()> {
    growth(Opponent, RAIN_DANCE, OVERGROW, Attack, 1)
}

#[test]
fn opponent_overgrow_growth_attack_in_clear_weather() -> Result<()> {
    growth(Opponent, SPLASH, OVERGROW, Attack, 1)
}

#[test]
fn opponent_overgrow_growth_attack_in_sun() -> Result<()> {
    growth(Opponent, SUNNY_DAY, OVERGROW, Attack, 2)
}

#[test]
fn opponent_overgrow_growth_special_attack_in_rain() -> Result<()> {
    growth(Opponent, RAIN_DANCE, OVERGROW, SpAttack, 1)
}

#[test]
fn opponent_overgrow_growth_special_attack_in_clear_weather() -> Result<()> {
    growth(Opponent, SPLASH, OVERGROW, SpAttack, 1)
}

#[test]
fn opponent_overgrow_growth_special_attack_in_sun() -> Result<()> {
    growth(Opponent, SUNNY_DAY, OVERGROW, SpAttack, 2)
}

#[test]
fn opponent_overgrow_healinglight_in_rain() -> Result<()> {
    heal(Opponent, RAIN_DANCE, OVERGROW, 36)
}

#[test]
fn opponent_overgrow_healinglight_in_clear_weather() -> Result<()> {
    heal(Opponent, SPLASH, OVERGROW, 72)
}

#[test]
fn opponent_overgrow_healinglight_in_sun() -> Result<()> {
    heal(Opponent, SUNNY_DAY, OVERGROW, 96)
}

#[test]
fn opponent_overgrow_healinglight_in_sand() -> Result<()> {
    heal(Opponent, SANDSTORM, OVERGROW, 36)
}

#[test]
fn opponent_overgrow_healinglight_in_hail() -> Result<()> {
    heal(Opponent, HAIL, OVERGROW, 36)
}

#[test]
fn opponent_overgrow_solar_beam_in_sun() -> Result<()> {
    beam(Opponent, SUNNY_DAY, OVERGROW, true)
}

#[test]
fn opponent_overgrow_solar_beam_in_rain() -> Result<()> {
    beam(Opponent, RAIN_DANCE, OVERGROW, false)
}

#[test]
fn opponent_overgrow_solar_beam_in_sand() -> Result<()> {
    beam(Opponent, SANDSTORM, OVERGROW, false)
}

#[test]
fn opponent_overgrow_solar_beam_in_hail() -> Result<()> {
    beam(Opponent, HAIL, OVERGROW, false)
}

#[test]
fn opponent_overgrow_ember_in_rain() -> Result<()> {
    attack(Opponent, RAIN_DANCE, OVERGROW, MEW, EMBER, 9)
}

#[test]
fn opponent_overgrow_water_gun_in_rain() -> Result<()> {
    attack(Opponent, RAIN_DANCE, OVERGROW, MEW, WATER_GUN, 27)
}

#[test]
fn opponent_overgrow_dragon_pulse_against_rock_in_sand() -> Result<()> {
    attack(Opponent, SANDSTORM, OVERGROW, SUDOWOODO, DRAGON_PULSE, 30)
}

#[test]
fn opponent_overgrow_dragon_claw_against_ice_in_hail() -> Result<()> {
    attack(Opponent, HAIL, OVERGROW, GLACEON, DRAGON_CLAW, 20)
}

#[test]
fn opponent_overgrow_glare_against_sand_veil() -> Result<()> {
    evasion(Opponent, SANDSTORM, OVERGROW, Status::Healthy)
}

#[test]
fn opponent_overgrow_glare_against_snow_cloak() -> Result<()> {
    evasion(Opponent, HAIL, OVERGROW, Status::Healthy)
}

#[test]
fn opponent_overgrow_opposing_growth_in_rain() -> Result<()> {
    opposing_move(Opponent, OVERGROW, RAIN_DANCE, 1)
}

#[test]
fn opponent_overgrow_opposing_growth_in_sun() -> Result<()> {
    opposing_move(Opponent, OVERGROW, SUNNY_DAY, 2)
}
