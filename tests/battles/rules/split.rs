use super::*;
use crate::support::attacks::{Physical, Power, Special, check_hit};

fn hit(attack: Move, split: bool, kind: Power) -> Result<()> {
    let target = if attack == SHADOW_BALL {
        SQUIRTLE
    } else {
        EEVEE
    };
    let mut b = Battle::builder(
        mon(RAICHU, [attack])
            .ability(ability::NO_GUARD)
            .evs([0, 252, 0, 0, 0, 0]),
        mon(target, [SPLASH]),
    )
    .move_split(split)
    .start()?;
    assert!(b.player().attack > b.player().sp_attack);
    check_hit(&mut b, attack, SPLASH, kind, 1)
}

#[test]
fn fire_punch_is_physical_with_the_split() -> Result<()> {
    hit(FIRE_PUNCH, true, Physical(75))
}

#[test]
fn fire_punch_is_special_by_type() -> Result<()> {
    hit(FIRE_PUNCH, false, Special(75))
}

#[test]
fn bite_is_physical_with_the_split() -> Result<()> {
    hit(BITE, true, Physical(60))
}

#[test]
fn bite_is_special_by_type() -> Result<()> {
    hit(BITE, false, Special(60))
}

#[test]
fn waterfall_is_physical_with_the_split() -> Result<()> {
    hit(WATERFALL, true, Physical(80))
}

#[test]
fn waterfall_is_special_by_type() -> Result<()> {
    hit(WATERFALL, false, Special(80))
}

#[test]
fn shadow_ball_is_special_with_the_split() -> Result<()> {
    hit(SHADOW_BALL, true, Special(80))
}

#[test]
fn shadow_ball_is_physical_by_type() -> Result<()> {
    hit(SHADOW_BALL, false, Physical(80))
}

#[test]
fn air_slash_is_special_with_the_split() -> Result<()> {
    hit(AIR_SLASH, true, Special(75))
}

#[test]
fn air_slash_is_physical_by_type() -> Result<()> {
    hit(AIR_SLASH, false, Physical(75))
}

#[test]
fn hyper_voice_is_special_with_the_split() -> Result<()> {
    hit(HYPER_VOICE, true, Special(90))
}

#[test]
fn hyper_voice_is_physical_by_type() -> Result<()> {
    hit(HYPER_VOICE, false, Physical(90))
}

#[test]
fn swift_is_special_with_the_split() -> Result<()> {
    hit(SWIFT, true, Special(60))
}

#[test]
fn swift_is_physical_by_type() -> Result<()> {
    hit(SWIFT, false, Physical(60))
}

#[test]
fn tackle_is_physical_with_the_split() -> Result<()> {
    hit(TACKLE, true, Physical(40))
}

#[test]
fn tackle_is_physical_by_type() -> Result<()> {
    hit(TACKLE, false, Physical(40))
}

#[test]
fn flamethrower_is_special_with_the_split() -> Result<()> {
    hit(FLAMETHROWER, true, Special(90))
}

#[test]
fn flamethrower_is_special_by_type() -> Result<()> {
    hit(FLAMETHROWER, false, Special(90))
}

#[test]
fn growl_keeps_its_status_effect_with_the_split() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [GROWL]), foe())
        .move_split(true)
        .start()?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn growl_keeps_its_status_effect_without_the_split() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [GROWL]), foe())
        .move_split(false)
        .start()?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}
