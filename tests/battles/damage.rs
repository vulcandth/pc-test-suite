use pc_test_suite::prelude::*;

#[test]
fn first_hit_is_visible_before_the_slower_target_recovers() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SNORLAX, [RECOVER]))?;
    let t = b.turn(DRAGON_RAGE, RECOVER)?;
    assert_eq!(t.before.opponent.hp - t.after_first.opponent.hp, 40);
    Ok(())
}

#[test]
fn dragon_rage_deals_forty_hp() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SQUIRTLE, [SPLASH]))?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 40);
    Ok(())
}

#[test]
fn seismic_toss_deals_the_users_level() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [SEISMIC_TOSS]).level(37),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(SEISMIC_TOSS, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 37);
    Ok(())
}

#[test]
fn night_shade_uses_opponent_level_when_opponent_attacks() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SPLASH]),
        mon(GASTLY, [NIGHT_SHADE]).level(29),
    )?;
    let t = b.turn(SPLASH, NIGHT_SHADE)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 29);
    Ok(())
}

#[test]
fn sonic_boom_deals_twenty_hp() -> Result<()> {
    let user = mon(MACHOP, [SONIC_BOOM]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(SQUIRTLE, [SPLASH]))?;
    let t = b.turn(SONIC_BOOM, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 20);
    Ok(())
}

#[test]
fn false_swipe_leaves_one_hp() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [FALSE_SWIPE]), mon(MAGIKARP, [SPLASH]).hp(3))?;
    b.turn(FALSE_SWIPE, SPLASH)?;
    assert_eq!(b.opponent().hp, 1);
    Ok(())
}

#[test]
fn super_fang_halves_current_hp() -> Result<()> {
    let user = mon(MACHOP, [SUPER_FANG]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(SNORLAX, [SPLASH]).hp(80))?;
    b.turn(SUPER_FANG, SPLASH)?;
    assert_eq!(b.opponent().hp, 40);
    Ok(())
}

#[test]
fn protect_prevents_direct_damage() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [PROTECT]), mon(EEVEE, [TACKLE]))?;
    b.turn(PROTECT, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn endure_prevents_a_knockout() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [ENDURE]).hp(3), mon(SNORLAX, [TACKLE]))?;
    b.turn(ENDURE, TACKLE)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn recover_heals_half_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(STARYU, [RECOVER]).hp(1), mon(EEVEE, [SPLASH]))?;
    b.turn(RECOVER, SPLASH)?;
    assert_eq!(b.player().hp, 1 + b.player().max_hp / 2);
    Ok(())
}

#[test]
fn recover_cannot_overheal() -> Result<()> {
    let mut b = Battle::new(mon(STARYU, [RECOVER]).hp(90), mon(EEVEE, [SPLASH]))?;
    b.turn(RECOVER, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn pain_split_equalizes_current_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(GASTLY, [PAIN_SPLIT]).hp(40),
        mon(SQUIRTLE, [SPLASH]).hp(100),
    )?;
    b.turn(PAIN_SPLIT, SPLASH)?;
    assert_eq!((b.player().hp, b.opponent().hp), (70, 70));
    Ok(())
}

#[test]
fn substitute_costs_a_quarter_of_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    let max = b.player().max_hp;
    assert_eq!(b.player().hp, max - max / 4);
    Ok(())
}

#[test]
fn substitute_cannot_be_created_at_one_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE]).hp(1), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert!(!b.player().behind_substitute());
    Ok(())
}
