use super::*;

// Raichu has 120 Attack and 120 Special Attack.
// Defense and Special Defense are 145 and 100 for Sudowoodo, 130 and 85 for Glaceon, and 70 and 85 for Eevee.
// Multiply the applicable stat by 1.5 before division. Discard the fraction.
fn defense(
    side: Side,
    species: Species,
    attack: Move,
    setup: Move,
    critical: bool,
    expected: u16,
) -> Result<()> {
    let user = mon(RAICHU, [SPLASH, attack]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, observer(species, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    b.roll_in(24, if critical { 0 } else { 23 }).roll_in(16, 15);
    let t = play(&mut b, side, attack, SPLASH)?;
    assert_eq!(t.before.weather, weather(setup));
    let hit = t.hits[0];
    assert_eq!(hit.critical, critical);
    assert_eq!(hit.damage(), expected);
    Ok(())
}

#[test]
fn player_dragon_claw_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_CLAW, SPLASH, false, 31)
}

#[test]
fn player_dragon_claw_against_sudowoodo_in_sand() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_CLAW, SANDSTORM, false, 31)
}

#[test]
fn player_dragon_claw_against_sudowoodo_in_hail() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_CLAW, HAIL, false, 31)
}

#[test]
fn player_dragon_pulse_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_PULSE, SPLASH, false, 46)
}

#[test]
fn player_critical_dragon_pulse_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_PULSE, SPLASH, true, 69)
}

#[test]
fn player_dragon_pulse_against_sudowoodo_in_sand() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_PULSE, SANDSTORM, false, 31)
}

#[test]
fn player_critical_dragon_pulse_against_sudowoodo_in_sand() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_PULSE, SANDSTORM, true, 46)
}

#[test]
fn player_dragon_pulse_against_sudowoodo_in_hail() -> Result<()> {
    defense(Player, SUDOWOODO, DRAGON_PULSE, HAIL, false, 46)
}

#[test]
fn player_psystrike_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Player, SUDOWOODO, PSYSTRIKE, SPLASH, false, 38)
}

#[test]
fn player_psystrike_against_sudowoodo_in_sand() -> Result<()> {
    defense(Player, SUDOWOODO, PSYSTRIKE, SANDSTORM, false, 38)
}

#[test]
fn player_psystrike_against_sudowoodo_in_hail() -> Result<()> {
    defense(Player, SUDOWOODO, PSYSTRIKE, HAIL, false, 38)
}

#[test]
fn player_dragon_claw_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Player, GLACEON, DRAGON_CLAW, SPLASH, false, 34)
}

#[test]
fn player_critical_dragon_claw_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Player, GLACEON, DRAGON_CLAW, SPLASH, true, 50)
}

#[test]
fn player_dragon_claw_against_glaceon_in_sand() -> Result<()> {
    defense(Player, GLACEON, DRAGON_CLAW, SANDSTORM, false, 34)
}

#[test]
fn player_dragon_claw_against_glaceon_in_hail() -> Result<()> {
    defense(Player, GLACEON, DRAGON_CLAW, HAIL, false, 23)
}

#[test]
fn player_critical_dragon_claw_against_glaceon_in_hail() -> Result<()> {
    defense(Player, GLACEON, DRAGON_CLAW, HAIL, true, 34)
}

#[test]
fn player_dragon_pulse_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Player, GLACEON, DRAGON_PULSE, SPLASH, false, 54)
}

#[test]
fn player_dragon_pulse_against_glaceon_in_sand() -> Result<()> {
    defense(Player, GLACEON, DRAGON_PULSE, SANDSTORM, false, 54)
}

#[test]
fn player_dragon_pulse_against_glaceon_in_hail() -> Result<()> {
    defense(Player, GLACEON, DRAGON_PULSE, HAIL, false, 54)
}

#[test]
fn player_psystrike_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Player, GLACEON, PSYSTRIKE, SPLASH, false, 42)
}

#[test]
fn player_critical_psystrike_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Player, GLACEON, PSYSTRIKE, SPLASH, true, 62)
}

#[test]
fn player_psystrike_against_glaceon_in_sand() -> Result<()> {
    defense(Player, GLACEON, PSYSTRIKE, SANDSTORM, false, 42)
}

#[test]
fn player_psystrike_against_glaceon_in_hail() -> Result<()> {
    defense(Player, GLACEON, PSYSTRIKE, HAIL, false, 29)
}

#[test]
fn player_critical_psystrike_against_glaceon_in_hail() -> Result<()> {
    defense(Player, GLACEON, PSYSTRIKE, HAIL, true, 42)
}

#[test]
fn player_dragon_claw_against_eevee_in_clear_weather() -> Result<()> {
    defense(Player, EEVEE, DRAGON_CLAW, SPLASH, false, 62)
}

#[test]
fn player_dragon_claw_against_eevee_in_sand() -> Result<()> {
    defense(Player, EEVEE, DRAGON_CLAW, SANDSTORM, false, 62)
}

#[test]
fn player_dragon_claw_against_eevee_in_hail() -> Result<()> {
    defense(Player, EEVEE, DRAGON_CLAW, HAIL, false, 62)
}

#[test]
fn player_dragon_pulse_against_eevee_in_clear_weather() -> Result<()> {
    defense(Player, EEVEE, DRAGON_PULSE, SPLASH, false, 54)
}

#[test]
fn player_dragon_pulse_against_eevee_in_sand() -> Result<()> {
    defense(Player, EEVEE, DRAGON_PULSE, SANDSTORM, false, 54)
}

#[test]
fn player_dragon_pulse_against_eevee_in_hail() -> Result<()> {
    defense(Player, EEVEE, DRAGON_PULSE, HAIL, false, 54)
}

#[test]
fn player_psystrike_against_eevee_in_clear_weather() -> Result<()> {
    defense(Player, EEVEE, PSYSTRIKE, SPLASH, false, 77)
}

#[test]
fn player_psystrike_against_eevee_in_sand() -> Result<()> {
    defense(Player, EEVEE, PSYSTRIKE, SANDSTORM, false, 77)
}

#[test]
fn player_psystrike_against_eevee_in_hail() -> Result<()> {
    defense(Player, EEVEE, PSYSTRIKE, HAIL, false, 77)
}

#[test]
fn opponent_dragon_claw_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_CLAW, SPLASH, false, 31)
}

#[test]
fn opponent_dragon_claw_against_sudowoodo_in_sand() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_CLAW, SANDSTORM, false, 31)
}

#[test]
fn opponent_dragon_claw_against_sudowoodo_in_hail() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_CLAW, HAIL, false, 31)
}

#[test]
fn opponent_dragon_pulse_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_PULSE, SPLASH, false, 46)
}

#[test]
fn opponent_critical_dragon_pulse_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_PULSE, SPLASH, true, 69)
}

#[test]
fn opponent_dragon_pulse_against_sudowoodo_in_sand() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_PULSE, SANDSTORM, false, 31)
}

#[test]
fn opponent_critical_dragon_pulse_against_sudowoodo_in_sand() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_PULSE, SANDSTORM, true, 46)
}

#[test]
fn opponent_dragon_pulse_against_sudowoodo_in_hail() -> Result<()> {
    defense(Opponent, SUDOWOODO, DRAGON_PULSE, HAIL, false, 46)
}

#[test]
fn opponent_psystrike_against_sudowoodo_in_clear_weather() -> Result<()> {
    defense(Opponent, SUDOWOODO, PSYSTRIKE, SPLASH, false, 38)
}

#[test]
fn opponent_psystrike_against_sudowoodo_in_sand() -> Result<()> {
    defense(Opponent, SUDOWOODO, PSYSTRIKE, SANDSTORM, false, 38)
}

#[test]
fn opponent_psystrike_against_sudowoodo_in_hail() -> Result<()> {
    defense(Opponent, SUDOWOODO, PSYSTRIKE, HAIL, false, 38)
}

#[test]
fn opponent_dragon_claw_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_CLAW, SPLASH, false, 34)
}

#[test]
fn opponent_critical_dragon_claw_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_CLAW, SPLASH, true, 50)
}

#[test]
fn opponent_dragon_claw_against_glaceon_in_sand() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_CLAW, SANDSTORM, false, 34)
}

#[test]
fn opponent_dragon_claw_against_glaceon_in_hail() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_CLAW, HAIL, false, 23)
}

#[test]
fn opponent_critical_dragon_claw_against_glaceon_in_hail() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_CLAW, HAIL, true, 34)
}

#[test]
fn opponent_dragon_pulse_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_PULSE, SPLASH, false, 54)
}

#[test]
fn opponent_dragon_pulse_against_glaceon_in_sand() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_PULSE, SANDSTORM, false, 54)
}

#[test]
fn opponent_dragon_pulse_against_glaceon_in_hail() -> Result<()> {
    defense(Opponent, GLACEON, DRAGON_PULSE, HAIL, false, 54)
}

#[test]
fn opponent_psystrike_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Opponent, GLACEON, PSYSTRIKE, SPLASH, false, 42)
}

#[test]
fn opponent_critical_psystrike_against_glaceon_in_clear_weather() -> Result<()> {
    defense(Opponent, GLACEON, PSYSTRIKE, SPLASH, true, 62)
}

#[test]
fn opponent_psystrike_against_glaceon_in_sand() -> Result<()> {
    defense(Opponent, GLACEON, PSYSTRIKE, SANDSTORM, false, 42)
}

#[test]
fn opponent_psystrike_against_glaceon_in_hail() -> Result<()> {
    defense(Opponent, GLACEON, PSYSTRIKE, HAIL, false, 29)
}

#[test]
fn opponent_critical_psystrike_against_glaceon_in_hail() -> Result<()> {
    defense(Opponent, GLACEON, PSYSTRIKE, HAIL, true, 42)
}

#[test]
fn opponent_dragon_claw_against_eevee_in_clear_weather() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_CLAW, SPLASH, false, 62)
}

#[test]
fn opponent_dragon_claw_against_eevee_in_sand() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_CLAW, SANDSTORM, false, 62)
}

#[test]
fn opponent_dragon_claw_against_eevee_in_hail() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_CLAW, HAIL, false, 62)
}

#[test]
fn opponent_dragon_pulse_against_eevee_in_clear_weather() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_PULSE, SPLASH, false, 54)
}

#[test]
fn opponent_dragon_pulse_against_eevee_in_sand() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_PULSE, SANDSTORM, false, 54)
}

#[test]
fn opponent_dragon_pulse_against_eevee_in_hail() -> Result<()> {
    defense(Opponent, EEVEE, DRAGON_PULSE, HAIL, false, 54)
}

#[test]
fn opponent_psystrike_against_eevee_in_clear_weather() -> Result<()> {
    defense(Opponent, EEVEE, PSYSTRIKE, SPLASH, false, 77)
}

#[test]
fn opponent_psystrike_against_eevee_in_sand() -> Result<()> {
    defense(Opponent, EEVEE, PSYSTRIKE, SANDSTORM, false, 77)
}

#[test]
fn opponent_psystrike_against_eevee_in_hail() -> Result<()> {
    defense(Opponent, EEVEE, PSYSTRIKE, HAIL, false, 77)
}
