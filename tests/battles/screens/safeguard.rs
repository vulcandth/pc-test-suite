use super::*;
use ability::{INFILTRATOR, INNER_FOCUS};

fn condition(side: Side, attack: Move, setup: Move, ability: Ability, applied: bool) -> Result<()> {
    let user = mon(EEVEE, [SAFEGUARD, SPLASH])
        .level(75)
        .ability(ability::ADAPTABILITY);
    let other = mon(CROBAT, [attack]).level(25).ability(ability);
    let mut b = battle(side, user, other)?;
    // Toxic always hits when the user has the Poison type.
    if attack != TOXIC {
        b.accuracy_roll(side.other(), 0);
    }
    let secondary = matches!(
        attack,
        EMBER | POISON_JAB | WATER_PULSE | ICE_BEAM | THUNDERBOLT
    );
    if secondary {
        b.roll_in(100, 0);
    }
    let t = play(&mut b, side, setup, attack)?;
    assert_eq!(t.first, side);
    if secondary {
        assert!(t.hits[0].damage() > 0);
    }
    let target = t.after.active(side);
    let actual = match attack {
        CONFUSE_RAY | SWAGGER | WATER_PULSE => target.confused(),
        SPORE | SING => matches!(target.status, Status::Sleep(_)),
        TOXIC => target.status == Status::Toxic,
        POISONPOWDER | POISON_JAB => target.status == Status::Poison,
        WILL_O_WISP | EMBER => target.status == Status::Burn,
        THUNDER_WAVE | THUNDERBOLT => target.status == Status::Paralysis,
        ICE_BEAM => target.status == Status::Freeze,
        _ => unreachable!(),
    };
    assert_eq!(actual, applied);
    if !applied {
        assert_eq!(target.status, Status::Healthy);
    }
    Ok(())
}

fn report(side: Side, ability: Ability, announced: bool) -> Result<()> {
    let user = mon(EEVEE, [SAFEGUARD]).level(75);
    let mut b = battle(side, user, mon(CROBAT, [TOXIC]).level(25).ability(ability))?;
    let t = play(&mut b, side, SAFEGUARD, TOXIC)?;
    assert_eq!(t.messages.contains("is protected by Safeguard!"), announced);
    Ok(())
}

#[test]
fn player_safeguard_blocks_the_status_from_toxic() -> Result<()> {
    condition(Player, TOXIC, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_toxic_works_without_safeguard() -> Result<()> {
    condition(Player, TOXIC, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_toxic() -> Result<()> {
    condition(Player, TOXIC, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_poisonpowder() -> Result<()> {
    condition(Player, POISONPOWDER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_poisonpowder_works_without_safeguard() -> Result<()> {
    condition(Player, POISONPOWDER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_poisonpowder() -> Result<()> {
    condition(Player, POISONPOWDER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_thunder_wave() -> Result<()> {
    condition(Player, THUNDER_WAVE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_thunder_wave_works_without_safeguard() -> Result<()> {
    condition(Player, THUNDER_WAVE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_thunder_wave() -> Result<()> {
    condition(Player, THUNDER_WAVE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_will_o_wisp() -> Result<()> {
    condition(Player, WILL_O_WISP, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_will_o_wisp_works_without_safeguard() -> Result<()> {
    condition(Player, WILL_O_WISP, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_will_o_wisp() -> Result<()> {
    condition(Player, WILL_O_WISP, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_spore() -> Result<()> {
    condition(Player, SPORE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_spore_works_without_safeguard() -> Result<()> {
    condition(Player, SPORE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_spore() -> Result<()> {
    condition(Player, SPORE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_sing() -> Result<()> {
    condition(Player, SING, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_sing_works_without_safeguard() -> Result<()> {
    condition(Player, SING, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_sing() -> Result<()> {
    condition(Player, SING, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_confuse_ray() -> Result<()> {
    condition(Player, CONFUSE_RAY, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_confuse_ray_works_without_safeguard() -> Result<()> {
    condition(Player, CONFUSE_RAY, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_confuse_ray() -> Result<()> {
    condition(Player, CONFUSE_RAY, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_swagger() -> Result<()> {
    condition(Player, SWAGGER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_swagger_works_without_safeguard() -> Result<()> {
    condition(Player, SWAGGER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_swagger() -> Result<()> {
    condition(Player, SWAGGER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_ember() -> Result<()> {
    condition(Player, EMBER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_ember_works_without_safeguard() -> Result<()> {
    condition(Player, EMBER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_ember() -> Result<()> {
    condition(Player, EMBER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_poison_jab() -> Result<()> {
    condition(Player, POISON_JAB, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_poison_jab_works_without_safeguard() -> Result<()> {
    condition(Player, POISON_JAB, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_poison_jab() -> Result<()> {
    condition(Player, POISON_JAB, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_water_pulse() -> Result<()> {
    condition(Player, WATER_PULSE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_water_pulse_works_without_safeguard() -> Result<()> {
    condition(Player, WATER_PULSE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_water_pulse() -> Result<()> {
    condition(Player, WATER_PULSE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_ice_beam() -> Result<()> {
    condition(Player, ICE_BEAM, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_ice_beam_works_without_safeguard() -> Result<()> {
    condition(Player, ICE_BEAM, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_ice_beam() -> Result<()> {
    condition(Player, ICE_BEAM, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_blocks_the_status_from_thunderbolt() -> Result<()> {
    condition(Player, THUNDERBOLT, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn player_thunderbolt_works_without_safeguard() -> Result<()> {
    condition(Player, THUNDERBOLT, SPLASH, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_bypasses_safeguard_with_thunderbolt() -> Result<()> {
    condition(Player, THUNDERBOLT, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn player_safeguard_announces_the_blocked_poison() -> Result<()> {
    report(Player, INNER_FOCUS, true)
}

#[test]
fn player_infiltrator_skips_the_protection_message() -> Result<()> {
    report(Player, INFILTRATOR, false)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_toxic() -> Result<()> {
    condition(Opponent, TOXIC, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_toxic_works_without_safeguard() -> Result<()> {
    condition(Opponent, TOXIC, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_toxic() -> Result<()> {
    condition(Opponent, TOXIC, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_poisonpowder() -> Result<()> {
    condition(Opponent, POISONPOWDER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_poisonpowder_works_without_safeguard() -> Result<()> {
    condition(Opponent, POISONPOWDER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_poisonpowder() -> Result<()> {
    condition(Opponent, POISONPOWDER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_thunder_wave() -> Result<()> {
    condition(Opponent, THUNDER_WAVE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_thunder_wave_works_without_safeguard() -> Result<()> {
    condition(Opponent, THUNDER_WAVE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_thunder_wave() -> Result<()> {
    condition(Opponent, THUNDER_WAVE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_will_o_wisp() -> Result<()> {
    condition(Opponent, WILL_O_WISP, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_will_o_wisp_works_without_safeguard() -> Result<()> {
    condition(Opponent, WILL_O_WISP, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_will_o_wisp() -> Result<()> {
    condition(Opponent, WILL_O_WISP, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_spore() -> Result<()> {
    condition(Opponent, SPORE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_spore_works_without_safeguard() -> Result<()> {
    condition(Opponent, SPORE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_spore() -> Result<()> {
    condition(Opponent, SPORE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_sing() -> Result<()> {
    condition(Opponent, SING, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_sing_works_without_safeguard() -> Result<()> {
    condition(Opponent, SING, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_sing() -> Result<()> {
    condition(Opponent, SING, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_confuse_ray() -> Result<()> {
    condition(Opponent, CONFUSE_RAY, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_confuse_ray_works_without_safeguard() -> Result<()> {
    condition(Opponent, CONFUSE_RAY, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_confuse_ray() -> Result<()> {
    condition(Opponent, CONFUSE_RAY, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_swagger() -> Result<()> {
    condition(Opponent, SWAGGER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_swagger_works_without_safeguard() -> Result<()> {
    condition(Opponent, SWAGGER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_swagger() -> Result<()> {
    condition(Opponent, SWAGGER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_ember() -> Result<()> {
    condition(Opponent, EMBER, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_ember_works_without_safeguard() -> Result<()> {
    condition(Opponent, EMBER, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_ember() -> Result<()> {
    condition(Opponent, EMBER, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_poison_jab() -> Result<()> {
    condition(Opponent, POISON_JAB, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_poison_jab_works_without_safeguard() -> Result<()> {
    condition(Opponent, POISON_JAB, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_poison_jab() -> Result<()> {
    condition(Opponent, POISON_JAB, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_water_pulse() -> Result<()> {
    condition(Opponent, WATER_PULSE, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_water_pulse_works_without_safeguard() -> Result<()> {
    condition(Opponent, WATER_PULSE, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_water_pulse() -> Result<()> {
    condition(Opponent, WATER_PULSE, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_ice_beam() -> Result<()> {
    condition(Opponent, ICE_BEAM, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_ice_beam_works_without_safeguard() -> Result<()> {
    condition(Opponent, ICE_BEAM, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_ice_beam() -> Result<()> {
    condition(Opponent, ICE_BEAM, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_blocks_the_status_from_thunderbolt() -> Result<()> {
    condition(Opponent, THUNDERBOLT, SAFEGUARD, INNER_FOCUS, false)
}

#[test]
fn opponent_thunderbolt_works_without_safeguard() -> Result<()> {
    condition(Opponent, THUNDERBOLT, SPLASH, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_bypasses_safeguard_with_thunderbolt() -> Result<()> {
    condition(Opponent, THUNDERBOLT, SAFEGUARD, INFILTRATOR, true)
}

#[test]
fn opponent_safeguard_announces_the_blocked_poison() -> Result<()> {
    report(Opponent, INNER_FOCUS, true)
}

#[test]
fn opponent_infiltrator_skips_the_protection_message() -> Result<()> {
    report(Opponent, INFILTRATOR, false)
}
