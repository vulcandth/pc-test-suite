use pc_test_suite::prelude::*;

#[test]
fn leftovers_heals_after_both_actions() -> Result<()> {
    let target = mon(SNORLAX, [SPLASH]).item(item::LEFTOVERS);
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), target)?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(
        t.after.opponent.hp - t.before_residual.opponent.hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn leftovers_heals_one_sixteenth() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(50).item(item::LEFTOVERS),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn leftovers_stops_at_max_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::LEFTOVERS),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn black_sludge_heals_poison_type() -> Result<()> {
    let mut b = Battle::new(
        mon(ZUBAT, [SPLASH]).hp(50).item(item::BLACK_SLUDGE),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn black_sludge_hurts_other_types() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::BLACK_SLUDGE),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}

#[test]
fn flame_orb_burns_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::FLAME_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn toxic_orb_badly_poisons_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::TOXIC_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
fn lum_berry_cures_burn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH])
            .item(item::LUM_BERRY)
            .status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn oran_berry_restores_ten_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 30);
    Ok(())
}

#[test]
fn oran_berry_is_consumed() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn healthy_holder_keeps_its_berry() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn leppa_berry_restores_depleted_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).pp(SPLASH, 1).item(item::LEPPA_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), 10);
    Ok(())
}

#[test]
fn focus_sash_saves_a_full_health_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).level(5).item(item::FOCUS_SASH),
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    b.turn(SPLASH, THUNDERBOLT)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn focus_sash_fails_if_already_damaged() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH])
            .level(5)
            .hp(2)
            .item(item::FOCUS_SASH),
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    b.turn(SPLASH, THUNDERBOLT)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn air_balloon_blocks_ground_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(ONIX, [EARTHQUAKE]),
    )?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn direct_hit_pops_the_air_balloon() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(MAGIKARP, [TACKLE]),
    )?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn clear_amulet_blocks_a_stat_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::CLEAR_AMULET),
        mon(PIKACHU, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn choice_scarf_can_reverse_speed_order() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::CHOICE_SCARF),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn lagging_tail_makes_the_faster_user_act_last() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).item(item::LAGGING_TAIL),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn injured_holder_stays_hurt_without_leftovers() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]).hp(50), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 50);
    Ok(())
}

#[test]
fn flame_orb_cannot_burn_fire_types() -> Result<()> {
    let mut b = Battle::new(
        mon(CHARMANDER, [SPLASH]).item(item::FLAME_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn toxic_orb_cannot_poison_poison_types() -> Result<()> {
    let mut b = Battle::new(
        mon(ZUBAT, [SPLASH]).item(item::TOXIC_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn burn_persists_without_lum_berry() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn lum_berry_stays_unused_on_a_healthy_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::LUM_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::LUM_BERRY);
    Ok(())
}

#[test]
fn leppa_berry_waits_for_zero_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).pp(SPLASH, 2).item(item::LEPPA_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(SPLASH), 1);
    Ok(())
}

#[test]
fn sitrus_berry_restores_a_quarter_of_max_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::SITRUS_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 20 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn sitrus_berry_does_not_activate_above_half_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(90).item(item::SITRUS_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 90);
    Ok(())
}

#[test]
fn earthquake_hits_without_air_balloon() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(ONIX, [EARTHQUAKE]))?;
    b.turn(SPLASH, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn status_move_does_not_pop_air_balloon() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::AIR_BALLOON),
        mon(MAGIKARP, [GROWL]),
    )?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().item, item::AIR_BALLOON);
    Ok(())
}

#[test]
fn growl_lowers_attack_without_clear_amulet() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(PIKACHU, [GROWL]))?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn eevee_moves_second_without_choice_scarf() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn magikarp_moves_first_without_lagging_tail() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}
