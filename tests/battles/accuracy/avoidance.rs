use super::*;
use ability::{
    BIG_PECKS, CLOUD_NINE, DAMP, KEEN_EYE, MOLD_BREAKER, MOXIE, SAND_VEIL, SHARPNESS, SNOW_CLOAK,
    TANGLED_FEET,
};
use form::{ALOLAN, PLAIN};

fn weather(
    form: u8,
    defense: Ability,
    setup: Move,
    attacker: Ability,
    roll: u8,
    limit: u8,
    hit: bool,
) -> Result<()> {
    let species = match attacker {
        MOLD_BREAKER | MOXIE => GYARADOS,
        DAMP | CLOUD_NINE => GOLDUCK,
        KEEN_EYE | BIG_PECKS => PIDGEY,
        _ => unreachable!(),
    };
    let mut b = Battle::new(
        mon(species, [GLARE, SPLASH]).ability(attacker),
        mon(SANDSHREW, [SANDSTORM, HAIL, SPLASH])
            .form(form)
            .ability(defense),
    )?;
    b.turn(SPLASH, setup)?;
    let t = b.accuracy_roll(Player, roll).turn(GLARE, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(
        t.after.opponent.status,
        if hit {
            Status::Paralysis
        } else {
            Status::Healthy
        }
    );
    Ok(())
}

#[test]
fn sand_veil_last_hit() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, DAMP, 79, 80, true)
}

#[test]
fn sand_veil_first_miss() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, DAMP, 80, 80, false)
}

#[test]
fn sand_veil_allows_a_hit_in_hail() -> Result<()> {
    weather(PLAIN, SAND_VEIL, HAIL, DAMP, 80, 100, true)
}

#[test]
fn cloud_nine_stops_sand_veil() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, CLOUD_NINE, 80, 100, true)
}

#[test]
fn sharpness_does_not_replace_sand_veil() -> Result<()> {
    weather(PLAIN, SHARPNESS, SANDSTORM, DAMP, 80, 100, true)
}

#[test]
fn mold_breaker_bypasses_sand_veil() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, MOLD_BREAKER, 99, 100, true)
}

#[test]
fn moxie_cannot_bypass_sand_veil() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, MOXIE, 99, 80, false)
}

#[test]
fn keen_eye_cannot_bypass_sand_veil() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, KEEN_EYE, 80, 80, false)
}

#[test]
fn big_pecks_cannot_bypass_sand_veil() -> Result<()> {
    weather(PLAIN, SAND_VEIL, SANDSTORM, BIG_PECKS, 80, 80, false)
}

#[test]
fn snow_cloak_last_hit() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, DAMP, 79, 80, true)
}

#[test]
fn snow_cloak_first_miss() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, DAMP, 80, 80, false)
}

#[test]
fn snow_cloak_allows_a_hit_in_a_sandstorm() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, SANDSTORM, DAMP, 80, 100, true)
}

#[test]
fn cloud_nine_stops_snow_cloak() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, CLOUD_NINE, 80, 100, true)
}

#[test]
fn sharpness_does_not_replace_snow_cloak() -> Result<()> {
    weather(ALOLAN, SHARPNESS, HAIL, DAMP, 80, 100, true)
}

#[test]
fn mold_breaker_bypasses_snow_cloak() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, MOLD_BREAKER, 99, 100, true)
}

#[test]
fn moxie_cannot_bypass_snow_cloak() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, MOXIE, 99, 80, false)
}

#[test]
fn keen_eye_cannot_bypass_snow_cloak() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, KEEN_EYE, 80, 80, false)
}

#[test]
fn big_pecks_cannot_bypass_snow_cloak() -> Result<()> {
    weather(ALOLAN, SNOW_CLOAK, HAIL, BIG_PECKS, 80, 80, false)
}

fn confused(
    attack: Ability,
    defense: Ability,
    setup: Move,
    roll: u8,
    limit: u8,
    hit: bool,
) -> Result<()> {
    let mut b = Battle::new(
        mon(GYARADOS, [SPLASH, CONFUSE_RAY, GLARE]).ability(attack),
        mon(PIDGEY, [SPLASH]).ability(defense),
    )?;
    b.turn(setup, SPLASH)?;
    assert_eq!(b.opponent().confusion_turns > 0, setup == CONFUSE_RAY);
    let t = b.accuracy_roll(Player, roll).turn(GLARE, SPLASH)?;
    assert_eq!(t.first, Player);
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(
        t.after_first.opponent.status,
        if hit {
            Status::Paralysis
        } else {
            Status::Healthy
        }
    );
    Ok(())
}

#[test]
fn tangled_feet_last_hit() -> Result<()> {
    confused(MOXIE, TANGLED_FEET, CONFUSE_RAY, 49, 50, true)
}

#[test]
fn tangled_feet_first_miss() -> Result<()> {
    confused(MOXIE, TANGLED_FEET, CONFUSE_RAY, 50, 50, false)
}

#[test]
fn mold_breaker_bypasses_tangled_feet() -> Result<()> {
    confused(MOLD_BREAKER, TANGLED_FEET, CONFUSE_RAY, 99, 100, true)
}

#[test]
fn mold_breaker_keeps_the_base_limit_without_confusion() -> Result<()> {
    confused(MOLD_BREAKER, TANGLED_FEET, SPLASH, 99, 100, true)
}

#[test]
fn tangled_feet_requires_confusion() -> Result<()> {
    confused(MOXIE, TANGLED_FEET, SPLASH, 99, 100, true)
}

#[test]
fn confusion_alone_does_not_change_accuracy() -> Result<()> {
    confused(MOXIE, BIG_PECKS, CONFUSE_RAY, 99, 100, true)
}
