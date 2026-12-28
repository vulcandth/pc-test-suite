use pc_test_suite::prelude::*;

#[test]
fn growl_lowers_target_attack_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn swords_dance_raises_user_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn attack_cannot_exceed_plus_six() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(SWORDS_DANCE, SPLASH)?;
    }
    assert_eq!(b.player().stage(Attack), 6);
    Ok(())
}

#[test]
fn attack_cannot_fall_below_minus_six() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [CHARM]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(CHARM, SPLASH)?;
    }
    assert_eq!(b.opponent().stage(Attack), -6);
    Ok(())
}

#[test]
fn haze_removes_boosts() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(SQUIRTLE, [HAZE]))?;
    b.turn(SWORDS_DANCE, HAZE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn defense_curl_raises_defense_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [DEFENSE_CURL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(DEFENSE_CURL, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}

#[test]
fn leer_lowers_defense() -> Result<()> {
    let mut b = Battle::new(mon(EKANS, [LEER]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(LEER, SPLASH)?;
    assert_eq!(b.opponent().stage(Defense), -1);
    Ok(())
}

#[test]
fn scary_face_lowers_speed_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(TOTODILE, [SCARY_FACE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SCARY_FACE, SPLASH)?;
    assert_eq!(b.opponent().stage(Speed), -2);
    Ok(())
}

#[test]
fn smokescreen_lowers_accuracy() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [SMOKESCREEN]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SMOKESCREEN, SPLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn agility_raises_speed_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [AGILITY]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(AGILITY, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 2);
    Ok(())
}

#[test]
fn barrier_raises_defense_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(TENTACOOL, [BARRIER]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(BARRIER, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 2);
    Ok(())
}

#[test]
fn double_team_raises_evasion() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [DOUBLE_TEAM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(DOUBLE_TEAM, SPLASH)?;
    assert_eq!(b.player().stage(Evasion), 1);
    Ok(())
}

#[test]
fn amnesia_raises_special_defense_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(SLOWPOKE, [AMNESIA]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(AMNESIA, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 2);
    Ok(())
}

#[test]
fn calm_mind_raises_special_attack() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [CALM_MIND]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(CALM_MIND, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn calm_mind_raises_special_defense() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [CALM_MIND]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(CALM_MIND, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 1);
    Ok(())
}

#[test]
fn hone_claws_raises_accuracy() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [HONE_CLAWS]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(HONE_CLAWS, SPLASH)?;
    assert_eq!(b.player().stage(Accuracy), 1);
    Ok(())
}

#[test]
fn hone_claws_raises_attack() -> Result<()> {
    let mut b = Battle::new(mon(SANDSHREW, [HONE_CLAWS]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(HONE_CLAWS, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn growth_raises_attack() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn growth_raises_special_attack() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn growth_in_sun_raises_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SUNNY_DAY, GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn growth_in_sun_raises_special_attack_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SUNNY_DAY, GROWTH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    b.turn(GROWTH, SPLASH)?;
    assert_eq!(b.player().stage(SpAttack), 2);
    Ok(())
}
