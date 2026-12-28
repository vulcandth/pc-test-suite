use super::*;

fn before_hit(side: Side, screen: Move, attack: Move, first: bool) -> Result<()> {
    let owner = mon(MEW, [screen]);
    let user = mon(SNORLAX, [attack]);
    let mut b = builder(side, owner, user)
        .stage(side, Speed, if first { 0 } else { -6 })
        .start()?;
    let mut control = battle(side, mon(MEW, [SPLASH]), mon(SNORLAX, [attack]))?;
    control.roll_in(24, 23).roll_in(16, 15);
    let full = play(&mut control, side, SPLASH, attack)?.hits[0].damage();
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, screen, attack)?;
    assert_eq!(t.first == side, first);
    assert_eq!(
        turns(t.after_first.active(side), screen),
        if first { 5 } else { 0 }
    );
    assert_eq!(t.hits[0].damage() < full, first);
    Ok(())
}

fn before_status(side: Side, first: bool, expected: Status) -> Result<()> {
    let mut b = builder(side, mon(MEW, [SAFEGUARD]), mon(SNORLAX, [TOXIC]))
        .stage(side, Speed, if first { 0 } else { -6 })
        .start()?;
    b.accuracy_roll(side.other(), 0);
    let t = play(&mut b, side, SAFEGUARD, TOXIC)?;
    assert_eq!(t.first == side, first);
    assert_eq!(t.after.active(side).safeguard, 4);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn self_status(side: Side, movement: Move, expected: Status) -> Result<()> {
    let user = mon(EEVEE, [SAFEGUARD, REST, SPLASH])
        .status(Status::Burn)
        .hp(80);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, SAFEGUARD, SPLASH)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side).safeguard, 3);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn fatigue(side: Side, setup: Move, expected: bool) -> Result<()> {
    let user = mon(MACHOP, [SAFEGUARD, OUTRAGE, SPLASH])
        .level(25)
        .ability(ability::NO_GUARD);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, SAFEGUARD, SPLASH)?;
    if setup == OUTRAGE {
        b.rolls([0]);
    }
    play(&mut b, side, setup, SPLASH)?;
    let next = if setup == OUTRAGE {
        Continue
    } else {
        SPLASH.into()
    };
    let t = play(&mut b, side, next, SPLASH)?;
    assert_eq!(t.after.active(side).safeguard, 2);
    assert_eq!(t.after.active(side).confused(), expected);
    Ok(())
}

fn swagger(side: Side, roll: u8, expected: i8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [SAFEGUARD]), mon(SNORLAX, [SWAGGER]))?;
    b.accuracy_roll(side.other(), roll);
    let t = play(&mut b, side, SAFEGUARD, SWAGGER)?;
    assert_eq!(t.after.active(side).stage(Attack), expected);
    assert!(!t.after.active(side).confused());
    Ok(())
}

#[test]
fn player_reflect_protects_before_a_slower_tackle() -> Result<()> {
    before_hit(Player, REFLECT, TACKLE, true)
}

#[test]
fn player_a_faster_tackle_hits_before_reflect() -> Result<()> {
    before_hit(Player, REFLECT, TACKLE, false)
}

#[test]
fn player_light_screen_protects_before_a_slower_water_gun() -> Result<()> {
    before_hit(Player, LIGHT_SCREEN, WATER_GUN, true)
}

#[test]
fn player_a_faster_water_gun_hits_before_light_screen() -> Result<()> {
    before_hit(Player, LIGHT_SCREEN, WATER_GUN, false)
}

#[test]
fn player_safeguard_stops_a_slower_toxic() -> Result<()> {
    before_status(Player, true, Status::Healthy)
}

#[test]
fn player_safeguard_cannot_cure_a_faster_toxic() -> Result<()> {
    before_status(Player, false, Status::Toxic)
}

#[test]
fn player_safeguard_allows_rest_to_replace_burn() -> Result<()> {
    self_status(Player, REST, Status::Sleep(3))
}

#[test]
fn player_safeguard_keeps_a_previous_burn() -> Result<()> {
    self_status(Player, SPLASH, Status::Burn)
}

#[test]
fn player_safeguard_permits_confusion_after_outrage() -> Result<()> {
    fatigue(Player, OUTRAGE, true)
}

#[test]
fn player_splash_causes_no_confusion_behind_safeguard() -> Result<()> {
    fatigue(Player, SPLASH, false)
}

#[test]
fn player_safeguard_allows_swagger_to_raise_attack() -> Result<()> {
    swagger(Player, 84, 2)
}

#[test]
fn player_a_missed_swagger_cannot_raise_attack() -> Result<()> {
    swagger(Player, 85, 0)
}

#[test]
fn opponent_reflect_protects_before_a_slower_tackle() -> Result<()> {
    before_hit(Opponent, REFLECT, TACKLE, true)
}

#[test]
fn opponent_a_faster_tackle_hits_before_reflect() -> Result<()> {
    before_hit(Opponent, REFLECT, TACKLE, false)
}

#[test]
fn opponent_light_screen_protects_before_a_slower_water_gun() -> Result<()> {
    before_hit(Opponent, LIGHT_SCREEN, WATER_GUN, true)
}

#[test]
fn opponent_a_faster_water_gun_hits_before_light_screen() -> Result<()> {
    before_hit(Opponent, LIGHT_SCREEN, WATER_GUN, false)
}

#[test]
fn opponent_safeguard_stops_a_slower_toxic() -> Result<()> {
    before_status(Opponent, true, Status::Healthy)
}

#[test]
fn opponent_safeguard_cannot_cure_a_faster_toxic() -> Result<()> {
    before_status(Opponent, false, Status::Toxic)
}

#[test]
fn opponent_safeguard_allows_rest_to_replace_burn() -> Result<()> {
    self_status(Opponent, REST, Status::Sleep(3))
}

#[test]
fn opponent_safeguard_keeps_a_previous_burn() -> Result<()> {
    self_status(Opponent, SPLASH, Status::Burn)
}

#[test]
fn opponent_safeguard_permits_confusion_after_outrage() -> Result<()> {
    fatigue(Opponent, OUTRAGE, true)
}

#[test]
fn opponent_splash_causes_no_confusion_behind_safeguard() -> Result<()> {
    fatigue(Opponent, SPLASH, false)
}

#[test]
fn opponent_safeguard_allows_swagger_to_raise_attack() -> Result<()> {
    swagger(Opponent, 84, 2)
}

#[test]
fn opponent_a_missed_swagger_cannot_raise_attack() -> Result<()> {
    swagger(Opponent, 85, 0)
}
