use super::*;

fn hit(
    side: Side,
    user: Mon,
    species: Species,
    movement: Move,
    setup: Move,
    expected: u16,
) -> Result<()> {
    let mut b = battle(side, user, observer(species, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    if movement == ROCK_SLIDE {
        b.accuracy_roll(side, 0);
    }
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.before.weather, weather(setup));
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

// Dugtrio has 120 Attack and 70 Special Attack. Mew has 120 in both defense stats.
// Sand Force adds 30 percent for Ground, Rock, and Steel moves.
fn sand(side: Side, movement: Move, ability: Ability, setup: Move, expected: u16) -> Result<()> {
    let user = mon(DUGTRIO, [SPLASH, movement]).ability(ability);
    hit(side, user, MEW, movement, setup, expected)
}

// Charmander has 72 Attack and 80 Special Attack. Solar Power increases Special Attack to 120.
// Eevee has 70 Defense and 85 Special Defense.
fn sun(side: Side, movement: Move, ability: Ability, setup: Move, expected: u16) -> Result<()> {
    let user = mon(CHARMANDER, [SPLASH, movement]).ability(ability);
    hit(side, user, EEVEE, movement, setup, expected)
}

#[test]
fn player_sand_force_earthquake_in_sand() -> Result<()> {
    sand(Player, EARTHQUAKE, ability::SAND_FORCE, SANDSTORM, 88)
}

#[test]
fn player_arena_trap_earthquake_in_sand() -> Result<()> {
    sand(Player, EARTHQUAKE, ability::ARENA_TRAP, SANDSTORM, 69)
}

#[test]
fn player_sand_force_earthquake_in_clear_weather() -> Result<()> {
    sand(Player, EARTHQUAKE, ability::SAND_FORCE, SPLASH, 69)
}

#[test]
fn player_sand_force_earth_power_in_sand() -> Result<()> {
    sand(Player, EARTH_POWER, ability::SAND_FORCE, SANDSTORM, 48)
}

#[test]
fn player_arena_trap_earth_power_in_sand() -> Result<()> {
    sand(Player, EARTH_POWER, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn player_sand_force_earth_power_in_clear_weather() -> Result<()> {
    sand(Player, EARTH_POWER, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn player_sand_force_rock_slide_in_sand() -> Result<()> {
    sand(Player, ROCK_SLIDE, ability::SAND_FORCE, SANDSTORM, 44)
}

#[test]
fn player_arena_trap_rock_slide_in_sand() -> Result<()> {
    sand(Player, ROCK_SLIDE, ability::ARENA_TRAP, SANDSTORM, 35)
}

#[test]
fn player_sand_force_rock_slide_in_clear_weather() -> Result<()> {
    sand(Player, ROCK_SLIDE, ability::SAND_FORCE, SPLASH, 35)
}

#[test]
fn player_sand_force_power_gem_in_sand() -> Result<()> {
    sand(Player, POWER_GEM, ability::SAND_FORCE, SANDSTORM, 28)
}

#[test]
fn player_arena_trap_power_gem_in_sand() -> Result<()> {
    sand(Player, POWER_GEM, ability::ARENA_TRAP, SANDSTORM, 22)
}

#[test]
fn player_sand_force_power_gem_in_clear_weather() -> Result<()> {
    sand(Player, POWER_GEM, ability::SAND_FORCE, SPLASH, 22)
}

#[test]
fn player_sand_force_iron_head_in_sand() -> Result<()> {
    sand(Player, IRON_HEAD, ability::SAND_FORCE, SANDSTORM, 47)
}

#[test]
fn player_arena_trap_iron_head_in_sand() -> Result<()> {
    sand(Player, IRON_HEAD, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn player_sand_force_iron_head_in_clear_weather() -> Result<()> {
    sand(Player, IRON_HEAD, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn player_sand_force_flash_cannon_in_sand() -> Result<()> {
    sand(Player, FLASH_CANNON, ability::SAND_FORCE, SANDSTORM, 28)
}

#[test]
fn player_arena_trap_flash_cannon_in_sand() -> Result<()> {
    sand(Player, FLASH_CANNON, ability::ARENA_TRAP, SANDSTORM, 22)
}

#[test]
fn player_sand_force_flash_cannon_in_clear_weather() -> Result<()> {
    sand(Player, FLASH_CANNON, ability::SAND_FORCE, SPLASH, 22)
}

#[test]
fn player_sand_force_dragon_claw_in_sand() -> Result<()> {
    sand(Player, DRAGON_CLAW, ability::SAND_FORCE, SANDSTORM, 37)
}

#[test]
fn player_arena_trap_dragon_claw_in_sand() -> Result<()> {
    sand(Player, DRAGON_CLAW, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn player_sand_force_dragon_claw_in_clear_weather() -> Result<()> {
    sand(Player, DRAGON_CLAW, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn player_sand_force_dragon_pulse_in_sand() -> Result<()> {
    sand(Player, DRAGON_PULSE, ability::SAND_FORCE, SANDSTORM, 23)
}

#[test]
fn player_arena_trap_dragon_pulse_in_sand() -> Result<()> {
    sand(Player, DRAGON_PULSE, ability::ARENA_TRAP, SANDSTORM, 23)
}

#[test]
fn player_sand_force_dragon_pulse_in_clear_weather() -> Result<()> {
    sand(Player, DRAGON_PULSE, ability::SAND_FORCE, SPLASH, 23)
}

#[test]
fn player_solar_power_dragon_pulse_in_sun() -> Result<()> {
    sun(Player, DRAGON_PULSE, ability::SOLAR_POWER, SUNNY_DAY, 54)
}

#[test]
fn player_blaze_dragon_pulse_in_sun() -> Result<()> {
    sun(Player, DRAGON_PULSE, ability::BLAZE, SUNNY_DAY, 37)
}

#[test]
fn player_solar_power_dragon_pulse_in_clear_weather() -> Result<()> {
    sun(Player, DRAGON_PULSE, ability::SOLAR_POWER, SPLASH, 37)
}

#[test]
fn player_solar_power_dragon_claw_in_sun() -> Result<()> {
    sun(Player, DRAGON_CLAW, ability::SOLAR_POWER, SUNNY_DAY, 38)
}

#[test]
fn player_blaze_dragon_claw_in_sun() -> Result<()> {
    sun(Player, DRAGON_CLAW, ability::BLAZE, SUNNY_DAY, 38)
}

#[test]
fn player_solar_power_dragon_claw_in_clear_weather() -> Result<()> {
    sun(Player, DRAGON_CLAW, ability::SOLAR_POWER, SPLASH, 38)
}

#[test]
fn player_solar_power_psystrike_in_sun() -> Result<()> {
    sun(Player, PSYSTRIKE, ability::SOLAR_POWER, SUNNY_DAY, 77)
}

#[test]
fn player_blaze_psystrike_in_sun() -> Result<()> {
    sun(Player, PSYSTRIKE, ability::BLAZE, SUNNY_DAY, 52)
}

#[test]
fn player_solar_power_psystrike_in_clear_weather() -> Result<()> {
    sun(Player, PSYSTRIKE, ability::SOLAR_POWER, SPLASH, 52)
}

#[test]
fn player_solar_power_ember_in_sun() -> Result<()> {
    sun(Player, EMBER, ability::SOLAR_POWER, SUNNY_DAY, 58)
}

#[test]
fn player_blaze_ember_in_sun() -> Result<()> {
    sun(Player, EMBER, ability::BLAZE, SUNNY_DAY, 40)
}

#[test]
fn player_solar_power_ember_in_clear_weather() -> Result<()> {
    sun(Player, EMBER, ability::SOLAR_POWER, SPLASH, 27)
}

#[test]
fn opponent_sand_force_earthquake_in_sand() -> Result<()> {
    sand(Opponent, EARTHQUAKE, ability::SAND_FORCE, SANDSTORM, 88)
}

#[test]
fn opponent_arena_trap_earthquake_in_sand() -> Result<()> {
    sand(Opponent, EARTHQUAKE, ability::ARENA_TRAP, SANDSTORM, 69)
}

#[test]
fn opponent_sand_force_earthquake_in_clear_weather() -> Result<()> {
    sand(Opponent, EARTHQUAKE, ability::SAND_FORCE, SPLASH, 69)
}

#[test]
fn opponent_sand_force_earth_power_in_sand() -> Result<()> {
    sand(Opponent, EARTH_POWER, ability::SAND_FORCE, SANDSTORM, 48)
}

#[test]
fn opponent_arena_trap_earth_power_in_sand() -> Result<()> {
    sand(Opponent, EARTH_POWER, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn opponent_sand_force_earth_power_in_clear_weather() -> Result<()> {
    sand(Opponent, EARTH_POWER, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn opponent_sand_force_rock_slide_in_sand() -> Result<()> {
    sand(Opponent, ROCK_SLIDE, ability::SAND_FORCE, SANDSTORM, 44)
}

#[test]
fn opponent_arena_trap_rock_slide_in_sand() -> Result<()> {
    sand(Opponent, ROCK_SLIDE, ability::ARENA_TRAP, SANDSTORM, 35)
}

#[test]
fn opponent_sand_force_rock_slide_in_clear_weather() -> Result<()> {
    sand(Opponent, ROCK_SLIDE, ability::SAND_FORCE, SPLASH, 35)
}

#[test]
fn opponent_sand_force_power_gem_in_sand() -> Result<()> {
    sand(Opponent, POWER_GEM, ability::SAND_FORCE, SANDSTORM, 28)
}

#[test]
fn opponent_arena_trap_power_gem_in_sand() -> Result<()> {
    sand(Opponent, POWER_GEM, ability::ARENA_TRAP, SANDSTORM, 22)
}

#[test]
fn opponent_sand_force_power_gem_in_clear_weather() -> Result<()> {
    sand(Opponent, POWER_GEM, ability::SAND_FORCE, SPLASH, 22)
}

#[test]
fn opponent_sand_force_iron_head_in_sand() -> Result<()> {
    sand(Opponent, IRON_HEAD, ability::SAND_FORCE, SANDSTORM, 47)
}

#[test]
fn opponent_arena_trap_iron_head_in_sand() -> Result<()> {
    sand(Opponent, IRON_HEAD, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn opponent_sand_force_iron_head_in_clear_weather() -> Result<()> {
    sand(Opponent, IRON_HEAD, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn opponent_sand_force_flash_cannon_in_sand() -> Result<()> {
    sand(Opponent, FLASH_CANNON, ability::SAND_FORCE, SANDSTORM, 28)
}

#[test]
fn opponent_arena_trap_flash_cannon_in_sand() -> Result<()> {
    sand(Opponent, FLASH_CANNON, ability::ARENA_TRAP, SANDSTORM, 22)
}

#[test]
fn opponent_sand_force_flash_cannon_in_clear_weather() -> Result<()> {
    sand(Opponent, FLASH_CANNON, ability::SAND_FORCE, SPLASH, 22)
}

#[test]
fn opponent_sand_force_dragon_claw_in_sand() -> Result<()> {
    sand(Opponent, DRAGON_CLAW, ability::SAND_FORCE, SANDSTORM, 37)
}

#[test]
fn opponent_arena_trap_dragon_claw_in_sand() -> Result<()> {
    sand(Opponent, DRAGON_CLAW, ability::ARENA_TRAP, SANDSTORM, 37)
}

#[test]
fn opponent_sand_force_dragon_claw_in_clear_weather() -> Result<()> {
    sand(Opponent, DRAGON_CLAW, ability::SAND_FORCE, SPLASH, 37)
}

#[test]
fn opponent_sand_force_dragon_pulse_in_sand() -> Result<()> {
    sand(Opponent, DRAGON_PULSE, ability::SAND_FORCE, SANDSTORM, 23)
}

#[test]
fn opponent_arena_trap_dragon_pulse_in_sand() -> Result<()> {
    sand(Opponent, DRAGON_PULSE, ability::ARENA_TRAP, SANDSTORM, 23)
}

#[test]
fn opponent_sand_force_dragon_pulse_in_clear_weather() -> Result<()> {
    sand(Opponent, DRAGON_PULSE, ability::SAND_FORCE, SPLASH, 23)
}

#[test]
fn opponent_solar_power_dragon_pulse_in_sun() -> Result<()> {
    sun(Opponent, DRAGON_PULSE, ability::SOLAR_POWER, SUNNY_DAY, 54)
}

#[test]
fn opponent_blaze_dragon_pulse_in_sun() -> Result<()> {
    sun(Opponent, DRAGON_PULSE, ability::BLAZE, SUNNY_DAY, 37)
}

#[test]
fn opponent_solar_power_dragon_pulse_in_clear_weather() -> Result<()> {
    sun(Opponent, DRAGON_PULSE, ability::SOLAR_POWER, SPLASH, 37)
}

#[test]
fn opponent_solar_power_dragon_claw_in_sun() -> Result<()> {
    sun(Opponent, DRAGON_CLAW, ability::SOLAR_POWER, SUNNY_DAY, 38)
}

#[test]
fn opponent_blaze_dragon_claw_in_sun() -> Result<()> {
    sun(Opponent, DRAGON_CLAW, ability::BLAZE, SUNNY_DAY, 38)
}

#[test]
fn opponent_solar_power_dragon_claw_in_clear_weather() -> Result<()> {
    sun(Opponent, DRAGON_CLAW, ability::SOLAR_POWER, SPLASH, 38)
}

#[test]
fn opponent_solar_power_psystrike_in_sun() -> Result<()> {
    sun(Opponent, PSYSTRIKE, ability::SOLAR_POWER, SUNNY_DAY, 77)
}

#[test]
fn opponent_blaze_psystrike_in_sun() -> Result<()> {
    sun(Opponent, PSYSTRIKE, ability::BLAZE, SUNNY_DAY, 52)
}

#[test]
fn opponent_solar_power_psystrike_in_clear_weather() -> Result<()> {
    sun(Opponent, PSYSTRIKE, ability::SOLAR_POWER, SPLASH, 52)
}

#[test]
fn opponent_solar_power_ember_in_sun() -> Result<()> {
    sun(Opponent, EMBER, ability::SOLAR_POWER, SUNNY_DAY, 58)
}

#[test]
fn opponent_blaze_ember_in_sun() -> Result<()> {
    sun(Opponent, EMBER, ability::BLAZE, SUNNY_DAY, 40)
}

#[test]
fn opponent_solar_power_ember_in_clear_weather() -> Result<()> {
    sun(Opponent, EMBER, ability::SOLAR_POWER, SPLASH, 27)
}
