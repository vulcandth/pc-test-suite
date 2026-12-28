use pc_test_suite::prelude::*;

#[test]
fn costs_a_quarter_of_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    let max = b.player().max_hp;
    assert_eq!(b.player().hp, max - max / 4);
    Ok(())
}

#[test]
fn cannot_be_created_at_one_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE]).hp(1), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert!(!b.player().behind_substitute());
    Ok(())
}

#[test]
fn exactly_one_quarter_is_too_little() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]).hp(32),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert!(!b.player().behind_substitute());
    Ok(())
}

#[test]
fn one_more_hp_allows_a_substitute() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]).hp(33),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert!(b.player().behind_substitute());
    Ok(())
}

#[test]
fn has_one_quarter_of_the_maximum_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(b.player().substitute_hp, b.player().max_hp / 4);
    Ok(())
}

#[test]
fn failed_substitute_has_no_hp_cost() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]).hp(32),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(b.player().hp, 32);
    Ok(())
}

#[test]
fn a_second_substitute_does_not_take_more_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    let t = b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(t.before.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn a_direct_attack_damages_the_substitute() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(SNORLAX, [SONIC_BOOM]))?;
    let t = b.rolls([0]).turn(SUBSTITUTE, SONIC_BOOM)?;
    assert_eq!(
        t.after.player.substitute_hp,
        t.after_first.player.substitute_hp - 20
    );
    Ok(())
}

#[test]
fn a_direct_attack_spares_the_user() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(SNORLAX, [SONIC_BOOM]))?;
    let t = b.rolls([0]).turn(SUBSTITUTE, SONIC_BOOM)?;
    assert_eq!(t.after.player.hp, t.after_first.player.hp);
    Ok(())
}

#[test]
fn damage_reaches_an_unprotected_user() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(SNORLAX, [SONIC_BOOM]))?;
    let t = b.rolls([0]).turn(SPLASH, SONIC_BOOM)?;
    assert_eq!(t.after.player.hp, t.before.player.hp - 20);
    Ok(())
}

#[test]
fn damage_above_the_remaining_hp_breaks_the_substitute() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [DRAGON_RAGE]),
    )?;
    b.turn(SUBSTITUTE, DRAGON_RAGE)?;
    assert!(!b.player().behind_substitute());
    Ok(())
}

#[test]
fn extra_damage_does_not_reach_the_user() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [DRAGON_RAGE]),
    )?;
    let t = b.turn(SUBSTITUTE, DRAGON_RAGE)?;
    assert_eq!(t.after_first.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn prevents_toxic() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SUBSTITUTE, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn toxic_reaches_an_unprotected_user() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE, SPLASH]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
fn a_sound_move_can_reach_the_user() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [HYPER_VOICE]),
    )?;
    let t = b.turn(SUBSTITUTE, HYPER_VOICE)?;
    assert!(t.after.player.hp < t.after_first.player.hp);
    Ok(())
}

#[test]
fn a_sound_move_leaves_the_substitute_intact() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [HYPER_VOICE]),
    )?;
    let t = b.turn(SUBSTITUTE, HYPER_VOICE)?;
    assert_eq!(
        t.after.player.substitute_hp,
        t.after_first.player.substitute_hp
    );
    Ok(())
}
